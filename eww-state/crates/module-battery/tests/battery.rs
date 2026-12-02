//! Whether there is a battery at all, said as the conversations it can have.

use api::Module;
use api::WireVars;
use eval::eval;
use module_battery::ActionBattery;
use module_battery::ConfigBattery;
use module_battery::EventBattery;
use module_battery::Reading;
use module_battery::StateBattery;

fn battery() -> StateBattery {
    StateBattery::new(ConfigBattery::default())
}

fn var(b: &StateBattery, name: &str) -> String {
    let mut vars = WireVars::default();
    b.vars(&mut vars);
    vars.get(name).unwrap_or_default().to_string()
}

/// Before the first sample nothing is known, and an empty pill reading 0% is
/// worse than no pill: a desktop would flash one on every start.
#[test]
fn the_pill_is_hidden_until_a_sample_finds_a_pack() {
    let mut b = battery();
    assert_eq!(var(&b, "batt_present"), "false");

    eval!(&mut b,
        < EventBattery::Observed { reading: Reading::default(), history: Vec::new() },
        > ActionBattery::Render { .. },
    );
    assert_eq!(var(&b, "batt_present"), "true");
}

/// A desktop: hidden for good, and never sampled again.
#[test]
fn no_pack_hides_the_pill_and_stops_sampling() {
    let mut b = battery();
    eval!(&mut b,
        < EventBattery::Missing,
    );
    assert_eq!(var(&b, "batt_present"), "false");
    assert_eq!(b.poll_interval(), None, "nothing to poll on a desktop");

    eval!(&mut b,
        < EventBattery::Due,
        < EventBattery::MenuOpened,
    );
}
