// =============================================================================
// EH3D-THERMAL-LAB - src/board.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The heat sources of a board and how they warm each other.
//!
//! Each source (or any point of interest) is one node at one temperature. A node may lose heat to the air and may be joined to other nodes by
//! thermal paths; the temperatures are found by solving the linear network, so a source warms its neighbours. Every power and every path is
//! given by the person, with where it came from and whether somebody checked it: nothing is taken from a table of this program. The one
//! exception is asked for by name: a path through a laminate of the materials database of the suite (`eh3d-materials`) uses the thermal
//! conductivity that its manufacturer publishes, and is refused when the sheet publishes none.

use crate::config::Config;
use crate::error::ThlaError;
use crate::network::Element;
use crate::trace::positive;
use eh3d_materials::Database;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A piece of a laminate that carries heat: a slab of a material of the materials database.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Laminate {
    /// The identifier of the material, `<manufacturer>/<name>`.
    pub material: String,
    /// The length along the heat flow in millimetres.
    pub length_mm: f64,
    /// The section in square millimetres.
    pub area_mm2: f64,
}

/// A path of heat: an element of a network or a piece of a laminate (exactly one of the two).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeatPath {
    /// A conduction, a convection, a resistance or a group of parallel branches.
    #[serde(default)]
    pub element: Option<Element>,
    /// A slab of a material of the materials database.
    #[serde(default)]
    pub laminate: Option<Laminate>,
    /// Where the numbers came from (a data sheet, a measurement); empty means nobody said.
    #[serde(default)]
    pub data_source: String,
    /// A person checked the numbers.
    #[serde(default)]
    pub verified: bool,
}

/// A copper trace that heats by the current it carries.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TraceHeat {
    /// The current in amperes (direct current or the RMS value).
    pub current_a: f64,
    /// The length in millimetres.
    pub length_mm: f64,
    /// The width in millimetres.
    pub width_mm: f64,
    /// The copper thickness in micrometres.
    pub thickness_um: f64,
}

/// One node of the board: a heat source, or a point with no power of its own.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// The name, such as a reference designator.
    pub id: String,
    /// A fixed power in watts.
    #[serde(default)]
    pub power_w: Option<f64>,
    /// Or a trace whose power grows with its temperature.
    #[serde(default)]
    pub trace: Option<TraceHeat>,
    /// The path from the node to the air.
    #[serde(default)]
    pub to_air: Option<HeatPath>,
    /// The highest temperature the person accepts for the node, in degrees Celsius.
    #[serde(default)]
    pub max_c: Option<f64>,
    /// Where the power (or the current and the sizes) came from.
    #[serde(default)]
    pub data_source: String,
    /// A person checked it.
    #[serde(default)]
    pub verified: bool,
}

/// A path between two nodes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Coupling {
    /// The two nodes.
    pub between: [String; 2],
    /// The path of heat.
    pub path: HeatPath,
}

/// A board: its nodes, the paths between them and the air around it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoardCase {
    /// The temperature of the air in degrees Celsius.
    pub ambient_c: f64,
    /// The nodes.
    pub sources: Vec<Source>,
    /// The paths between nodes.
    #[serde(default)]
    pub couplings: Vec<Coupling>,
}

/// What is found for one node.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NodeResult {
    /// The name.
    pub id: String,
    /// The power it gives off, in watts.
    pub power_w: f64,
    /// Its temperature in degrees Celsius.
    pub temperature_c: f64,
    /// Its rise above the air in kelvin.
    pub rise_k: f64,
    /// The part of the rise made by its own power.
    pub own_rise_k: f64,
    /// The part of the rise made by the power of the other nodes.
    pub from_others_k: f64,
    /// The other node that warms it most, if any does.
    pub largest_other: Option<String>,
    /// How much that node warms it, in kelvin.
    pub largest_other_k: f64,
    /// The heat that leaves it to the air, in watts.
    pub to_air_w: f64,
    /// The limit the person gave.
    pub max_c: Option<f64>,
    /// Whether the temperature is above that limit.
    pub over_limit: bool,
}

/// The heat that goes through one path between two nodes.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CouplingResult {
    /// The two nodes, as written.
    pub between: [String; 2],
    /// The thermal resistance of the path in kelvin per watt.
    pub k_per_w: f64,
    /// The heat from the first node to the second in watts (negative: the other way).
    pub heat_w: f64,
}

/// A datum that the result rests on and that nobody checked, or whose origin nobody wrote.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Unchecked {
    /// The node, or the two nodes of a path.
    pub what: String,
    /// `power`, `to_air` or `coupling`.
    pub datum: &'static str,
    /// Where it came from, empty when nobody said.
    pub data_source: String,
}

/// The estimate of a board.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BoardReport {
    /// Always `estimate`.
    pub kind: &'static str,
    /// The temperature of the air.
    pub ambient_c: f64,
    /// The nodes in the order of the case.
    pub nodes: Vec<NodeResult>,
    /// The paths between nodes in the order of the case.
    pub couplings: Vec<CouplingResult>,
    /// The power of all the nodes.
    pub total_power_w: f64,
    /// The heat that reaches the air from all the nodes: the balance of energy.
    pub total_to_air_w: f64,
    /// The data nobody checked.
    pub unverified: Vec<Unchecked>,
    /// The laminates of the materials database that were used, with the conductivity and the sheet it comes from.
    pub materials: Vec<String>,
    /// The uncertainty in percent: a placeholder of the settings, not a measured value.
    pub uncertainty_percent: f64,
}

impl BoardReport {
    /// Whether a node is above the limit the person gave for it.
    pub fn over_limit(&self) -> bool {
        self.nodes.iter().any(|n| n.over_limit)
    }

    /// The report as pretty JSON.
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}

fn bad(what: impl Into<String>) -> ThlaError {
    ThlaError::BadInput { what: what.into() }
}

fn extreme() -> ThlaError {
    ThlaError::OutOfValidity {
        what: "the sizes of the case are too extreme to solve with a balance of energy".into(),
    }
}

/// The resistance of a path, and the line that says which material it used.
fn resistance(path: &HeatPath, database: &Database) -> Result<(f64, Option<String>), ThlaError> {
    match (&path.element, &path.laminate) {
        (Some(element), None) => Ok((element.resistance(0)?, None)),
        (None, Some(laminate)) => {
            let material = database.get(&laminate.material).ok_or_else(|| {
                bad(format!(
                    "the materials database has no material `{}`",
                    laminate.material
                ))
            })?;
            let conductivity = material.thermal_conductivity_w_mk.ok_or_else(|| {
                bad(format!(
                    "the sheet of `{}` publishes no thermal conductivity: give the path as a conduction with a value and its source",
                    material.id
                ))
            })?;
            let slab = Element::Conduction {
                length_mm: laminate.length_mm,
                conductivity_w_mk: conductivity,
                area_mm2: laminate.area_mm2,
            };
            let sheet = material
                .source
                .as_ref()
                .or_else(|| material.sources.first())
                .map_or("no sheet named", |s| s.pdf.as_str());
            let line = format!("{}: {conductivity} W/(m K), {sheet}", material.id);
            Ok((slab.resistance(0)?, Some(line)))
        }
        _ => Err(bad(
            "a path of heat is either an `element` or a `laminate`, exactly one of the two",
        )),
    }
}

/// The inverse of a symmetric matrix with a dominant diagonal (the conductances of a network where every part reaches the air).
fn invert(mut a: Vec<Vec<f64>>) -> Result<Vec<Vec<f64>>, ThlaError> {
    let n = a.len();
    let mut inverse: Vec<Vec<f64>> = (0..n)
        .map(|i| (0..n).map(|j| if i == j { 1.0 } else { 0.0 }).collect())
        .collect();
    for col in 0..n {
        let pivot = a[col][col];
        if !(pivot.is_finite() && pivot > 0.0) {
            return Err(extreme());
        }
        for k in 0..n {
            a[col][k] /= pivot;
            inverse[col][k] /= pivot;
        }
        let row_a = a[col].clone();
        let row_i = inverse[col].clone();
        for row in 0..n {
            let factor = a[row][col];
            if row == col || factor == 0.0 {
                continue;
            }
            for k in 0..n {
                a[row][k] -= factor * row_a[k];
                inverse[row][k] -= factor * row_i[k];
            }
        }
    }
    Ok(inverse)
}

/// Solve the board: the temperature of every node, what each one owes to the others and the balance of energy.
///
/// A node with no path to the air, neither its own nor through other nodes, has no steady temperature and is refused. A node hotter than
/// `max_temperature_c` puts the case out of validity, and a power that grows faster than the cooling ends the same way: there is no number.
pub fn solve(case: &BoardCase, config: &Config) -> Result<BoardReport, ThlaError> {
    let n = case.sources.len();
    if n == 0 {
        return Err(bad("the board has no nodes"));
    }
    if n > config.max_nodes {
        return Err(ThlaError::TooLarge {
            what: "nodes of the board",
        });
    }
    if case.couplings.len() > config.max_elements {
        return Err(ThlaError::TooLarge {
            what: "paths between nodes",
        });
    }
    // the limit of elements counts the ones inside every path, as in a network of its own
    let elements: usize = case
        .couplings
        .iter()
        .map(|c| &c.path)
        .chain(case.sources.iter().filter_map(|s| s.to_air.as_ref()))
        .filter_map(|p| p.element.as_ref())
        .map(Element::count)
        .sum();
    if elements > config.max_elements {
        return Err(ThlaError::TooLarge {
            what: "elements of the network",
        });
    }
    if !case.ambient_c.is_finite() {
        return Err(bad("ambient_c must be a finite number"));
    }
    if case.ambient_c < 0.0 || case.ambient_c >= config.max_temperature_c {
        return Err(ThlaError::OutOfValidity {
            what: format!(
                "the ambient temperature {} C is outside 0 to {} C",
                case.ambient_c, config.max_temperature_c
            ),
        });
    }
    let database = Database::embedded().map_err(|e| bad(e.to_string()))?;
    let mut ids = BTreeMap::new();
    let mut conductance = vec![vec![0.0f64; n]; n];
    let mut to_air = vec![0.0f64; n];
    let mut unverified = Vec::new();
    let mut materials = Vec::new();
    let mut note = |what: &str, datum: &'static str, data_source: &str, verified: bool| {
        if !verified || data_source.trim().is_empty() {
            unverified.push(Unchecked {
                what: what.to_string(),
                datum,
                data_source: data_source.to_string(),
            });
        }
    };
    for (i, s) in case.sources.iter().enumerate() {
        if s.id.trim().is_empty() {
            return Err(bad("a node has no id"));
        }
        if ids.insert(s.id.as_str(), i).is_some() {
            return Err(bad(format!("two nodes are called `{}`", s.id)));
        }
        match (s.power_w, &s.trace) {
            (Some(_), Some(_)) => {
                return Err(bad(format!(
                    "node `{}` has a power and a trace: give one of them",
                    s.id
                )))
            }
            (Some(power), None) => {
                if !(power.is_finite() && power >= 0.0) {
                    return Err(bad(format!(
                        "the power of node `{}` must be a finite number, zero or above",
                        s.id
                    )));
                }
                note(&s.id, "power", &s.data_source, s.verified);
            }
            (None, Some(t)) => {
                positive("current_a", t.current_a)?;
                positive("length_mm", t.length_mm)?;
                positive("width_mm", t.width_mm)?;
                positive("thickness_um", t.thickness_um)?;
                note(&s.id, "power", &s.data_source, s.verified);
            }
            (None, None) => {}
        }
        if let Some(limit) = s.max_c {
            if !limit.is_finite() {
                return Err(bad(format!("max_c of node `{}` is not finite", s.id)));
            }
        }
        if let Some(path) = &s.to_air {
            let (r, material) = resistance(path, &database)?;
            materials.extend(material);
            to_air[i] = 1.0 / r;
            conductance[i][i] += to_air[i];
            note(&s.id, "to_air", &path.data_source, path.verified);
        }
    }
    let mut paths = Vec::with_capacity(case.couplings.len());
    let mut neighbours = vec![Vec::new(); n];
    for c in &case.couplings {
        let [a, b] = &c.between;
        let find = |id: &String| {
            ids.get(id.as_str())
                .copied()
                .ok_or_else(|| bad(format!("a path names `{id}`, which is not a node")))
        };
        let (i, j) = (find(a)?, find(b)?);
        if i == j {
            return Err(bad(format!("a path joins `{a}` with itself")));
        }
        let (r, material) = resistance(&c.path, &database)?;
        materials.extend(material);
        let g = 1.0 / r;
        conductance[i][i] += g;
        conductance[j][j] += g;
        conductance[i][j] -= g;
        conductance[j][i] -= g;
        neighbours[i].push(j);
        neighbours[j].push(i);
        note(
            &format!("{a} - {b}"),
            "coupling",
            &c.path.data_source,
            c.path.verified,
        );
        paths.push((i, j, r));
    }
    // every node must reach the air
    let mut reached: Vec<bool> = to_air.iter().map(|g| *g > 0.0).collect();
    let mut pending: Vec<usize> = (0..n).filter(|i| reached[*i]).collect();
    while let Some(i) = pending.pop() {
        for &j in &neighbours[i] {
            if !reached[j] {
                reached[j] = true;
                pending.push(j);
            }
        }
    }
    if let Some(i) = reached.iter().position(|r| !r) {
        return Err(bad(format!(
            "node `{}` has no path to the air, so it has no steady temperature",
            case.sources[i].id
        )));
    }
    let inverse = invert(conductance)?;

    let power_at = |i: usize, t: f64| -> f64 {
        let s = &case.sources[i];
        match &s.trace {
            Some(trace) => {
                let resistance = config.resistivity_ohm_m
                    * (1.0 + config.temp_coeff_per_k * (t - 20.0))
                    * (trace.length_mm * 1e-3)
                    / (trace.width_mm * 1e-3 * trace.thickness_um * 1e-6);
                trace.current_a * trace.current_a * resistance
            }
            None => s.power_w.unwrap_or(0.0),
        }
    };
    let too_hot = || ThlaError::OutOfValidity {
        what: format!(
            "a node would pass {} C, where the material values are not used",
            config.max_temperature_c
        ),
    };
    let mut temperature = vec![case.ambient_c; n];
    let mut power = vec![0.0; n];
    let mut converged = false;
    for _ in 0..config.max_iterations {
        for (i, p) in power.iter_mut().enumerate() {
            *p = power_at(i, temperature[i]);
        }
        let mut change = 0.0f64;
        for i in 0..n {
            let next = case.ambient_c
                + inverse[i]
                    .iter()
                    .zip(&power)
                    .map(|(z, p)| z * p)
                    .sum::<f64>();
            if !next.is_finite() || next > config.max_temperature_c {
                return Err(too_hot());
            }
            change = change.max((next - temperature[i]).abs());
            temperature[i] = next;
        }
        if change < config.convergence_k {
            converged = true;
            break;
        }
    }
    if !converged {
        return Err(ThlaError::NotConverged {
            iterations: config.max_iterations,
        });
    }

    let rise: Vec<f64> = temperature.iter().map(|t| t - case.ambient_c).collect();
    let total_power: f64 = power.iter().sum();
    let to_air_w: Vec<f64> = (0..n).map(|i| rise[i] * to_air[i]).collect();
    let total_to_air: f64 = to_air_w.iter().sum();
    if !total_to_air.is_finite() || (total_to_air - total_power).abs() > 1e-6 * total_power + 1e-9 {
        return Err(extreme());
    }
    let nodes = (0..n)
        .map(|i| {
            let s = &case.sources[i];
            let own = inverse[i][i] * power[i];
            let largest = (0..n)
                .filter(|k| *k != i && power[*k] > 0.0)
                .map(|k| (k, inverse[i][k] * power[k]))
                .filter(|(_, kelvin)| *kelvin > 0.0)
                .max_by(|a, b| a.1.total_cmp(&b.1).then_with(|| b.0.cmp(&a.0)));
            NodeResult {
                id: s.id.clone(),
                power_w: power[i],
                temperature_c: temperature[i],
                rise_k: rise[i],
                own_rise_k: own,
                from_others_k: (rise[i] - own).max(0.0),
                largest_other: largest.map(|(k, _)| case.sources[k].id.clone()),
                largest_other_k: largest.map_or(0.0, |(_, kelvin)| kelvin),
                to_air_w: to_air_w[i],
                max_c: s.max_c,
                over_limit: s.max_c.is_some_and(|limit| temperature[i] > limit),
            }
        })
        .collect();
    let couplings = paths
        .iter()
        .zip(&case.couplings)
        .map(|(&(i, j, r), c)| CouplingResult {
            between: c.between.clone(),
            k_per_w: r,
            heat_w: (temperature[i] - temperature[j]) / r,
        })
        .collect();
    materials.sort();
    materials.dedup();
    Ok(BoardReport {
        kind: "estimate",
        ambient_c: case.ambient_c,
        nodes,
        couplings,
        total_power_w: total_power,
        total_to_air_w: total_to_air,
        unverified,
        materials,
        uncertainty_percent: config.uncertainty_percent,
    })
}

#[cfg(test)]
mod element_limit_tests {
    use super::*;

    #[test]
    fn the_limit_of_elements_counts_the_ones_inside_the_paths() {
        let path = HeatPath {
            element: Some(Element::Parallel {
                branches: vec![Element::Resistance { k_per_w: 1.0 }; 20],
            }),
            laminate: None,
            data_source: String::new(),
            verified: false,
        };
        let case = BoardCase {
            ambient_c: 25.0,
            sources: vec![Source {
                id: "U1".into(),
                power_w: Some(0.1),
                trace: None,
                to_air: Some(path),
                max_c: None,
                data_source: String::new(),
                verified: false,
            }],
            couplings: Vec::new(),
        };
        let small = Config {
            max_elements: 10,
            ..Config::default()
        };
        assert!(matches!(
            solve(&case, &small),
            Err(ThlaError::TooLarge { .. })
        ));
        assert!(solve(&case, &Config::default()).is_ok());
    }
}
