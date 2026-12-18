use ara1827::grafico::grafico_svg;
use ara1827::json::parse_input;
use ara1827::nucleo::{demo_input, pass_discount, plan};
use ara1827::web::{pagina_html, I18N_JSON, PORT};

#[test]
fn demo_totals() {
    let p = plan(&demo_input());
    assert_eq!(p.transfer, 61.20);
    assert_eq!(p.pass, 446.40);
    assert_eq!(p.gear, 201.60);
    assert_eq!(p.total, 709.20);
    assert_eq!(p.per_person_day, 88.65);
    assert_eq!(p.ski_hours, 28.0);
    assert_eq!(p.verdict, "good_value");
}

#[test]
fn discounts_and_modes() {
    assert_eq!(pass_discount(2.0), 0.0);
    assert_eq!(pass_discount(3.0), 0.10);
    assert_eq!(pass_discount(6.0), 0.18);
    let mut input = demo_input();
    input.mode = "taxi".into();
    input.people = 5.0;
    assert_eq!(plan(&input).transfer, 476.0); // 85km * 1.40 * 2 vehicles * 2 ways
    input.own_gear = true;
    let p = plan(&input);
    assert_eq!(p.gear, 0.0);
    assert_eq!(p.gear_kg, 14.0);
}

#[test]
fn warnings_fire() {
    let input = parse_input(r#"{"people":2,"ski_days":2,"transfer_km":210,"mode":"train","own_gear":true,"arrival_hour":17}"#);
    let p = plan(&input);
    for w in ["late_arrival", "long_transfer", "almost_discount", "own_gear_train"] {
        assert!(p.warnings.iter().any(|x| x == w), "missing {}", w);
    }
    assert_eq!(p.ski_hours, 7.0);
}

#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("709") || grafico_svg().contains("446.40"));
}

#[test]
fn trilingual_page_and_readmes() {
    assert_eq!(PORT, 18270);
    let page = pagina_html();
    for marker in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "localStorage", "gondola"] {
        assert!(page.contains(marker), "page missing {}", marker);
    }
    // every i18n key appears once per language (en/pt/es parity)
    for key in ["demo", "details", "error", "f_arrival_hour", "f_gear_per_day", "f_mode", "f_own_gear", "f_pass_per_day", "f_people", "f_ski_days", "f_transfer_km", "hero_hint", "loading", "local", "o_mode_shuttle", "o_mode_taxi", "o_mode_train", "r_gear", "r_pass", "r_transfer", "results", "run", "s_gear_kg", "s_pass_discount_pct", "s_per_person", "s_per_person_day", "s_ski_hours", "s_total", "subtitle", "title", "v_fair", "v_good_value", "v_pricey", "verdict", "w_almost_discount", "w_late_arrival", "w_long_transfer", "w_own_gear_train", "warnings"] {
        let pat = format!("\"{}\":", key);
        assert_eq!(I18N_JSON.matches(&pat).count(), 3, "key {} parity", key);
    }
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{}/{}", root, f)).unwrap();
        assert!(text.contains("README.pt-BR.md") && text.contains("README.es.md"), "{} links", f);
    }
}
