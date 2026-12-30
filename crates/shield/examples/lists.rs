//! Compila listas já baixadas e mede o resultado.
//! Uso: cargo run --release -p shield --example lists -- <pasta com id.txt> [url-da-página]
use std::time::Instant;

use shield::{lists::CATALOG, ResourceKind, Shield, Source};

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = args.next().expect("pasta das listas");
    let page = args.next().unwrap_or_else(|| "https://www.youtube.com/watch?v=x".into());
    let mut sources = vec![Source::builtin()];
    for l in CATALOG.iter().filter(|l| l.default_on) {
        match std::fs::read_to_string(format!("{dir}/{}.txt", l.id)) {
            Ok(text) => sources.push(Source { text, trusted: l.trusted, hosts: l.hosts }),
            Err(e) => eprintln!("{}: {e}", l.id),
        }
    }
    let all: String = sources.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join("\n");
    println!("neutralizadores sem suporte: {:?}", Shield::missing_scriptlets(&all));
    let t = Instant::now();
    let s = Shield::from_sources(&sources);
    println!("compilar {} listas: {:?}", s.list_count(), t.elapsed());
    let bytes = s.serialize_engine();
    let t = Instant::now();
    let s = Shield::from_serialized(&bytes).expect("cache");
    println!("cache: {:.1} MB, abrir: {:?}", bytes.len() as f64 / 1e6, t.elapsed());
    let t = Instant::now();
    let p = s.page(&page, &page, false);
    println!("{page}: script {} bytes, {} seletores, {} procedurais, {:?}", p.script.len(), p.hide.len(), p.procedural.len(), t.elapsed());
    let t = Instant::now();
    for i in 0..1000 {
        s.check(&format!("https://cdn{i}.exemplo.com/static/js/app.{i}.js?v=1"), &page, ResourceKind::Script);
    }
    println!("por requisição: {:?}", t.elapsed() / 1000);
    if let Some(out) = args.next() {
        std::fs::write(out, p.script).unwrap();
    }
}
