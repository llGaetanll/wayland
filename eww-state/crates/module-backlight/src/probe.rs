//! Reading the backlight level out of brightnessctl.

use crate::event::EventBacklight;

const SYSFS: &str = "/sys/class/backlight";

pub fn sample() -> Option<EventBacklight> {
    // Checked first, and brightnessctl held to the backlight class: without a
    // backlight it can pick another device, such as a keyboard LED, and the
    // bar would show that LED's level as the screen's.
    if !has_backlight() {
        return Some(EventBacklight::Missing);
    }
    let out = exec::out("brightnessctl", &["--class=backlight", "-m"])?;
    Some(EventBacklight::Observed {
        percent: parse(&out)?,
    })
}

fn has_backlight() -> bool {
    std::fs::read_dir(SYSFS)
        .map(|mut entries| entries.next().is_some())
        .unwrap_or(false)
}

/// `brightnessctl -m` prints `device,class,current,percent,max`.
fn parse(out: &str) -> Option<u8> {
    let line = out.lines().next()?;
    let pct = line.split(',').nth(3)?.trim_end_matches('%');
    pct.parse::<u8>().ok()
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn brightness_percent() {
        assert_eq!(parse("amdgpu_bl1,backlight,133,52%,255"), Some(52));
        assert_eq!(parse(""), None);
    }
}
