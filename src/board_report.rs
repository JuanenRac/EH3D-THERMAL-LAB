// =============================================================================
// EH3D-THERMAL-LAB - src/board_report.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The report of a board for a person, in Markdown and in the eight languages of the suite (English, Spanish, German, French, Italian,
//! Japanese, Chinese and Portuguese of Portugal). Names, data sources and material lines are written as they are.

use crate::board::BoardReport;
use eh3d_cli_kit::text::one_line;
use eh3d_i18n::{fill, Lang, COUNT};

/// The sentences of the report, one line of eight texts for each. The order is the one of the `T_` constants below.
pub const TABLE: [[&str; COUNT]; 29] = [
    ["Thermal estimate of the board", "Estimación térmica de la placa", "Thermische Abschätzung der Platine", "Estimation thermique de la carte", "Stima termica della scheda", "基板の熱の見積もり", "电路板热估算", "Estimativa térmica da placa"],
    ["An estimate, not compared with a solver or a measurement. It is not a safety system.", "Una estimación, sin comparar con un simulador ni con una medida. No es un sistema de seguridad.", "Eine Abschätzung, mit keinem Löser und keiner Messung verglichen. Sie ist kein Sicherheitssystem.", "Une estimation, non comparée à un solveur ni à une mesure. Ce n'est pas un système de sécurité.", "Una stima, non confrontata con un solutore né con una misura. Non è un sistema di sicurezza.", "これは見積もりであり、ソルバーや測定と比較していません。安全装置ではありません。", "这只是估算，未与求解器或测量结果对比，不是安全系统。", "Uma estimativa, sem comparação com um simulador nem com uma medição. Não é um sistema de segurança."],
    ["Air temperature: {0} °C. Uncertainty written by the settings: {1} % (a placeholder, not measured).", "Temperatura del aire: {0} °C. Incertidumbre puesta por los ajustes: {1} % (provisional, no medida).", "Lufttemperatur: {0} °C. Unsicherheit aus den Einstellungen: {1} % (Platzhalter, nicht gemessen).", "Température de l'air : {0} °C. Incertitude écrite par les réglages : {1} % (provisoire, non mesurée).", "Temperatura dell'aria: {0} °C. Incertezza indicata dalle impostazioni: {1} % (provvisoria, non misurata).", "気温: {0} °C。設定が示す不確かさ: {1} %（仮の値で、測定していません）。", "空气温度：{0} °C。设置给出的不确定度：{1} %（占位值，未经测量）。", "Temperatura do ar: {0} °C. Incerteza escrita pelas definições: {1} % (provisória, não medida)."],
    ["Nodes", "Nodos", "Knoten", "Nœuds", "Nodi", "ノード", "节点", "Nós"],
    ["Node", "Nodo", "Knoten", "Nœud", "Nodo", "ノード", "节点", "Nó"],
    ["Power W", "Potencia W", "Leistung W", "Puissance W", "Potenza W", "電力 W", "功率 W", "Potência W"],
    ["Temperature °C", "Temperatura °C", "Temperatur °C", "Température °C", "Temperatura °C", "温度 °C", "温度 °C", "Temperatura °C"],
    ["Own rise K", "Calentamiento propio K", "Eigene Erwärmung K", "Échauffement propre K", "Riscaldamento proprio K", "自己発熱による上昇 K", "自身温升 K", "Aquecimento próprio K"],
    ["From others K", "Por otros K", "Durch andere K", "Dû aux autres K", "Dagli altri K", "他からの上昇 K", "来自其他 K", "Por outros K"],
    ["Warmed most by", "Quien más lo calienta", "Am stärksten erwärmt durch", "Chauffé surtout par", "Scaldato soprattutto da", "最も加熱する相手", "主要加热来源", "Quem mais o aquece"],
    ["To air W", "Al aire W", "An die Luft W", "Vers l'air W", "Verso l'aria W", "空気へ W", "散入空气 W", "Para o ar W"],
    ["Limit °C", "Límite °C", "Grenze °C", "Limite °C", "Limite °C", "上限 °C", "上限 °C", "Limite °C"],
    ["above the limit", "por encima del límite", "über der Grenze", "au-dessus de la limite", "oltre il limite", "上限超過", "超过上限", "acima do limite"],
    ["Paths between nodes", "Caminos entre nodos", "Pfade zwischen Knoten", "Chemins entre nœuds", "Percorsi tra i nodi", "ノード間の経路", "节点间的热路径", "Caminhos entre nós"],
    ["Between", "Entre", "Zwischen", "Entre", "Tra", "区間", "两端", "Entre"],
    ["Heat W", "Calor W", "Wärme W", "Chaleur W", "Calore W", "熱流 W", "热量 W", "Calor W"],
    ["Balance of energy: {0} W generated, {1} W to the air.", "Balance de energía: {0} W generados, {1} W al aire.", "Energiebilanz: {0} W erzeugt, {1} W an die Luft.", "Bilan d'énergie : {0} W produits, {1} W vers l'air.", "Bilancio dell'energia: {0} W generati, {1} W verso l'aria.", "エネルギー収支: 発熱 {0} W、空気へ {1} W。", "能量平衡：产生 {0} W，散入空气 {1} W。", "Balanço de energia: {0} W gerados, {1} W para o ar."],
    ["Materials from the database (published values, not checked here)", "Materiales de la base de datos (valores publicados, no comprobados aquí)", "Materialien aus der Datenbank (veröffentlichte Werte, hier nicht geprüft)", "Matériaux de la base (valeurs publiées, non vérifiées ici)", "Materiali della base dati (valori pubblicati, non verificati qui)", "データベースの材料（公表値、ここでは未検証）", "数据库中的材料（公开数值，此处未核实）", "Materiais da base de dados (valores publicados, não verificados aqui)"],
    ["Data that nobody checked", "Datos que nadie ha comprobado", "Daten, die niemand geprüft hat", "Données que personne n'a vérifiées", "Dati che nessuno ha verificato", "誰も確認していないデータ", "无人核实的数据", "Dados que ninguém verificou"],
    ["{0}: {1}, source: {2}", "{0}: {1}, origen: {2}", "{0}: {1}, Quelle: {2}", "{0} : {1}, source : {2}", "{0}: {1}, fonte: {2}", "{0}: {1}、出典: {2}", "{0}：{1}，来源：{2}", "{0}: {1}, origem: {2}"],
    ["not stated", "no indicado", "nicht angegeben", "non indiquée", "non indicata", "記載なし", "未注明", "não indicada"],
    ["power", "potencia", "Leistung", "puissance", "potenza", "電力", "功率", "potência"],
    ["path to the air", "camino al aire", "Pfad zur Luft", "chemin vers l'air", "percorso verso l'aria", "空気への経路", "到空气的路径", "caminho para o ar"],
    ["path between nodes", "camino entre nodos", "Pfad zwischen Knoten", "chemin entre nœuds", "percorso tra nodi", "ノード間の経路", "节点间路径", "caminho entre nós"],
    ["What is assumed", "Lo que se supone", "Annahmen", "Hypothèses", "Ipotesi", "前提", "假设", "O que se assume"],
    ["Steady state; each node is at one temperature; heat flows only along the paths given.", "Régimen permanente; cada nodo está a una sola temperatura; el calor solo va por los caminos indicados.", "Stationärer Zustand; jeder Knoten hat eine Temperatur; Wärme fließt nur über die angegebenen Pfade.", "Régime permanent ; chaque nœud est à une seule température ; la chaleur ne suit que les chemins donnés.", "Regime stazionario; ogni nodo ha una sola temperatura; il calore segue solo i percorsi indicati.", "定常状態。各ノードの温度は一様で、熱は指定した経路だけを流れます。", "稳态；每个节点温度均匀；热量只沿给定路径流动。", "Regime permanente; cada nó está a uma só temperatura; o calor só segue os caminhos indicados."],
    ["Constant resistances and coefficients; only the resistance of copper in a trace changes with temperature.", "Resistencias y coeficientes constantes; solo la resistencia del cobre de una pista cambia con la temperatura.", "Konstante Widerstände und Koeffizienten; nur der Kupferwiderstand einer Leiterbahn ändert sich mit der Temperatur.", "Résistances et coefficients constants ; seule la résistance du cuivre d'une piste varie avec la température.", "Resistenze e coefficienti costanti; solo la resistenza del rame di una pista varia con la temperatura.", "熱抵抗と係数は一定で、配線の銅の電気抵抗だけが温度で変わります。", "热阻与系数恒定；只有走线的铜电阻随温度变化。", "Resistências e coeficientes constantes; só a resistência do cobre de uma pista muda com a temperatura."],
    ["The position of the parts, the copper planes, radiation and air flow are not modelled unless a path says so.", "La posición de las piezas, los planos de cobre, la radiación y el flujo de aire no se modelan salvo que un camino los represente.", "Lage der Bauteile, Kupferflächen, Strahlung und Luftströmung werden nur berücksichtigt, wenn ein Pfad sie darstellt.", "La position des composants, les plans de cuivre, le rayonnement et l'écoulement d'air ne sont modélisés que si un chemin les représente.", "La posizione dei componenti, i piani di rame, l'irraggiamento e il flusso d'aria non sono modellati se nessun percorso li rappresenta.", "部品の配置、銅箔プレーン、放射、気流は、経路で表さない限りモデル化しません。", "除非用路径表示，否则不建模器件位置、铜箔平面、辐射和气流。", "A posição das peças, os planos de cobre, a radiação e o fluxo de ar não são modelados salvo se um caminho os representar."],
    ["none", "ninguno", "keine", "aucune", "nessuno", "なし", "无", "nenhum"],
];

const T_TITLE: usize = 0;
const T_NOTICE: usize = 1;
const T_AIR: usize = 2;
const T_NODES: usize = 3;
const T_NODE: usize = 4;
const T_ABOVE: usize = 12;
const T_PATHS: usize = 13;
const T_BETWEEN: usize = 14;
const T_HEAT: usize = 15;
const T_BALANCE: usize = 16;
const T_MATERIALS: usize = 17;
const T_UNCHECKED: usize = 18;
const T_ENTRY: usize = 19;
const T_NOT_STATED: usize = 20;
const T_POWER: usize = 21;
const T_TO_AIR: usize = 22;
const T_COUPLING: usize = 23;
const T_ASSUMED: usize = 24;
const T_NONE: usize = 28;

/// A text of the person fit for a cell of a table: one line, with no bar that would end the cell.
fn cell(text: &str) -> String {
    one_line(text).replace('|', "/")
}

/// Two decimals; a small figure (a few milliwatts) keeps the ones it needs, so that it does not read as nothing.
fn number(value: f64) -> String {
    if value != 0.0 && value.abs() < 0.1 {
        let text = format!("{value:.6}");
        return text.trim_end_matches('0').to_string();
    }
    format!("{value:.2}")
}

/// A temperature and its limit, with more decimals when two would show them equal although one is above the other.
fn against(value: f64, limit: f64) -> (String, String) {
    let (a, b) = (number(value), number(limit));
    if a == b && value != limit {
        return (format!("{value:.4}"), format!("{limit:.4}"));
    }
    (a, b)
}

/// The report as Markdown in a language.
pub fn markdown(report: &BoardReport, lang: Lang) -> String {
    let t = |i: usize| lang.pick(&TABLE[i]);
    let mut out = format!("# {}\n\n{}\n\n", t(T_TITLE), t(T_NOTICE));
    out.push_str(&fill(
        t(T_AIR),
        &[
            &number(report.ambient_c),
            &number(report.uncertainty_percent),
        ],
    ));
    out.push_str(&format!("\n\n## {}\n\n|", t(T_NODES)));
    // the eight headers of the table are the sentences from `T_NODE` on
    for i in T_NODE..T_ABOVE {
        out.push_str(&format!(" {} |", t(i)));
    }
    out.push_str("\n|---|---|---|---|---|---|---|---|\n");
    for n in &report.nodes {
        let largest = n.largest_other.as_ref().map_or_else(
            || "-".to_string(),
            |id| format!("{} ({} K)", cell(id), number(n.largest_other_k)),
        );
        let (temperature, mut limit) = n.max_c.map_or_else(
            || (number(n.temperature_c), "-".to_string()),
            |max| against(n.temperature_c, max),
        );
        if n.over_limit {
            limit = format!("{limit} **{}**", t(T_ABOVE));
        }
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {largest} | {} | {limit} |\n",
            cell(&n.id),
            number(n.power_w),
            temperature,
            number(n.own_rise_k),
            number(n.from_others_k),
            number(n.to_air_w),
        ));
    }
    if !report.couplings.is_empty() {
        out.push_str(&format!(
            "\n## {}\n\n| {} | K/W | {} |\n|---|---|---|\n",
            t(T_PATHS),
            t(T_BETWEEN),
            t(T_HEAT)
        ));
        for c in &report.couplings {
            out.push_str(&format!(
                "| {} - {} | {} | {} |\n",
                cell(&c.between[0]),
                cell(&c.between[1]),
                number(c.k_per_w),
                number(c.heat_w)
            ));
        }
    }
    out.push('\n');
    out.push_str(&fill(
        t(T_BALANCE),
        &[
            &number(report.total_power_w),
            &number(report.total_to_air_w),
        ],
    ));
    out.push('\n');
    if !report.materials.is_empty() {
        out.push_str(&format!("\n## {}\n\n", t(T_MATERIALS)));
        for line in &report.materials {
            out.push_str(&format!("- {}\n", one_line(line)));
        }
    }
    out.push_str(&format!("\n## {}\n\n", t(T_UNCHECKED)));
    if report.unverified.is_empty() {
        out.push_str(&format!("- {}\n", t(T_NONE)));
    }
    for u in &report.unverified {
        let datum = match u.datum {
            "power" => t(T_POWER),
            "to_air" => t(T_TO_AIR),
            _ => t(T_COUPLING),
        };
        let source = if u.data_source.trim().is_empty() {
            t(T_NOT_STATED).to_string()
        } else {
            one_line(&u.data_source)
        };
        out.push_str(&format!(
            "- {}\n",
            fill(t(T_ENTRY), &[&one_line(&u.what), datum, &source])
        ));
    }
    out.push_str(&format!("\n## {}\n\n", t(T_ASSUMED)));
    for i in T_ASSUMED + 1..T_NONE {
        out.push_str(&format!("- {}\n", t(i)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_powers_and_a_temperature_just_over_its_limit_are_not_rounded_away() {
        assert_eq!(number(0.004), "0.004");
        assert_eq!(number(0.0), "0.00");
        assert_eq!(number(85.0), "85.00");
        assert_eq!(
            against(85.004, 85.0),
            ("85.0040".to_string(), "85.0000".to_string())
        );
        assert_eq!(
            against(80.0, 85.0),
            ("80.00".to_string(), "85.00".to_string())
        );
    }

    #[test]
    fn every_sentence_of_the_report_has_its_eight_texts() {
        // a few words are the same in two languages, but no sentence is listed twice
        eh3d_i18n::check_table(&TABLE).unwrap();
        assert_eq!(TABLE[T_NODE][0], "Node");
        assert_eq!(TABLE[T_ABOVE][0], "above the limit");
        assert_eq!(TABLE[T_ASSUMED][0], "What is assumed");
        assert_eq!(TABLE[T_NONE][0], "none");
    }
}
