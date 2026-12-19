//! The Counter (`Exec_Cycle`): Increase wraps through 0 to Count minus 1,
//! Decrease wraps the other way, Count 0 counts without wrapping, and Reset
//! holds Output at 0 while it is true, on a pulse or between pulses. The
//! program is `.wsir` because the `Cycle` call form has no Decrease pin.

use wirescript_ir::EmitOptions;
use wirescript_sim::{NullWorld, Sim, SimOptions};

#[test]
fn a_counter_wraps_both_ways_counts_up_unbounded_and_holds_on_reset() {
    let text = include_str!("fixtures/cycle_counter.wsir");
    let program = wirescript_ir::wsir::parse_program(text, "cycle_counter.wsir").expect("parses");
    let mut sim = Sim::from_program(
        &program,
        &EmitOptions::default(),
        Box::new(NullWorld::default()),
        SimOptions::default(),
    )
    .expect("loads");
    sim.run_until(11).expect("runs");
    let lines: Vec<&str> = sim.chat().iter().map(|l| l.text.as_str()).collect();
    assert_eq!(
        lines,
        [
            "1 up 1 1",
            "2 up 2 2",
            "3 up 0 3",
            "4 up 1 4",
            "5 down 0 3",
            "6 down 2 2",
            // Reset is true on this pulse.
            "7 up 0 3",
            "8 up 1 4",
            "9 idle 1",
            // Reset turns true here and holds the next tick on.
            "10 idle 1",
            "11 idle 0",
            "12 idle 0",
        ]
    );
}
