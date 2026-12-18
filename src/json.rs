//! Minimal JSON field extraction (no external crates).
use crate::nucleo::Input;

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' { end = j + c.len_utf8(); } else { break; }
    }
    rest[..end].parse().ok()
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_bool(obj: &str, key: &str) -> Option<bool> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    if rest.starts_with("true") { Some(true) }
    else if rest.starts_with("false") { Some(false) } else { None }
}

pub fn parse_input(s: &str) -> Input {
    let d = Input::default();
    Input {
        people: field_num(s, "people").unwrap_or(d.people),
        ski_days: field_num(s, "ski_days").unwrap_or(d.ski_days),
        transfer_km: field_num(s, "transfer_km").unwrap_or(d.transfer_km),
        mode: field_str(s, "mode").unwrap_or(d.mode),
        pass_per_day: field_num(s, "pass_per_day").unwrap_or(d.pass_per_day),
        gear_per_day: field_num(s, "gear_per_day").unwrap_or(d.gear_per_day),
        own_gear: field_bool(s, "own_gear").unwrap_or(d.own_gear),
        arrival_hour: field_num(s, "arrival_hour").unwrap_or(d.arrival_hour),
    }
}
