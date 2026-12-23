use std::fs;
use std::path::PathBuf;

use velin_testkit::{P03Profile, generate_fixture, write_summary};

#[test]
fn generated_p03_summary_matches_committed_manifest() {
    let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..");
    let committed_path = workspace_root.join("fixtures").join("P03_MANIFEST.tsv");
    let committed = fs::read_to_string(&committed_path).unwrap_or_else(|error| {
        panic!(
            "{} konnte nicht gelesen werden: {error}",
            committed_path.display()
        )
    });

    let temp_root =
        std::env::temp_dir().join(format!("velin-testkit-manifest-{}", std::process::id()));
    if temp_root.exists() {
        fs::remove_dir_all(&temp_root).expect("alten Testordner entfernen");
    }
    fs::create_dir_all(&temp_root).expect("Testordner anlegen");

    let mut generated = Vec::with_capacity(P03Profile::ALL.len());
    for profile in P03Profile::ALL {
        generated.push(generate_fixture(profile, &temp_root).expect("Fixture erzeugen"));
    }

    let summary_path = temp_root.join("P03_MANIFEST.tsv");
    write_summary(&generated, &summary_path).expect("Summary schreiben");
    let generated_summary = fs::read_to_string(&summary_path).expect("Summary lesen");

    assert_eq!(
        generated_summary, committed,
        "Die erzeugten S/M/L-Hashes weichen von fixtures/P03_MANIFEST.tsv ab. \
         Wenn die Formatänderung beabsichtigt ist, Manifest bewusst mit \
         velin-fixturegen neu erzeugen."
    );

    fs::remove_dir_all(&temp_root).expect("Testordner aufräumen");
}
