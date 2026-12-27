//! Stops a value that was just written on behalf of the other pilot from being sent back.

use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use yourcontrols_types::VarReaderTypes;

const ECHO_WINDOW: Duration = Duration::from_secs(1);

#[derive(Default)]
pub struct EchoFilter {
    // Time of the last remote write, and the value if the variable is true or false
    written: HashMap<String, (Instant, Option<bool>)>,
}

fn as_bool(value: &VarReaderTypes) -> Option<bool> {
    match value {
        VarReaderTypes::Bool(x) => Some(*x),
        _ => None,
    }
}

impl EchoFilter {
    pub fn record(&mut self, name: &str, value: &VarReaderTypes) {
        let entry = (Instant::now(), as_bool(value));

        match self.written.get_mut(name) {
            Some(existing) => *existing = entry,
            None => {
                self.written.insert(name.to_string(), entry);
            }
        }
    }

    /// Whether a change seen in the local simulator is only the result of a remote write.
    ///
    /// Numbers can pass through other values on the way to the one written, so every change
    /// within the window is treated as an echo. True and false have nothing in between, so the
    /// opposite of what was written is a local input.
    pub fn is_echo(&self, name: &str, value: &VarReaderTypes) -> bool {
        match self.written.get(name) {
            Some((time, written)) if time.elapsed() < ECHO_WINDOW => {
                match (written, as_bool(value)) {
                    (Some(written), Some(seen)) => *written == seen,
                    _ => true,
                }
            }
            _ => false,
        }
    }

    pub fn clear(&mut self) {
        self.written.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ON: VarReaderTypes = VarReaderTypes::Bool(true);
    const OFF: VarReaderTypes = VarReaderTypes::Bool(false);

    #[test]
    fn the_written_value_is_not_sent_back() {
        let mut filter = EchoFilter::default();
        assert!(!filter.is_echo("A", &ON));

        filter.record("A", &ON);
        assert!(filter.is_echo("A", &ON));
        assert!(!filter.is_echo("B", &ON));
    }

    #[test]
    fn a_pilot_flipping_a_switch_back_is_sent() {
        let mut filter = EchoFilter::default();
        filter.record("A", &ON);
        assert!(!filter.is_echo("A", &OFF));
    }

    #[test]
    fn intermediate_numbers_stay_suppressed() {
        let mut filter = EchoFilter::default();
        filter.record("A", &VarReaderTypes::F64(5.0));
        assert!(filter.is_echo("A", &VarReaderTypes::F64(3.0)));

        filter.clear();
        assert!(!filter.is_echo("A", &VarReaderTypes::F64(3.0)));
    }
}
