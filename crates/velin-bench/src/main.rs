//! Entwicklungsbenchmarks für Vélin-Grundlagen.
//!
//! Diese Binärdatei ist ein bewusst kleines Werkzeug für Etappe 1. Sie misst
//! die rationale Arithmetik und die kanonische P03-Ereignisiteration. Die
//! verbindlichen P03-Abnahmemessungen des Produkts folgen erst mit Satz- und
//! Wiedergabeimplementierung und werden nicht durch diese Mikroläufe ersetzt.

#![forbid(unsafe_code)]

use std::hint::black_box;
use std::time::{Duration, Instant};

use velin_testkit::P03Profile;
use velin_time::Rational64;

fn main() {
    println!("benchmark\titerations\toperations_per_iteration\telapsed_ms\tns_per_operation");

    let left = Rational64::new(1, 3).expect("1/3 ist ein gültiger Bruch");
    let right = Rational64::new(2, 5).expect("2/5 ist ein gültiger Bruch");
    measure("velin-time/rational-checked-add", 2_000_000, 1, |_| {
        let _ = black_box(black_box(left).checked_add(black_box(right)));
    });

    for profile in P03Profile::ALL {
        let iterations = match profile {
            P03Profile::S => 200,
            P03Profile::M => 20,
            P03Profile::L => 2,
        };
        measure(
            &format!("velin-testkit/iterate-p03-{}", profile.label()),
            iterations,
            profile.note_event_count(),
            |_| {
                let mut count = 0_u64;
                profile.for_each_note_event(|event| {
                    count += event.ordinal & 1;
                });
                black_box(count);
            },
        );
    }
}

fn measure(
    name: &str,
    iterations: u64,
    operations_per_iteration: u64,
    mut operation: impl FnMut(u64),
) {
    for warmup in 0..2 {
        operation(warmup);
    }

    let started = Instant::now();
    for iteration in 0..iterations {
        operation(iteration);
    }
    let elapsed = started.elapsed();

    let operations = iterations * operations_per_iteration;
    let nanoseconds = elapsed
        .as_nanos()
        .checked_div(u128::from(operations))
        .unwrap_or(0);
    println!(
        "{name}\t{iterations}\t{operations_per_iteration}\t{}\t{nanoseconds}",
        format_duration(elapsed)
    );
}

fn format_duration(duration: Duration) -> String {
    format!("{:.3}", duration.as_secs_f64() * 1_000.0)
}
