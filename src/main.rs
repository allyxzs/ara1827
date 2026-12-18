use std::process::exit;
use ara1827::grafico::grafico_svg;
use ara1827::json::parse_input;
use ara1827::nucleo::{demo_text, plan, plan_json};
use ara1827::web::serve;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("demo") => println!("{}", demo_text()),
        Some("--version") | Some("version") => println!("ara1827 1.0.0"),
        Some("grafico") => {
            let svg = grafico_svg();
            match args.get(1) {
                Some(path) => std::fs::write(path, svg).expect("write grafico"),
                None => print!("{}", svg),
            }
        }
        Some("plan") => {
            let path = args.get(1).unwrap_or_else(|| { eprintln!("usage: ara1827 plan <file.json>"); exit(2) });
            let text = std::fs::read_to_string(path).expect("read input file");
            println!("{}", plan_json(&plan(&parse_input(&text))));
        }
        Some("serve") => serve().expect("serve"),
        _ => {
            eprintln!("usage: ara1827 demo | plan <file.json> | grafico [path] | serve | --version");
            exit(2);
        }
    }
}
