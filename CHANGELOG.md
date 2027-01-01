# Changelog

All notable changes to this project are documented here.

## [Unreleased]

## [0.1.0] - Limits that cannot be hidden by rounding or settings

**Limits:** temperatures and convergence settings that would hide a result over the limit are refused, and the report no longer rounds to the limit.

**Report:** what a trace result does not cover is said.

### Fixed

- `max_temperature_c` is refused above 250, and `check` reports a rise wider than the range of validity of the result.
- The report no longer rounds a few milliwatts to nothing or a temperature just over its limit to the limit.
- A negative ambient temperature of a network is named as what is outside the range.
- The limit of elements also counts the ones inside the paths of a board.
- The result of a trace says that the rise can be many times lower on a real board.
- A change of documents only runs the tests, because they read those documents.

- **A coarse `convergence_k` is refused (fix):** at most 0.1 K, so the iteration of a trace cannot end far under its temperature and hide that it passes the limit.

- A zizmor check of the GitHub workflows runs on every pull request and push that changes them; it is advice, only findings of high severity or above fail the run.

## [0.0.9] - Fixes and improvements

- The third-party notices list every dependency of this version again.

- **`--help` and `-h` print the usage and end with 0 (fix).** They printed it on the error output as a wrong use (exit code 2), although the convention of the suite says that `--help` ends with 0.
- **The heat sources of a board and how they warm each other:** `board CASE.json` takes nodes with a power or a trace, paths to the air and between nodes, and gives the temperature of each node, what comes from its own power and from the others, the node that warms it most, the heat through every path, the balance of energy and the data nobody checked. `--report --lang` writes it in Markdown in the eight languages. A path through a laminate uses the thermal conductivity its manufacturer publishes in the materials database of EH3D-COMMON and is refused when the sheet publishes none; no power or resistance is taken from a table of the program. New setting `max_nodes`. Checked against cases solved by hand, never against a solver or a measurement.

### Changed

- **One word for one thing in the translations:** Spanish says "archivo" (it said "fichero" in places); Chinese says "机器" for the machine. The term the suite already used most was taken; no native speaker reviewed it.

## [0.0.8] - Shared command kit, one lint block and refreshed documents

### Changed

- Documentation: the At a glance table and the tests badge count the Rust tests together with the base tests, the stack names Rust, and the quick start, testing and build sections describe the Rust code (including that EH3D-COMMON must be cloned beside the repository)

- The requirement row of the project status in the eight READMEs gives the numbers of the register of requirements (implemented, prototype and planned).

- The README now starts with the name and e-mail of the author.

- The third-party notices list every dependency of this version again.

- **The lints are the same block in every Rust repository of the suite:** `[workspace.lints.rust]` refuses unsafe code and `[workspace.lints.clippy]` denies the default groups plus `dbg_macro`, `todo` and `unimplemented`; every package takes the block with `[lints] workspace = true`.

- **The checked output, the text of a file printed on one line and the bounded read of an input file come from the shared command kit:** `eh3d-cli-kit` of EH3D-COMMON holds what the command line carried as its own copy; the exit codes are the convention of the whole suite and do not change: 0 done, 1 a check that did not pass, 2 a wrong use or an input that cannot be used.

- **No workflow runs on a timer any more:** the scheduled triggers (and the notice sent to the central dashboard, where there was one) are removed, so GitHub Actions only works on the software of this repository when it changes or when a person starts it.

## [0.0.7] - Files are read with their size limit held, and a result that cannot be written is told, and many more tests of the estimates

- **19 more tests** of the Rust code (`tests/properties.rs`), with a fixed seed: the rise of a trace satisfies the balance of heat it was found from; more current never cools a trace, a better cooling or a wider trace never heats it, and the length of a trace does not change its rise; the rise of a network is the power times the sum of its resistances, equal branches in parallel divide the resistance and a parallel group is never above its smallest branch; every estimate carries its conditions and survives writing and reading again (the number may come back one unit away in the last digit of its 17, because the reader of JSON is not exact to the last digit; the conditions and the text come back as they were). And the refusals: a number that is not finite or not positive in every field, an ambient temperature out of range, a trace that would burn, sizes so extreme that a product overflows, a few steps that do not reach the convergence, a network nested past its limit (16 levels are allowed and 17 are not) or with more elements than the settings allow. No program code changed. Written on a branch and run on one computer only (`cargo clippy -D warnings` and `cargo test`).

- **Every code file carries the header of authorship with the mail of the author:** the name of the repository and the path of the file, the author with his mail and the licence; `tools/headers.py` writes it (`--write`) and `tools/ci_validate.py` fails on a code file without it.
- **The validation of the repository refuses the address of a real machine of the workshop:** `tools/ci_validate.py` (the shared copy) fails when a tracked file holds it and asks for an address of the documentation range (192.0.2.0/24).
- **A result that cannot be written ends with the exit code 2:** an error writing the result (a full disk, a closed pipe) was ignored and the program ended with 0 and a JSON cut short; every write and the flush at the end are now checked.
- **An input file is read with its size limit held while it is read:** only a regular file is read (a device or a named pipe is refused) and a file that grows past `max_file_bytes` after its size was looked at is refused instead of being read whole.
- **4 more tests** of the Rust code, for the above.

## [0.0.6] - Extreme sizes, non-finite values and files with a byte order mark are handled safely

- **The test count in the README is the current one:** the README in the eight languages says 79 tests of the Rust code, as the status page does; the translations have no native review.
- **A network or a trace with sizes so extreme that a product underflows or overflows gives no number instead of a rise of zero:** a resistance that came out as zero or infinity (a length of 1e-322 mm, a coefficient and an area that overflow, two branches whose conductances add up past the largest number) and a trace whose cooling is infinite printed `0 K` and exit code 0. They are now refused as outside the range of validity, with exit code 1.
- **The comparison of a reading with the model never agrees with a number that is not a number:** a reading or a model value of not-a-number or infinity, or an uncertainty or a noise that is not a number, made every comparison false and the verdict was `Agrees`. They give `NoReading` or `NoModelNumber`.
- **A case, a result or a settings file saved with a byte order mark is read:** editors of Windows put the mark at the start of a UTF-8 file and it was refused.
- **The settings refuse `max_file_bytes = 0`:** a limit of zero bytes would refuse every file.
- **17 more tests** of the Rust code: the extreme sizes in both calculations, every field that is not a finite number above zero, the two ends of the range of the air and of the source, a network nested very deep, the verdicts for numbers that are not numbers, the byte order mark in every file, a directory or a file that is not text as input, and the numbers of the settings.

## [0.0.5] - Extreme sizes and unreadable cases are refused

- **No result without a number:** a network with extreme sizes printed a result whose value was empty, with exit code 0. It is now refused as outside the range of validity.
- **A JSON array is no longer read as a case or a result:** the fields were taken by position, with no names to check. Only an object is read.
- **1 more test** of the Rust code, for the above.
- **A name read from a file can no longer forge a line of the output:** line breaks and control characters in the error messages are printed as spaces. What is compared, hashed and the exit codes do not change.
- **1 more test** of the Rust code, for the above.

## [0.0.4] - Simulated bench, requirement register and many more tests

- **More tests, for the shared tools of the base and for the thermal code:** `tools/test_shared_tools.py` adds 65 tests that run the lessons linter, the workflow check, the CHANGELOG check of a pull request and the banner check on small inputs made by the test itself (findings, baselines, exit codes and the shape of what they print). The Rust code gets 22 more: the rise of a trace does not depend on its length, a wider or thicker trace rises less, the same case gives the same bytes every time, an ambient below zero or at the highest temperature is out of validity, numbers at the extremes (1e-300 to the largest float) give an error or a finite rise and never a panic, the result of the settings carries their uncertainty and range, a text that is not a result is an error, every missing condition and every unusable range is named, the judge of the simulated bench stops exactly on the edge of the tolerance, and the seeded generator repeats for the same seed.

- **The threat model says what the code already does:** the rows of `docs/THREAT_MODEL.md` that have a mitigation in the code and a test for it are marked `partial` and name the tests and what is still not covered; the rows without either stay `planned`.

- **A simulated bench (`sim`):** a thermocouple on the trace made of the model itself with an offset, noise, a drift, dropouts, a sensor that has not connected yet, one that sticks and one that saturates, and a ramp of the current that ends at the first current the model refuses, with a verdict for each step (the reading agrees with the uncertainty of the result, the model says too little or too much, no reading, no number from the model). It lets the comparison with a reading be tried on every kind of bad reading before there is a bench; the plant is the model, so it says nothing about how good the model is. Eight new tests (29 in all) with fixed seeds cover each fault and 30 seeded campaigns. Nothing was measured.
- **The register of requirements names a test for each row:** `docs/REQUIREMENTS.md` has one row for each capability with an identifier (`THLA-001` on), its state (planned, prototype, implemented or validated), how far it is (done, partial, pending or blocked), its evidence (simulator, host-test or none), the test that shows it and its limits; a capability that is not written names the test that will show it. `tests/reqs.rs` reads the table and fails when a test does not exist, when a state does not agree with the progress or the evidence, when `docs/STATUS.md` does not say the same numbers, when a README does not link the documents or when a document holds a date or a private reference. `docs/SCOPE.md`, `docs/STATUS.md` and `docs/NOT_YET.md` are rewritten to the same shape and the eight READMEs link the five documents.
- The shared workflow checker (`tools/workflow_hygiene.py`) is the current one of the documentation hub: the filters under a trigger (branches, paths, types) are no longer read as events.

## [0.0.3] - Shared validation checks, split CI workflows and pinned Rust toolchain

- **The shared validation tools are updated:** the validator also runs the workflow and lessons checks of the suite with their latest rules, including a check to run before every push.
- **The CI validation checks the workflows and the lessons of past CI failures against a baseline:** `tools/workflow_hygiene.py` and `tools/lessons_lint.py` (copies of the shared tools) run in the validation, and only findings that are not in `tools/workflow_hygiene_baseline.json` and `tools/lessons_lint_baseline.json` fail it, so what exists today stays as it is and a new one is caught. `python tools/workflow_hygiene.py --root . --detail` and `python tools/lessons_lint.py --repo .` list the findings.
- **The validation of the CI is the reusable one of the documentation hub:** the job `validate` calls `validate.yml` of EH3D-DOCS (pinned by commit) and the check of the CHANGELOG is a job of its own.
- **The CI is split in two workflows:** the validation of the repository (manifest, documentation, pictures, tools) stays in `ci.yml` and the Rust jobs move to `rust.yml`, which does not run for a change that only touches Markdown files or pictures, so a change of the documentation no longer builds the code on two systems, and they keep a cache of the build. The names of the jobs are the same.
- **The Rust toolchain is pinned:** `rust-toolchain.toml` fixes the version of Rust (the same one in every repository of the suite) with `rustfmt` and `clippy`, the workflows install that version and not `stable`, so a new release of Rust cannot turn the CI red by itself.

## [0.0.2] - First release: the library, the command line, the stable error codes and the tests

- Add the library: the temperature rise of a copper trace with a current (Joule effect with temperature-dependent resistance, cooling by convection) and across a network of thermal resistances in series and parallel.
- Refuse a result that lacks hypotheses, boundary conditions, materials, uncertainty, limitations or range of validity, and give no number for a case out of range or without convergence, with stable codes `PHOENIX-THLA-001` to `PHOENIX-THLA-004`.
- Add the command line (`trace`, `network`, `check`) and a settings file for the material values, the range and the iteration; run format, lints and tests of the Rust code on Linux and Windows in the CI.
- **Brand:** Add the application icon and the logos of the program.
- **Shared checks updated:** the validator also compares the badge and the Version row of the README with the manifest, fails when one of its checks cannot run, and the CHANGELOG step of the workflow reads the base branch from the environment.
- **The workflows are hardened:** every action is pinned by its commit with its version in a comment, and the checkouts keep no credentials.

## [0.0.1] - The base of the repository

- **The base that every repository of the suite has:** the manifest, the README files in eight languages, this changelog, the CI workflow, the issue and pull-request templates, and the shared checks of EH3D-DOCS (the repository check and the drawers of the two README pictures).
- **A planned project, described honestly:** the scope, the requirements (all planned), the relations with other repositories, the threat model, the decisions that apply and the rules for writing code are in `docs/`; there is no code yet.
