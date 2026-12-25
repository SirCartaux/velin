//! Jede Aktion der Referenz hat in Vélin einen Weg oder eine Begründung.
use std::collections::HashSet;

#[test]
fn every_reference_action_has_a_way() {
    let table = include_str!("../reference.tsv").lines().skip(1);
    let rows: Vec<Vec<_>> = table.map(|l| l.split('\t').collect()).collect();
    let asked = include_str!("../../../REQUIREMENTS.tsv").lines();
    let asked = asked.filter(|l| l.starts_with("INV-ACT-"));
    let asked: Vec<_> = asked
        .map(|l| {
            let mut own = l.split('\t');
            (own.next().unwrap(), own.next().unwrap())
        })
        .collect();
    assert_eq!((rows.len(), asked.len()), (274, 274));
    // Kennungen der Befehle, die das Befehlsfeld anbietet.
    let acts = include_str!("../../../apps/velin-desktop/qml/Acts.js").lines();
    let acts = acts.filter_map(|l| l.trim().strip_prefix("[\"")?.split('"').next());
    let acts: HashSet<_> = acts.collect();
    let mut open = Vec::new();
    for (row, (id, title)) in rows.iter().zip(asked) {
        let [own, name, kind, way, note] = row[..] else {
            panic!("{row:?}")
        };
        assert_eq!((own, format!("Aktion · {name}").as_str()), (id, title));
        match kind {
            "befehl" => assert!(acts.contains(way), "{name}: {way}"),
            "taste" | "weg" => assert!(!way.is_empty(), "{name}"),
            "entfällt" => assert!(!note.is_empty(), "{name}"),
            "offen" => open.push(name),
            other => panic!("{name}: {other}"),
        }
    }
    assert_eq!(open, ["pad-note-128-TAB"]);
}
