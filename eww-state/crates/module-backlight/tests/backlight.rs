//! Whether there is a backlight at all, said as the conversations it can have.

use api::Module;
use api::WireVars;
use eval::eval;
use module_backlight::ActionBacklight;
use module_backlight::ConfigBacklight;
use module_backlight::EventBacklight;
use module_backlight::StateBacklight;

fn backlight() -> StateBacklight {
    StateBacklight::new(ConfigBacklight::default())
}

fn var(b: &StateBacklight, name: &str) -> String {
    let mut vars = WireVars::default();
    b.vars(&mut vars);
    vars.get(name).unwrap_or_default().to_string()
}

#[test]
fn the_icon_is_hidden_until_a_sample_finds_a_backlight() {
    let mut b = backlight();
    assert_eq!(var(&b, "bri_present"), "false");

    eval!(&mut b,
        < EventBacklight::Observed { percent: 40 },
    );
    assert_eq!(var(&b, "bri_present"), "true");
}

/// A desktop: hidden for good, never sampled again, and a brightness key does
/// not run brightnessctl against nothing.
#[test]
fn no_backlight_hides_the_icon_and_ignores_the_keys() {
    let mut b = backlight();
    eval!(&mut b,
        < EventBacklight::Missing,
    );
    assert_eq!(var(&b, "bri_present"), "false");
    assert_eq!(b.poll_interval(), None, "nothing to poll on a desktop");

    eval!(&mut b,
        < EventBacklight::Set { percent: 80 },
        < EventBacklight::Due,
    );
}

/// The ordinary laptop case is unchanged: a key press sets the level.
#[test]
fn a_found_backlight_still_takes_the_keys() {
    let mut b = backlight();
    eval!(&mut b,
        < EventBacklight::Observed { percent: 40 },

        < EventBacklight::Set { percent: 80 },
        > ActionBacklight::Set { percent: 80 },
    );
}
