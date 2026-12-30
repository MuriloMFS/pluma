//! Mede a memória de browsers pelo nome do executável.
//!
//! ```text
//! cargo run -p memory-probe --example measure -- pluma.exe msedgewebview2.exe chrome.exe msedge.exe firefox.exe
//! cargo run -p memory-probe --example measure -- 1234   # PID: processo + descendentes
//! ```

use memory_probe::{format_mib, measure_by_name, system_memory};

fn main() {
    let mut names: Vec<String> = std::env::args().skip(1).collect();
    if names.is_empty() {
        names = ["pluma.exe", "msedgewebview2.exe", "chrome.exe", "msedge.exe", "firefox.exe"]
            .map(String::from)
            .to_vec();
    }
    if let Some(sys) = system_memory() {
        println!(
            "Sistema: {} total, {} livres",
            format_mib(sys.total_bytes),
            format_mib(sys.available_bytes)
        );
    }
    println!("{:<22} {:>9} {:>16} {:>16}", "executável", "processos", "privada", "working set");
    for name in names {
        // Número = PID: mede o processo e todos os descendentes.
        let f = match name.parse::<u32>() {
            Ok(pid) => memory_probe::measure_tree(pid),
            Err(_) => measure_by_name(&name),
        };
        println!(
            "{:<22} {:>9} {:>16} {:>16}",
            name,
            f.process_count(),
            format_mib(f.private_bytes()),
            format_mib(f.working_set_bytes())
        );
    }
}
