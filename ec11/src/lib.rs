use anyhow::Result;
use std::{
    fmt::Display,
    time::{Duration, Instant},
};
/// [5,16] is trigger 5 is spinner
/// [6] is used to check
pub const REGISTED_LINES: [u8; 3] = [5, 16, 6];
use gpiod::{Chip, EdgeDetect, Input, Lines, Options};
pub struct EventHandle {
    pub chip: Chip,
    /// Used to read event
    /// Like button or spin
    pub input0: Lines<Input>,
    /// Used to check the signal
    pub input1: Lines<Input>,
}
impl Display for EventHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.chip)
    }
}
impl EventHandle {
    pub fn default() -> Result<Self> {
        let chip = Chip::new("gpiochip0")?;
        let input0 = chip.request_lines(
            // the former is spin latter is button
            Options::input([5, 16])
                .edge(EdgeDetect::Rising)
                .consumer("buttontrigger"),
        )?;
        let input1 = chip.request_lines(Options::input([6]).consumer("check"))?;
        Ok(Self {
            chip,
            input0,
            input1,
        })
    }
    /// while using this function, we should've get the original checking singal already
    /// true represents signal is right
    pub fn check_signal(&self, timeout: Duration, signal: bool) -> Result<bool> {
        let now = Instant::now();
        let mut last_signal = signal;
        while now.elapsed() < timeout {
            if let Some(val) = self.input1.get_values([Some(false)])?[0] {
                // signal isn't keep the same
                if last_signal != val {
                    return Ok(false);
                }
                last_signal = val;
            }
        }
        Ok(true)
    }
}
