//! Deterministic SVG bar chart of the demo cost breakdown.
use crate::nucleo::{demo_input, plan};

pub fn grafico_svg() -> String {
    let p = plan(&demo_input());
    let items = [("Transfer", p.transfer, "#38bdf8"), ("Lift passes", p.pass, "#e2e8f0"),
                 ("Gear rental", p.gear, "#818cf8")];
    let max = items.iter().map(|i| i.1).fold(1.0_f64, f64::max);
    let mut bars = String::new();
    for (i, (label, value, color)) in items.iter().enumerate() {
        let w = (value / max * 520.0).round();
        let y = 90 + i * 86;
        bars.push_str(&format!(
            "<text x=\"40\" y=\"{}\" fill=\"#cbd5e1\" font-size=\"19\">{}</text>\
             <rect x=\"40\" y=\"{}\" width=\"{:.0}\" height=\"34\" rx=\"9\" fill=\"{}\"/>\
             <text x=\"{:.0}\" y=\"{}\" fill=\"#eef4ff\" font-size=\"19\" font-weight=\"700\">{:.2}</text>",
            y, label, y + 10, w, color, 52.0 + w, y + 34, value));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 400\">\
         <rect width=\"760\" height=\"400\" rx=\"24\" fill=\"#0a1020\"/>\
         <text x=\"40\" y=\"52\" fill=\"#eef4ff\" font-size=\"26\" font-weight=\"800\" font-family=\"sans-serif\">ARA 1827 — demo cost breakdown</text>\
         <g font-family=\"sans-serif\">{}</g></svg>\n", bars)
}
