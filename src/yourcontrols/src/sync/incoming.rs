//! Checks on data received from other participants before it reaches the simulator.

use log::warn;
use yourcontrols_types::{AllNeedSync, Event};

/// Interaction names are placed inside calculator code, as `(>name)`. Only H: events are sent
/// by the panels, and a closing parenthesis or control character would let a name run other code.
pub fn is_safe_interaction_name(name: &str) -> bool {
    name.starts_with("H:") && !name.chars().any(|x| x == ')' || x.is_control())
}

/// Removes entries that must not be applied, keeping the rest.
pub fn sanitize(data: &mut AllNeedSync) {
    data.events.retain(|event| match event {
        Event::JSEvent { name } => {
            let safe = is_safe_interaction_name(name);
            if !safe {
                warn!("[SYNC] Dropped an unsafe interaction event: {:?}", name);
            }
            safe
        }
        _ => true,
    });

    data.avars.retain(|_, x| x.get_as_f64().is_finite());
    data.lvars.retain(|_, x| x.get_as_f64().is_finite());
}

#[cfg(test)]
mod tests {
    use super::*;
    use yourcontrols_types::VarReaderTypes;

    #[test]
    fn panel_events_pass() {
        assert!(is_safe_interaction_name("H:A320_Neo_CDU_1_BTN_L1"));
        assert!(is_safe_interaction_name("H:YCBAS1000_PFD#softkey_1"));
    }

    #[test]
    fn calculator_code_is_refused() {
        assert!(!is_safe_interaction_name("H:X) 0 (>K:PARKING_BRAKES"));
        assert!(!is_safe_interaction_name("L:SOMETHING"));
        assert!(!is_safe_interaction_name("H:X\n"));
        assert!(!is_safe_interaction_name(""));
    }

    #[test]
    fn only_the_bad_entries_are_removed() {
        let mut data = AllNeedSync::new();
        data.avars.insert("GOOD".into(), VarReaderTypes::F64(1.0));
        data.avars
            .insert("BAD".into(), VarReaderTypes::F64(f64::NAN));
        data.lvars
            .insert("L:BAD".into(), VarReaderTypes::F64(f64::INFINITY));
        data.events.push(Event::JSEvent { name: "H:A".into() });
        data.events.push(Event::JSEvent { name: "x".into() });

        sanitize(&mut data);

        assert_eq!(data.avars.len(), 1);
        assert!(data.lvars.is_empty());
        assert_eq!(data.events.len(), 1);
    }
}
