// =============================================================================
// EH3D-THERMAL-LAB - tests/board.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The heat sources of a board, how they warm each other and the report of it. Every number of these cases is made up for the test: none of
//! them is the figure of a real part.

use eh3d_i18n::Lang;
use eh3d_materials::Database;
use eh3d_thermal_lab::board::{
    solve, BoardCase, BoardReport, Coupling, HeatPath, Laminate, Source, TraceHeat,
};
use eh3d_thermal_lab::board_report::markdown;
use eh3d_thermal_lab::cli::run;
use eh3d_thermal_lab::config::Config;
use eh3d_thermal_lab::network::Element;
use eh3d_thermal_lab::trace::{temperature_rise, TraceCase};
use eh3d_thermal_lab::ThlaError;

fn path(k_per_w: f64) -> HeatPath {
    HeatPath {
        element: Some(Element::Resistance { k_per_w }),
        ..HeatPath::default()
    }
}

fn source(id: &str, power: f64, to_air: Option<f64>) -> Source {
    Source {
        id: id.into(),
        power_w: Some(power),
        trace: None,
        to_air: to_air.map(path),
        max_c: None,
        data_source: String::new(),
        verified: false,
    }
}

fn coupling(a: &str, b: &str, k_per_w: f64) -> Coupling {
    Coupling {
        between: [a.into(), b.into()],
        path: path(k_per_w),
    }
}

fn board(sources: Vec<Source>, couplings: Vec<Coupling>) -> BoardCase {
    BoardCase {
        ambient_c: 20.0,
        sources,
        couplings,
    }
}

fn solved(case: &BoardCase) -> BoardReport {
    solve(case, &Config::default()).unwrap()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9 * b.abs().max(1.0)
}

#[test]
fn a_source_warms_its_neighbour_and_the_energy_is_balanced() {
    // 1 W into A; A and B have 10 K/W to the air and 20 K/W between them: B reaches the air through 30 K/W in parallel with the 10 of A
    let report = solved(&board(
        vec![source("A", 1.0, Some(10.0)), source("B", 0.0, Some(10.0))],
        vec![coupling("A", "B", 20.0)],
    ));
    let (a, b) = (&report.nodes[0], &report.nodes[1]);
    assert!(close(a.rise_k, 7.5), "{}", a.rise_k);
    assert!(close(b.rise_k, 2.5), "{}", b.rise_k);
    assert!(close(b.own_rise_k, 0.0) && close(b.from_others_k, 2.5));
    assert_eq!(b.largest_other.as_deref(), Some("A"));
    assert!(close(report.couplings[0].heat_w, 0.25));
    assert!(close(report.total_power_w, 1.0) && close(report.total_to_air_w, 1.0));
    assert!(close(a.temperature_c, 27.5));
}

#[test]
fn a_node_reaches_the_air_through_its_neighbour_and_one_that_cannot_is_refused() {
    let report = solved(&board(
        vec![source("A", 2.0, None), source("B", 0.0, Some(5.0))],
        vec![coupling("A", "B", 3.0)],
    ));
    assert!(close(report.nodes[0].rise_k, 16.0));
    let alone = board(
        vec![source("A", 2.0, None), source("B", 0.0, Some(5.0))],
        vec![],
    );
    assert!(matches!(
        solve(&alone, &Config::default()),
        Err(ThlaError::BadInput { .. })
    ));
}

#[test]
fn a_trace_on_the_board_heats_as_the_trace_estimate_does() {
    // a lone trace whose path to the air is the convection of the trace estimate gives the same temperature
    let case = TraceCase {
        current_a: 2.0,
        length_mm: 100.0,
        width_mm: 2.0,
        thickness_um: 35.0,
        ambient_c: 20.0,
        convection_w_m2k: 20.0,
    };
    let config = Config::default();
    let alone = temperature_rise(&case, &config).unwrap().value;
    let mut node = source("T1", 0.0, None);
    node.power_w = None;
    node.trace = Some(TraceHeat {
        current_a: 2.0,
        length_mm: 100.0,
        width_mm: 2.0,
        thickness_um: 35.0,
    });
    node.to_air = Some(HeatPath {
        element: Some(Element::Convection {
            coefficient_w_m2k: 20.0,
            area_mm2: (2.0 + 2.0 * 0.035) * 100.0,
        }),
        ..HeatPath::default()
    });
    let report = solve(&board(vec![node], vec![]), &config).unwrap();
    assert!((report.nodes[0].rise_k - alone).abs() < 1e-6, "{alone}");
}

#[test]
fn a_laminate_of_the_database_uses_the_published_conductivity_and_one_without_it_is_refused() {
    let database = Database::embedded().unwrap();
    let with = database
        .materials()
        .iter()
        .find(|m| m.thermal_conductivity_w_mk.is_some())
        .unwrap();
    let without = database
        .materials()
        .iter()
        .find(|m| m.thermal_conductivity_w_mk.is_none())
        .unwrap();
    let case = |id: &str| {
        let mut node = source("U1", 0.001, None);
        node.to_air = Some(HeatPath {
            laminate: Some(Laminate {
                material: id.into(),
                length_mm: 1.0,
                area_mm2: 1000.0,
            }),
            ..HeatPath::default()
        });
        board(vec![node], vec![])
    };
    let report = solved(&case(&with.id));
    let k = with.thermal_conductivity_w_mk.unwrap();
    assert!(close(report.nodes[0].rise_k, 0.001 / k));
    assert!(
        report.materials[0].starts_with(&with.id),
        "{:?}",
        report.materials
    );
    for id in [without.id.as_str(), "nobody/nothing"] {
        assert!(matches!(
            solve(&case(id), &Config::default()),
            Err(ThlaError::BadInput { .. })
        ));
    }
}

#[test]
fn data_nobody_checked_is_listed_and_checked_data_with_a_source_is_not() {
    let mut a = source("A", 1.0, Some(10.0));
    let report = solved(&board(vec![a.clone()], vec![]));
    let data: Vec<&str> = report.unverified.iter().map(|u| u.datum).collect();
    assert_eq!(data, ["power", "to_air"]);
    a.verified = true;
    a.data_source = "a sheet".into();
    let air = a.to_air.as_mut().unwrap();
    air.verified = true;
    assert_eq!(solved(&board(vec![a.clone()], vec![])).unverified.len(), 1);
    a.to_air.as_mut().unwrap().data_source = "a sheet".into();
    assert!(solved(&board(vec![a], vec![])).unverified.is_empty());
}

#[test]
fn a_limit_of_the_person_is_compared_and_a_board_too_hot_gives_no_number() {
    let mut a = source("A", 1.0, Some(10.0));
    a.max_c = Some(29.0);
    assert!(solved(&board(vec![a.clone()], vec![])).over_limit());
    a.max_c = Some(31.0);
    assert!(!solved(&board(vec![a], vec![])).over_limit());
    let hot = board(vec![source("A", 100.0, Some(10.0))], vec![]);
    assert!(matches!(
        solve(&hot, &Config::default()),
        Err(ThlaError::OutOfValidity { .. })
    ));
}

#[test]
fn bad_boards_are_refused() {
    let two = || vec![source("A", 1.0, Some(10.0)), source("B", 1.0, Some(10.0))];
    let mut both = source("A", 1.0, Some(10.0));
    both.trace = Some(TraceHeat {
        current_a: 1.0,
        length_mm: 1.0,
        width_mm: 1.0,
        thickness_um: 35.0,
    });
    let mut empty_path = source("A", 1.0, None);
    empty_path.to_air = Some(HeatPath::default());
    let cases = [
        board(vec![], vec![]),
        board(vec![source(" ", 1.0, Some(1.0))], vec![]),
        board(vec![source("A", 1.0, Some(1.0)); 2], vec![]),
        board(vec![source("A", -1.0, Some(1.0))], vec![]),
        board(vec![source("A", f64::NAN, Some(1.0))], vec![]),
        board(vec![source("A", 1.0, Some(0.0))], vec![]),
        board(vec![both], vec![]),
        board(vec![empty_path], vec![]),
        board(two(), vec![coupling("A", "C", 1.0)]),
        board(two(), vec![coupling("A", "A", 1.0)]),
    ];
    for case in cases {
        assert!(
            matches!(
                solve(&case, &Config::default()),
                Err(ThlaError::BadInput { .. })
            ),
            "{case:?}"
        );
    }
    let small = Config {
        max_nodes: 1,
        ..Config::default()
    };
    assert!(matches!(
        solve(&board(two(), vec![]), &small),
        Err(ThlaError::TooLarge { .. })
    ));
}

#[test]
fn random_boards_keep_the_balance_and_no_node_cools_when_another_gives_more_power() {
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    let mut next = move |n: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state % n
    };
    for round in 0..50 {
        let n = 2 + next(8) as usize;
        let mut sources = Vec::new();
        for i in 0..n {
            let air = (i == 0 || next(2) == 0).then(|| 1.0 + next(20) as f64);
            sources.push(source(&format!("N{i}"), next(100) as f64 / 1000.0, air));
        }
        // a chain keeps every node joined to the first one, which reaches the air
        let mut couplings: Vec<Coupling> = (1..n)
            .map(|i| {
                coupling(
                    &format!("N{}", i - 1),
                    &format!("N{i}"),
                    1.0 + next(5) as f64,
                )
            })
            .collect();
        for _ in 0..next(4) {
            let (i, j) = (next(n as u64), next(n as u64));
            if i != j {
                couplings.push(coupling(&format!("N{i}"), &format!("N{j}"), 2.0));
            }
        }
        let mut case = board(sources, couplings);
        let before = solved(&case);
        assert!(
            close(before.total_power_w, before.total_to_air_w),
            "round {round}"
        );
        case.sources[n - 1].power_w = Some(case.sources[n - 1].power_w.unwrap() + 0.1);
        let after = solved(&case);
        for (a, b) in before.nodes.iter().zip(&after.nodes) {
            assert!(b.rise_k >= a.rise_k - 1e-9, "round {round} {}", a.id);
        }
    }
}

#[test]
fn the_report_is_written_in_the_eight_languages() {
    let mut a = source("A|1\nx", 1.0, Some(10.0));
    a.max_c = Some(21.0);
    let report = solved(&board(
        vec![a, source("B", 0.0, Some(10.0))],
        vec![coupling("A|1\nx", "B", 20.0)],
    ));
    let mut titles = std::collections::BTreeSet::new();
    for lang in Lang::ALL {
        let text = markdown(&report, lang);
        titles.insert(text.lines().next().unwrap().to_string());
        // a name of the person cannot break a row of the table
        let row = text.lines().find(|l| l.starts_with("| A/1 x |")).unwrap();
        assert_eq!(row.matches('|').count(), 9, "{row}");
        assert!(!text.contains('{'), "{text}");
    }
    assert_eq!(titles.len(), 8);
    assert!(markdown(&report, Lang::Es).contains("por encima del límite"));
    assert!(markdown(&report, Lang::Pt).contains("Dados que ninguém verificou"));
}

#[test]
fn the_board_command_prints_json_or_a_report_and_tells_a_limit_in_its_exit_code() {
    let work = tempfile::tempdir().unwrap();
    let file = work.path().join("board.json");
    let text = r#"{"ambient_c":20,"sources":[{"id":"U1","power_w":1,"max_c":25,"to_air":{"element":{"type":"resistance","k_per_w":10}}}]}"#;
    std::fs::write(&file, text).unwrap();
    let file = file.to_str().unwrap();
    let call = |list: &[&str]| {
        let args: Vec<String> = list.iter().map(|s| s.to_string()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run(&args, &mut out, &mut err);
        (code, String::from_utf8(out).unwrap())
    };
    let (code, out) = call(&["board", file]);
    assert_eq!(code, 1);
    assert!(out.contains("\"over_limit\": true"), "{out}");
    let (code, out) = call(&["board", file, "--report", "--lang", "de"]);
    assert_eq!(code, 1);
    assert!(out.starts_with("# Thermische"), "{out}");
    assert_eq!(call(&["board", file, "--report", "--lang", "xx"]).0, 2);
    assert_eq!(call(&["board", file, "--lang", "es"]).0, 2);
}

#[test]
fn the_example_board_is_solved() {
    let case: BoardCase =
        serde_json::from_str(include_str!("../examples/board-small.json")).unwrap();
    let report = solved(&case);
    assert!(!report.unverified.is_empty());
    assert!(close(report.total_power_w, report.total_to_air_w));
}
