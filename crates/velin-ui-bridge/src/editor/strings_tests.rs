//! Prüft die eigenen Streicher in ganzen Partituren.
use super::*;

fn ok(e: &mut Editor, command: Value) -> Value {
    let reply = e.request(command.to_string().as_bytes());
    assert!(reply.get("error").is_none(), "{command}: {reply}");
    reply
}
/// Spielt jede Partitur im Ordner aus `VELIN_LISTEN` in eine Rohdatei.
#[test]
fn listen() {
    let Some(folder) = std::env::var_os("VELIN_LISTEN") else {
        return;
    };
    for file in std::fs::read_dir(folder).unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_none_or(|e| e != "musicxml") {
            continue;
        }
        let mut e = Editor::new().unwrap();
        ok(&mut e, json!({"op":"recorded","on":true}));
        ok(&mut e, json!({"op":"import","path":path}));
        let begin = std::time::Instant::now();
        let seats = sounds::seats(&e.session.document().scores[0], None).len();
        let load = begin.elapsed();
        let mut player = e.player(0, 1., None, true, Guests::default()).unwrap();
        let frames = usize::try_from(player.remaining()).unwrap();
        let mut sound = vec![0.; 2 * frames];
        let begin = std::time::Instant::now();
        for part in sound.chunks_mut(1024) {
            player.render(part);
        }
        let seconds = frames as f64 / 48_000.;
        let share = begin.elapsed().as_secs_f64() / seconds;
        println!(
            "{}: {seconds:.1} s, {:.1} % Last, {seats} Streicher gelesen in {load:.0?}",
            path.display(),
            100. * share
        );
        let bytes: Vec<u8> = sound.iter().flat_map(|v| v.to_le_bytes()).collect();
        std::fs::write(path.with_extension("f32"), bytes).unwrap();
    }
}
