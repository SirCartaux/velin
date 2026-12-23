//! Kommandozeilengerüst der Vélin-Anwendung.
//!
//! Etappe 1 stellt nur Versions- und Hilfsausgabe bereit. Die Produktaufträge
//! `convert`, `inspect`, `compare`, `transpose`, `parts`, `run-extension`,
//! `batch` und `diagnose` aus X03 werden erst mit der Austauschstufe
//! implementiert. Nicht unterstützte Aufrufe werden sichtbar abgelehnt.

#![forbid(unsafe_code)]

use std::process::ExitCode;

const HELP: &str = "\
velin — Arbeitstitel der Vélin-Musiknotationssoftware

AUFRUF:
    velin [OPTION]

OPTIONEN:
    -h, --help       Diese Hilfe ausgeben
    -V, --version    Version ausgeben

Etappe 1: Das Kommandozeilengerüst ist vorhanden. Die X03-Produktaufträge
folgen in einer späteren Etappe; sie werden hier nicht vorgetäuscht.
";

fn main() -> ExitCode {
    let mut arguments = std::env::args().skip(1);
    let first = arguments.next();
    if arguments.next().is_some() {
        eprintln!("velin: Zu viele Argumente.");
        eprintln!("Nutze --help für die verfügbaren Optionen.");
        return ExitCode::from(2);
    }

    match first.as_deref() {
        None => {
            eprintln!("velin: Es ist noch kein Produktauftrag implementiert.");
            eprint!("{HELP}");
            ExitCode::from(2)
        }
        Some("-h" | "--help") => {
            print!("{HELP}");
            ExitCode::SUCCESS
        }
        Some("-V" | "--version") => {
            println!("velin {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("velin: '{other}' ist in Etappe 1 nicht implementiert.");
            eprintln!("Nutze --help für die verfügbaren Optionen.");
            ExitCode::from(2)
        }
    }
}
