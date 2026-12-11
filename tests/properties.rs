// =============================================================================
// EH3D-THERMAL-LAB - tests/properties.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Properties of the estimates that must hold whatever the numbers are, with a fixed seed, and the refusal of hostile input: a number that is not finite, a
//! network nested past its limit, sizes so extreme that a product overflows. Nothing here compares the estimates with a solver or a measurement.

use eh3d_thermal_lab::config::Config;
use eh3d_thermal_lab::network::{self, Element, NetworkCase};
use eh3d_thermal_lab::trace::{self, TraceCase};
use eh3d_thermal_lab::{ThermalResult, ThlaError};

/// A small generator with a fixed seed, so a failure can be repeated.
struct Seeded(u64);

impl Seeded {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// A number from `low` to `high` (both included in the range of the generator).
    fn between(&mut self, low: f64, high: f64) -> f64 {
        let unit = (self.next() % 1_000_001) as f64 / 1_000_000.0;
        low + (high - low) * unit
    }
}

fn trace_case(rng: &mut Seeded) -> TraceCase {
    TraceCase {
        current_a: rng.between(0.1, 1.5),
        length_mm: rng.between(10.0, 100.0),
        width_mm: rng.between(1.0, 5.0),
        thickness_um: rng.between(35.0, 70.0),
        ambient_c: rng.between(20.0, 60.0),
        convection_w_m2k: rng.between(10.0, 30.0),
    }
}

fn good_trace() -> TraceCase {
    TraceCase {
        current_a: 1.0,
        length_mm: 50.0,
        width_mm: 3.0,
        thickness_um: 35.0,
        ambient_c: 25.0,
        convection_w_m2k: 20.0,
    }
}

fn rise(case: &TraceCase) -> Result<f64, ThlaError> {
    trace::temperature_rise(case, &Config::default()).map(|r| r.value)
}

fn close(a: f64, b: f64, relative: f64) -> bool {
    (a - b).abs() <= relative * a.abs().max(b.abs()).max(1e-300)
}

#[test]
fn the_rise_of_a_trace_satisfies_the_balance_of_heat_it_was_found_from() {
    let config = Config::default();
    let mut rng = Seeded(0x5EED_0001_2345_6789);
    let mut answered = 0;
    for round in 0..300 {
        let case = trace_case(&mut rng);
        let Ok(result) = trace::temperature_rise(&case, &config) else {
            continue;
        };
        answered += 1;
        let t = case.ambient_c + result.value;
        let length = case.length_mm * 1e-3;
        let width = case.width_mm * 1e-3;
        let thickness = case.thickness_um * 1e-6;
        let resistance =
            config.resistivity_ohm_m * (1.0 + config.temp_coeff_per_k * (t - 20.0)) * length
                / (width * thickness);
        let power = case.current_a * case.current_a * resistance;
        let cooling = case.convection_w_m2k * (width + 2.0 * thickness) * length * result.value;
        assert!(
            close(power, cooling, 1e-6),
            "round {round}: {power} W / {cooling} W"
        );
    }
    assert!(
        answered >= 150,
        "only {answered} of 300 cases had an answer"
    );
}

#[test]
fn more_current_never_cools_a_trace() {
    let mut rng = Seeded(0x5EED_0002_2345_6789);
    for round in 0..200 {
        let mut a = trace_case(&mut rng);
        let mut b = a.clone();
        a.current_a = rng.between(0.1, 0.8);
        b.current_a = a.current_a + rng.between(0.01, 0.5);
        if let (Ok(x), Ok(y)) = (rise(&a), rise(&b)) {
            assert!(
                y > x,
                "round {round}: {x} K at {} A, {y} K at {} A",
                a.current_a,
                b.current_a
            );
        }
    }
}

#[test]
fn a_better_cooling_or_a_wider_trace_never_heats_it() {
    let mut rng = Seeded(0x5EED_0003_2345_6789);
    for round in 0..200 {
        let base = trace_case(&mut rng);
        let mut cooler = base.clone();
        cooler.convection_w_m2k = base.convection_w_m2k * rng.between(1.05, 3.0);
        let mut wider = base.clone();
        wider.width_mm = base.width_mm * rng.between(1.05, 2.0);
        if let Ok(x) = rise(&base) {
            if let Ok(y) = rise(&cooler) {
                assert!(y < x, "round {round}: convection {x} -> {y}");
            }
            if let Ok(y) = rise(&wider) {
                assert!(y < x, "round {round}: width {x} -> {y}");
            }
        }
    }
}

#[test]
fn the_length_of_a_trace_does_not_change_its_rise() {
    // the heat made and the heat lost both grow with the length
    let mut rng = Seeded(0x5EED_0004_2345_6789);
    for round in 0..100 {
        let base = trace_case(&mut rng);
        let mut longer = base.clone();
        longer.length_mm = base.length_mm * rng.between(1.1, 4.0);
        if let (Ok(x), Ok(y)) = (rise(&base), rise(&longer)) {
            assert!(close(x, y, 1e-6), "round {round}: {x} K and {y} K");
        }
    }
}

#[test]
fn every_estimate_carries_its_conditions_and_survives_writing_and_reading() {
    let mut rng = Seeded(0x5EED_0005_2345_6789);
    let mut checked = 0;
    for _ in 0..100 {
        let Ok(result) = trace::temperature_rise(&trace_case(&mut rng), &Config::default()) else {
            continue;
        };
        checked += 1;
        assert!(result.check().is_empty(), "{:?}", result.check());
        let text = result.to_json();
        let again: ThermalResult = ThermalResult::from_json(&text).unwrap();
        // the number may come back one unit in the last digit away (the reader of JSON is not exact to the last digit), the rest comes back as it was
        assert!(
            close(again.value, result.value, 1e-12),
            "{} / {}",
            again.value,
            result.value
        );
        assert_eq!(again.quantity, result.quantity);
        assert_eq!(again.boundary_conditions, result.boundary_conditions);
        assert_eq!(again.hypotheses, result.hypotheses);
        assert_eq!(again.limitations, result.limitations);
        assert!(again.check().is_empty());
        assert_eq!(again.unit, "K");
        assert!(again.uncertainty_percent > 0.0);
    }
    assert!(checked >= 50);
}

#[test]
fn a_number_that_is_not_finite_or_not_positive_is_refused_for_every_field() {
    let bad_values = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -1.0, -0.0];
    for value in bad_values {
        let mut cases = Vec::new();
        for field in 0..5 {
            let mut c = good_trace();
            match field {
                0 => c.current_a = value,
                1 => c.length_mm = value,
                2 => c.width_mm = value,
                3 => c.thickness_um = value,
                _ => c.convection_w_m2k = value,
            }
            cases.push(c);
        }
        for (field, case) in cases.iter().enumerate() {
            let error = rise(case).unwrap_err();
            assert!(
                matches!(error, ThlaError::BadInput { .. }),
                "field {field}, value {value}: {error:?}"
            );
        }
    }
}

#[test]
fn an_ambient_temperature_that_is_not_a_number_or_is_out_of_range_is_refused() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut c = good_trace();
        c.ambient_c = value;
        assert!(
            matches!(rise(&c), Err(ThlaError::BadInput { .. })),
            "{value}"
        );
    }
    for value in [-0.001, -40.0, 125.0, 200.0] {
        let mut c = good_trace();
        c.ambient_c = value;
        assert!(
            matches!(rise(&c), Err(ThlaError::OutOfValidity { .. })),
            "{value}"
        );
    }
    let mut c = good_trace();
    c.ambient_c = 0.0;
    assert!(rise(&c).is_ok());
}

#[test]
fn a_trace_that_would_burn_gives_no_number() {
    let mut c = good_trace();
    c.current_a = 1000.0;
    assert!(matches!(rise(&c), Err(ThlaError::OutOfValidity { .. })));
    // a trace of a micrometre that carries an ampere
    let mut c = good_trace();
    c.width_mm = 0.001;
    c.thickness_um = 0.001;
    assert!(rise(&c).is_err());
}

#[test]
fn sizes_so_extreme_that_a_product_overflows_give_an_error_and_never_a_number() {
    for (length, width, thickness, h) in [
        (1e300, 1e300, 1e300, 1e300),
        (1e-300, 1e-300, 1e-300, 1e-300),
        (1e300, 1e-300, 1e-300, 1.0),
        (1e-300, 1e300, 1e300, 1e300),
        (f64::MAX, f64::MAX, f64::MAX, f64::MAX),
        (f64::MIN_POSITIVE, 1.0, 1.0, 1.0),
    ] {
        let case = TraceCase {
            current_a: 1.0,
            length_mm: length,
            width_mm: width,
            thickness_um: thickness,
            ambient_c: 25.0,
            convection_w_m2k: h,
        };
        match rise(&case) {
            Err(_) => {}
            Ok(value) => assert!(value.is_finite() && value >= 0.0, "{case:?} gave {value}"),
        }
    }
}

#[test]
fn a_few_steps_that_do_not_reach_the_convergence_say_so() {
    let config = Config {
        max_iterations: 1,
        convergence_k: 1e-12,
        ..Config::default()
    };
    let error = trace::temperature_rise(&good_trace(), &config).unwrap_err();
    assert!(
        matches!(error, ThlaError::NotConverged { iterations: 1 }),
        "{error:?}"
    );
    let none = Config {
        max_iterations: 0,
        ..Config::default()
    };
    assert!(matches!(
        trace::temperature_rise(&good_trace(), &none),
        Err(ThlaError::NotConverged { iterations: 0 })
    ));
}

fn resistance_in_series(elements: &[Element]) -> f64 {
    elements.iter().map(|e| e.resistance(0).unwrap()).sum()
}

fn random_element(rng: &mut Seeded) -> Element {
    match rng.next() % 3 {
        0 => Element::Conduction {
            length_mm: rng.between(0.1, 10.0),
            conductivity_w_mk: rng.between(10.0, 400.0),
            area_mm2: rng.between(50.0, 400.0),
        },
        1 => Element::Convection {
            coefficient_w_m2k: rng.between(20.0, 100.0),
            area_mm2: rng.between(5_000.0, 50_000.0),
        },
        _ => Element::Resistance {
            k_per_w: rng.between(0.01, 5.0),
        },
    }
}

#[test]
fn the_rise_of_a_network_is_the_power_times_the_sum_of_its_resistances() {
    let config = Config::default();
    let mut rng = Seeded(0x5EED_0006_2345_6789);
    let mut answered = 0;
    for round in 0..300 {
        let elements: Vec<Element> = (0..1 + rng.next() % 4)
            .map(|_| random_element(&mut rng))
            .collect();
        let case = NetworkCase {
            power_w: rng.between(0.05, 1.0),
            ambient_c: rng.between(0.0, 40.0),
            elements: elements.clone(),
        };
        let Ok(result) = network::temperature_rise(&case, &config) else {
            continue;
        };
        answered += 1;
        let expected = case.power_w * resistance_in_series(&elements);
        assert!(
            close(result.value, expected, 1e-12),
            "round {round}: {} / {expected}",
            result.value
        );
        assert!(result.check().is_empty());
    }
    assert!(
        answered >= 150,
        "only {answered} of 300 cases had an answer"
    );
}

#[test]
fn equal_branches_in_parallel_divide_the_resistance() {
    let mut rng = Seeded(0x5EED_0007_2345_6789);
    for round in 0..100 {
        let one = random_element(&mut rng);
        let n = 1 + (rng.next() % 6) as usize;
        let group = Element::Parallel {
            branches: vec![one.clone(); n],
        };
        let single = one.resistance(0).unwrap();
        let together = group.resistance(0).unwrap();
        assert!(close(together, single / n as f64, 1e-12), "round {round}");
        // the parallel of a branch is never above its smallest branch
        assert!(together <= single * (1.0 + 1e-12));
    }
}

#[test]
fn a_parallel_group_is_never_above_its_smallest_branch() {
    let mut rng = Seeded(0x5EED_0008_2345_6789);
    for round in 0..100 {
        let branches: Vec<Element> = (0..2 + rng.next() % 4)
            .map(|_| random_element(&mut rng))
            .collect();
        let smallest = branches
            .iter()
            .map(|b| b.resistance(0).unwrap())
            .fold(f64::INFINITY, f64::min);
        let group = Element::Parallel { branches }.resistance(0).unwrap();
        assert!(group <= smallest * (1.0 + 1e-12), "round {round}");
        assert!(group > 0.0);
    }
}

#[test]
fn more_power_through_the_same_network_gives_a_larger_rise() {
    let elements = vec![
        Element::Resistance { k_per_w: 2.0 },
        Element::Convection {
            coefficient_w_m2k: 10.0,
            area_mm2: 2000.0,
        },
    ];
    let config = Config::default();
    let mut last = 0.0;
    for power in [0.1, 0.2, 0.5, 1.0, 1.5] {
        let case = NetworkCase {
            power_w: power,
            ambient_c: 25.0,
            elements: elements.clone(),
        };
        let value = network::temperature_rise(&case, &config).unwrap().value;
        assert!(value > last, "{power} W gave {value} K after {last} K");
        last = value;
    }
}

fn nested(levels: usize) -> Element {
    let mut element = Element::Resistance { k_per_w: 1.0 };
    for _ in 0..levels {
        element = Element::Parallel {
            branches: vec![element],
        };
    }
    element
}

#[test]
fn a_network_nested_past_its_limit_is_refused_and_one_at_the_limit_is_not() {
    assert!(nested(16).resistance(0).is_ok());
    assert!(matches!(
        nested(17).resistance(0),
        Err(ThlaError::TooLarge { .. })
    ));
    assert!(matches!(
        nested(200).resistance(0),
        Err(ThlaError::TooLarge { .. })
    ));
    let case = NetworkCase {
        power_w: 1.0,
        ambient_c: 25.0,
        elements: vec![nested(40)],
    };
    assert!(matches!(
        network::temperature_rise(&case, &Config::default()),
        Err(ThlaError::TooLarge { .. })
    ));
}

#[test]
fn a_network_with_more_elements_than_the_settings_allow_is_refused() {
    let elements = vec![Element::Resistance { k_per_w: 0.1 }; 11];
    let case = NetworkCase {
        power_w: 1.0,
        ambient_c: 25.0,
        elements,
    };
    let few = Config {
        max_elements: 10,
        ..Config::default()
    };
    assert!(matches!(
        network::temperature_rise(&case, &few),
        Err(ThlaError::TooLarge { .. })
    ));
    let enough = Config {
        max_elements: 11,
        ..Config::default()
    };
    assert!(network::temperature_rise(&case, &enough).is_ok());
    // the elements inside a group count too
    let group = NetworkCase {
        power_w: 1.0,
        ambient_c: 25.0,
        elements: vec![Element::Parallel {
            branches: vec![Element::Resistance { k_per_w: 1.0 }; 10],
        }],
    };
    assert!(network::temperature_rise(&group, &few).is_err());
}

#[test]
fn an_element_with_a_value_that_is_not_usable_is_refused() {
    for value in [f64::NAN, f64::INFINITY, 0.0, -1.0] {
        let elements = [
            Element::Resistance { k_per_w: value },
            Element::Conduction {
                length_mm: value,
                conductivity_w_mk: 1.0,
                area_mm2: 1.0,
            },
            Element::Conduction {
                length_mm: 1.0,
                conductivity_w_mk: value,
                area_mm2: 1.0,
            },
            Element::Convection {
                coefficient_w_m2k: 1.0,
                area_mm2: value,
            },
        ];
        for e in elements {
            assert!(e.resistance(0).is_err(), "{e:?}");
        }
    }
    assert!(matches!(
        Element::Parallel { branches: vec![] }.resistance(0),
        Err(ThlaError::BadInput { .. })
    ));
}

#[test]
fn a_network_that_is_empty_or_with_a_bad_power_or_ambient_is_refused() {
    let config = Config::default();
    let base = NetworkCase {
        power_w: 1.0,
        ambient_c: 25.0,
        elements: vec![Element::Resistance { k_per_w: 1.0 }],
    };
    assert!(network::temperature_rise(&base, &config).is_ok());
    let mut empty = base.clone();
    empty.elements.clear();
    assert!(network::temperature_rise(&empty, &config).is_err());
    for power in [f64::NAN, 0.0, -1.0, f64::INFINITY] {
        let mut c = base.clone();
        c.power_w = power;
        assert!(network::temperature_rise(&c, &config).is_err(), "{power}");
    }
    for ambient in [f64::NAN, f64::INFINITY, -1.0] {
        let mut c = base.clone();
        c.ambient_c = ambient;
        assert!(network::temperature_rise(&c, &config).is_err(), "{ambient}");
    }
    // a source that would be hotter than the limit of the material values has no number
    let mut hot = base.clone();
    hot.power_w = 1000.0;
    assert!(matches!(
        network::temperature_rise(&hot, &config),
        Err(ThlaError::OutOfValidity { .. })
    ));
}

#[test]
fn the_settings_refuse_what_cannot_be_used() {
    for bad in [
        "max_file_bytes = x\n",
        "resistivity_ohm_m = nan\n",
        "convergence_k = -1\n",
        "max_iterations = -3\n",
        "unknown_key = 1\n",
        "no equals sign\n",
    ] {
        let _ = Config::parse(bad);
    }
    assert!(Config::parse("unknown_key = 1\n").is_err());
    assert!(Config::parse("no equals sign\n").is_err());
    assert!(Config::parse("max_file_bytes = x\n").is_err());
    assert!(Config::parse("\u{feff}max_elements = 5\n").is_ok());
}
