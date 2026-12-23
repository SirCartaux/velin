use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use velin_testkit::{FixtureError, P03Profile, generate_fixture, write_summary};

const USAGE: &str = "\
velin-fixturegen — reproduzierbare P03-Testdaten erzeugen

AUFRUF:
    velin-fixturegen [OPTIONEN]

OPTIONEN:
    --out <DIR>        Zielordner (Standard: fixtures/generated)
    --profile <WERT>   s, m, l oder all (Standard: all)
    --summary <DATEI>  Zusätzliche TSV-Zusammenfassung schreiben
    --version          Version ausgeben
    -h, --help         Diese Hilfe ausgeben

Die Ausgabe ist deterministisch und enthält keine Zeitstempel.
Etappe 1 erzeugt Testkit-Fixtures, noch keine nativen .velin-Dateien.
";

#[derive(Debug)]
enum CliError {
    Usage(String),
    Fixture(FixtureError),
}

impl From<FixtureError> for CliError {
    fn from(error: FixtureError) -> Self {
        Self::Fixture(error)
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(CliError::Usage(message)) => {
            eprintln!("velin-fixturegen: {message}");
            eprintln!("Nutze --help für die Syntax.");
            ExitCode::from(2)
        }
        Err(CliError::Fixture(error)) => {
            eprintln!("velin-fixturegen: {error}");
            ExitCode::from(1)
        }
    }
}

fn run() -> Result<(), CliError> {
    let mut output = PathBuf::from("fixtures/generated");
    let mut profiles = P03Profile::ALL.to_vec();
    let mut summary = None;

    let mut arguments = env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                return Ok(());
            }
            "--version" => {
                println!("velin-fixturegen {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--out" => {
                output = PathBuf::from(next_value(&mut arguments, "--out")?);
            }
            "--profile" => {
                profiles = parse_profiles(&next_value(&mut arguments, "--profile")?)?;
            }
            "--summary" => {
                summary = Some(PathBuf::from(next_value(&mut arguments, "--summary")?));
            }
            other => {
                return Err(CliError::Usage(format!("unbekanntes Argument '{other}'")));
            }
        }
    }

    let mut generated = Vec::with_capacity(profiles.len());
    for profile in profiles {
        generated.push(generate_fixture(profile, &output)?);
    }

    if let Some(summary_path) = summary {
        write_summary(&generated, &summary_path)?;
    }

    for fixture in &generated {
        let profile = fixture.profile();
        println!(
            "{} staves={} measures={} part_views={} note_events={} hairpins={} slurs={} rehearsal_marks={} events_sha256={} manifest_sha256={}",
            profile.label(),
            profile.spec().staff_count,
            profile.spec().measure_count,
            profile.spec().part_view_count,
            profile.note_event_count(),
            profile.hairpin_count(),
            profile.slur_count(),
            profile.rehearsal_mark_count(),
            fixture.events_sha256(),
            fixture.manifest_sha256(),
        );
    }

    Ok(())
}

fn next_value(
    arguments: &mut impl Iterator<Item = String>,
    option: &str,
) -> Result<String, CliError> {
    arguments
        .next()
        .ok_or_else(|| CliError::Usage(format!("{option} benötigt einen Wert")))
}

fn parse_profiles(value: &str) -> Result<Vec<P03Profile>, CliError> {
    match value.to_ascii_lowercase().as_str() {
        "s" => Ok(vec![P03Profile::S]),
        "m" => Ok(vec![P03Profile::M]),
        "l" => Ok(vec![P03Profile::L]),
        "all" => Ok(P03Profile::ALL.to_vec()),
        other => Err(CliError::Usage(format!(
            "ungültiges Profil '{other}'; erlaubt sind s, m, l und all"
        ))),
    }
}
