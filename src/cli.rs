// SPDX-License-Identifier: GPL-3.0-or-later
//! The command line. It is a thin layer: parsing the arguments and printing; the calculations live in the other modules.
//!
//! Exit codes: 0 done, 1 a result lacks its conditions or the case gives no number, 2 the input or the arguments are unusable.

use crate::config::Config;
use crate::error::ThlaError;
use crate::network::{self, NetworkCase};
use crate::result::{require_object, ThermalResult};
use crate::trace::{self, TraceCase};
use std::fs;
use std::io::Write;
use std::path::Path;

const USAGE: &str = "\
eh3d-thermal-lab [--config FILE] <command>

  trace <case.json>      temperature rise of a copper trace with a current (Joule effect, convection)
  network <case.json>    temperature rise across a series and parallel network of thermal resistances
  check <result.json>    list what a result lacks: hypotheses, boundary conditions, materials, uncertainty, limitations, range of validity

Each calculation prints the result as JSON with all its conditions.
Exit codes: 0 done, 1 missing conditions or no number for the case, 2 unusable input.
";

fn read_text(path: &Path, limit: u64) -> Result<String, ThlaError> {
    let io = |source| ThlaError::Io {
        path: path.to_path_buf(),
        source,
    };
    if fs::metadata(path).map_err(io)?.len() > limit {
        return Err(ThlaError::TooLarge { what: "input file" });
    }
    let text = fs::read_to_string(path).map_err(io)?;
    // the byte order mark that some editors of Windows put at the start of a UTF-8 file is not part of the text
    Ok(match text.strip_prefix('\u{feff}') {
        Some(rest) => rest.to_string(),
        None => text,
    })
}

/// A text from an input file, fit to print on one line: control characters and the Unicode line and paragraph separators become spaces.
/// Only what is printed goes through here; what is compared or hashed does not.
fn one_line(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') {
                ' '
            } else {
                c
            }
        })
        .collect()
}

/// Run the command line with the given arguments (without the program name). Returns the exit code.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    match dispatch(args, out) {
        Ok(code) => code,
        Err(None) => {
            let _ = err.write_all(USAGE.as_bytes());
            2
        }
        Err(Some(error)) => {
            let _ = writeln!(err, "error: {}", one_line(&error.to_string()));
            // A case that gives no number is a result of the calculation, not a bad input.
            match error {
                ThlaError::OutOfValidity { .. } | ThlaError::NotConverged { .. } => 1,
                _ => 2,
            }
        }
    }
}

fn dispatch(args: &[String], out: &mut dyn Write) -> Result<i32, Option<ThlaError>> {
    let mut args = args.to_vec();
    let mut config = Config::default();
    if args.first().map(String::as_str) == Some("--config") {
        if args.len() < 3 {
            return Err(None);
        }
        config = Config::parse(&read_text(Path::new(&args[1]), 1024 * 1024).map_err(Some)?)
            .map_err(Some)?;
        args.drain(..2);
    }
    let rest: Vec<&str> = args.iter().map(String::as_str).collect();
    let text = |path: &str| read_text(Path::new(path), config.max_file_bytes).map_err(Some);
    let bad_json = |e: serde_json::Error| Some(ThlaError::BadJson(e.to_string()));
    match rest.as_slice() {
        ["trace", path] => {
            let source = text(path)?;
            require_object(&source).map_err(Some)?;
            let case: TraceCase = serde_json::from_str(&source).map_err(bad_json)?;
            let result = trace::temperature_rise(&case, &config).map_err(Some)?;
            let _ = writeln!(out, "{}", result.to_json());
            Ok(0)
        }
        ["network", path] => {
            let source = text(path)?;
            require_object(&source).map_err(Some)?;
            let case: NetworkCase = serde_json::from_str(&source).map_err(bad_json)?;
            let result = network::temperature_rise(&case, &config).map_err(Some)?;
            let _ = writeln!(out, "{}", result.to_json());
            Ok(0)
        }
        ["check", path] => {
            let result = ThermalResult::from_json(&text(path)?).map_err(Some)?;
            let findings = result.check();
            for f in &findings {
                let _ = writeln!(out, "{} [{}]: {}", f.code.as_str(), f.subject, f.message);
            }
            let _ = writeln!(out, "# {} findings", findings.len());
            Ok(if findings.is_empty() { 0 } else { 1 })
        }
        _ => Err(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_args(args: &[&str]) -> (i32, String, String) {
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run(&args, &mut out, &mut err);
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    fn file(dir: &tempfile::TempDir, name: &str, text: &str) -> String {
        let p = dir.path().join(name);
        fs::write(&p, text).unwrap();
        p.to_string_lossy().into_owned()
    }

    #[test]
    fn trace_prints_a_result_that_passes_check() {
        let dir = tempfile::tempdir().unwrap();
        let case = file(
            &dir,
            "t.json",
            r#"{"current_a":2,"length_mm":100,"width_mm":2,"thickness_um":35,"ambient_c":20,"convection_w_m2k":20}"#,
        );
        let (code, out, _) = run_args(&["trace", &case]);
        assert_eq!(code, 0);
        let result = file(&dir, "r.json", &out);
        let (code, out, _) = run_args(&["check", &result]);
        assert_eq!(code, 0, "{out}");
        assert!(out.contains("# 0 findings"));
    }

    #[test]
    fn network_prints_the_rise() {
        let dir = tempfile::tempdir().unwrap();
        let case = file(
            &dir,
            "n.json",
            r#"{"power_w":2,"ambient_c":25,"elements":[{"type":"resistance","k_per_w":5}]}"#,
        );
        let (code, out, _) = run_args(&["network", &case]);
        assert_eq!(code, 0);
        assert!(out.contains("\"value\": 10.0"), "{out}");
    }

    #[test]
    fn a_hot_case_exits_1_and_a_bad_file_exits_2() {
        let dir = tempfile::tempdir().unwrap();
        let hot = file(
            &dir,
            "h.json",
            r#"{"current_a":80,"length_mm":100,"width_mm":2,"thickness_um":35,"ambient_c":20,"convection_w_m2k":20}"#,
        );
        let (code, _, err) = run_args(&["trace", &hot]);
        assert_eq!(code, 1);
        assert!(err.contains("PHOENIX-THLA-002"), "{err}");
        let junk = file(&dir, "j.json", "{");
        assert_eq!(run_args(&["trace", &junk]).0, 2);
        assert_eq!(run_args(&["trace", "missing.json"]).0, 2);
        assert_eq!(run_args(&[]).0, 2);
    }

    #[test]
    fn check_lists_what_is_missing() {
        let dir = tempfile::tempdir().unwrap();
        let bare = file(
            &dir,
            "b.json",
            r#"{"quantity":"temperature_rise","value":12.0,"unit":"K","kind":"estimate"}"#,
        );
        let (code, out, _) = run_args(&["check", &bare]);
        assert_eq!(code, 1);
        assert!(
            out.contains("[hypotheses]") && out.contains("[validity]"),
            "{out}"
        );
    }

    #[test]
    fn the_settings_file_changes_the_limit() {
        let dir = tempfile::tempdir().unwrap();
        let case = file(
            &dir,
            "t.json",
            r#"{"current_a":2,"length_mm":100,"width_mm":2,"thickness_um":35,"ambient_c":20,"convection_w_m2k":20}"#,
        );
        let cfg = file(&dir, "c.cfg", "max_temperature_c = 30\n");
        let (code, _, err) = run_args(&["--config", &cfg, "trace", &case]);
        assert_eq!(code, 1, "{err}");
        let badcfg = file(&dir, "d.cfg", "nope = 1\n");
        assert_eq!(run_args(&["--config", &badcfg, "trace", &case]).0, 2);
    }

    #[test]
    fn a_case_and_a_settings_file_saved_with_a_byte_order_mark_are_read() {
        let dir = tempfile::tempdir().unwrap();
        let case = file(
            &dir,
            "t.json",
            "\u{feff}{\"current_a\":2,\"length_mm\":100,\"width_mm\":2,\"thickness_um\":35,\"ambient_c\":20,\"convection_w_m2k\":20}",
        );
        let cfg = file(&dir, "c.cfg", "\u{feff}max_temperature_c = 125\n");
        assert_eq!(run_args(&["trace", &case]).0, 0);
        assert_eq!(run_args(&["--config", &cfg, "trace", &case]).0, 0);
        let net = file(
            &dir,
            "n.json",
            "\u{feff}{\"power_w\":1,\"ambient_c\":25,\"elements\":[{\"type\":\"resistance\",\"k_per_w\":2}]}",
        );
        assert_eq!(run_args(&["network", &net]).0, 0);
        let (_, out, _) = run_args(&["trace", &case]);
        let result = file(&dir, "r.json", &format!("\u{feff}{out}"));
        assert_eq!(run_args(&["check", &result]).0, 0);
    }

    #[test]
    fn a_directory_and_a_file_that_is_not_text_exit_2_with_one_line() {
        let dir = tempfile::tempdir().unwrap();
        let binary = dir.path().join("binary.json");
        fs::write(&binary, [0xff_u8, 0xfe, 0x00, 0x7b]).unwrap();
        let folder = dir.path().to_str().unwrap();
        let binary = binary.to_str().unwrap();
        for list in [
            vec!["trace", folder],
            vec!["network", binary],
            vec!["check", folder],
            vec!["check", binary],
            vec!["--config", binary, "trace", binary],
        ] {
            let (code, out, err) = run_args(&list);
            assert_eq!(code, 2, "{list:?} {out}");
            assert!(err.starts_with("error: "), "{err}");
            assert_eq!(err.lines().count(), 1, "{err}");
        }
    }

    #[test]
    fn a_file_over_the_limit_of_the_settings_is_refused_and_a_limit_of_zero_is_not_a_setting() {
        let dir = tempfile::tempdir().unwrap();
        let case = file(&dir, "t.json", "{\"current_a\":2}");
        let small = file(&dir, "s.cfg", "max_file_bytes = 5\n");
        let zero = file(&dir, "z.cfg", "max_file_bytes = 0\n");
        let (code, _, err) = run_args(&["--config", &small, "trace", &case]);
        assert_eq!(code, 2);
        assert!(err.contains("limit exceeded"), "{err}");
        assert_eq!(run_args(&["--config", &zero, "trace", &case]).0, 2);
    }

    #[test]
    fn extreme_sizes_and_a_case_written_as_a_list_give_no_result() {
        let work = tempfile::tempdir().unwrap();
        let tiny = work.path().join("tiny.json");
        let list = work.path().join("list.json");
        std::fs::write(
            &tiny,
            r#"{"power_w":1,"ambient_c":20,"elements":[{"type":"conduction","length_mm":1e-322,"conductivity_w_mk":1e-200,"area_mm2":1e-200}]}"#,
        )
        .unwrap();
        std::fs::write(&list, "[1,100,1,35,25,10]").unwrap();
        let run = |args: &[&str]| {
            let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = crate::cli::run(&args, &mut out, &mut err);
            (code, String::from_utf8(out).unwrap())
        };
        assert_eq!(
            run(&["network", tiny.to_str().unwrap()]),
            (1, String::new())
        );
        assert_eq!(run(&["trace", list.to_str().unwrap()]), (2, String::new()));
    }

    #[test]
    fn names_read_from_the_input_cannot_start_a_line_of_their_own() {
        let work = tempfile::tempdir().unwrap();
        let file = |name: &str, text: &str| {
            let path = work.path().join(name);
            std::fs::write(&path, text).unwrap();
            path.to_string_lossy().into_owned()
        };
        let call = |list: &[&str]| {
            let args: Vec<String> = list.iter().map(|s| s.to_string()).collect();
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = run(&args, &mut out, &mut err);
            let out = String::from_utf8(out).unwrap();
            let err = String::from_utf8(err).unwrap();
            for c in out.chars().chain(err.chars()) {
                assert!(
                    c == '\n' || !(c.is_control() || c == '\u{2028}' || c == '\u{2029}'),
                    "{c:?} in {out}{err}"
                );
            }
            (code, out, err)
        };
        let unknown = file("unknown.json", r#"{"x\nforged\u2028":1}"#);
        let (code, _, err) = call(&["trace", &unknown]);
        assert_eq!(code, 2, "{err}");
        assert_eq!(err.lines().count(), 1, "{err}");
        assert!(err.contains("forged"), "{err}");
    }
}
