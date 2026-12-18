//! Core: ski trip transport, lift pass and gear planning (pure, testable).

#[derive(Debug, Clone)]
pub struct Input {
    pub people: f64,
    pub ski_days: f64,
    pub transfer_km: f64,
    pub mode: String,
    pub pass_per_day: f64,
    pub gear_per_day: f64,
    pub own_gear: bool,
    pub arrival_hour: f64,
}

impl Default for Input {
    fn default() -> Self {
        Input { people: 2.0, ski_days: 4.0, transfer_km: 85.0, mode: "shuttle".into(),
                pass_per_day: 62.0, gear_per_day: 28.0, own_gear: false, arrival_hour: 9.0 }
    }
}

#[derive(Debug, Clone)]
pub struct Plan {
    pub transfer: f64,
    pub pass: f64,
    pub gear: f64,
    pub total: f64,
    pub per_person: f64,
    pub per_person_day: f64,
    pub ski_hours: f64,
    pub gear_kg: f64,
    pub pass_discount_pct: f64,
    pub verdict: String,
    pub warnings: Vec<String>,
}

pub fn round2(x: f64) -> f64 { (x * 100.0).round() / 100.0 }

pub fn pass_discount(days: f64) -> f64 {
    if days >= 6.0 { 0.18 } else if days >= 3.0 { 0.10 } else { 0.0 }
}

pub fn transfer_cost(input: &Input) -> f64 {
    let km = input.transfer_km.max(0.0);
    match input.mode.as_str() {
        "train" => km * 0.12 * input.people * 2.0,
        "taxi" => km * 1.40 * (input.people / 4.0).ceil().max(1.0) * 2.0,
        _ => km * 0.18 * input.people * 2.0,
    }
}

pub fn plan(input: &Input) -> Plan {
    let people = input.people.max(1.0);
    let days = input.ski_days.max(1.0);
    let transfer = round2(transfer_cost(input));
    let disc = pass_discount(days);
    let pass = round2(input.pass_per_day * days * people * (1.0 - disc));
    let gear = if input.own_gear { 0.0 } else {
        round2(input.gear_per_day * days * people * if days >= 4.0 { 0.9 } else { 1.0 })
    };
    let total = round2(transfer + pass + gear);
    let day1_hours = if input.arrival_hour <= 10.0 { 7.0 }
        else if input.arrival_hour <= 14.0 { 3.5 } else { 0.0 };
    let ski_hours = round2(7.0 * (days - 1.0) + day1_hours);
    let per_person_day = round2(total / people / days);
    let verdict = if per_person_day < 90.0 { "good_value" }
        else if per_person_day < 130.0 { "fair" } else { "pricey" }.to_string();
    let mut warnings = Vec::new();
    if input.arrival_hour > 14.0 { warnings.push("late_arrival".into()); }
    if input.transfer_km > 150.0 { warnings.push("long_transfer".into()); }
    if days == 2.0 { warnings.push("almost_discount".into()); }
    if input.own_gear && input.mode == "train" { warnings.push("own_gear_train".into()); }
    Plan {
        transfer, pass, gear, total,
        per_person: round2(total / people),
        per_person_day, ski_hours,
        gear_kg: if input.own_gear { 14.0 } else { 3.0 },
        pass_discount_pct: disc * 100.0,
        verdict, warnings,
    }
}

pub fn demo_input() -> Input { Input::default() }

pub fn plan_json(p: &Plan) -> String {
    let warns: Vec<String> = p.warnings.iter().map(|w| format!("\"{}\"", w)).collect();
    format!(
        "{{\"stats\":{{\"total\":{:.2},\"per_person\":{:.2},\"per_person_day\":{:.2},\"ski_hours\":{:.2},\"gear_kg\":{:.2},\"pass_discount_pct\":{:.2}}},\"verdict\":\"{}\",\"warnings\":[{}],\"rows\":[[\"transfer\",{:.2}],[\"pass\",{:.2}],[\"gear\",{:.2}]]}}",
        p.total, p.per_person, p.per_person_day, p.ski_hours, p.gear_kg,
        p.pass_discount_pct, p.verdict, warns.join(","), p.transfer, p.pass, p.gear)
}

pub fn demo_text() -> String {
    let input = demo_input();
    let p = plan(&input);
    format!(
        "ARA 1827 — Ski Trip Transport Planner (demo, 2026-12-18)\n\
         2 people · 4 ski days · 85 km shuttle transfer · arrival 9h\n\
         transfer {:.2} · lift passes {:.2} · gear {:.2}\n\
         total {:.2} · per person/day {:.2} · ski hours {:.1} · pass discount {:.0}%",
        p.transfer, p.pass, p.gear, p.total, p.per_person_day, p.ski_hours, p.pass_discount_pct)
}
