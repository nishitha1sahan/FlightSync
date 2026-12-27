//! Session rules shared by the self-hosted server and the cloud server.

pub const MAX_NAME_LENGTH: usize = 64;

/// Whether a name sent by a joining client may be used.
pub fn is_valid_name(name: &str) -> bool {
    !name.trim().is_empty() && name.chars().count() <= MAX_NAME_LENGTH
}

/// A participant asking for a change of flight control ownership.
#[derive(Debug, Clone, Copy)]
pub struct ControlRequest<'a> {
    /// Name of the participant, taken from the connection and never from the message.
    pub sender: &'a str,
    /// The session host may move control between any participants.
    pub sender_is_host: bool,
    pub sender_is_observer: bool,
    /// Current owner.
    pub holder: &'a str,
    /// Requested new owner.
    pub target: &'a str,
    pub target_is_participant: bool,
}

impl ControlRequest<'_> {
    /// The holder may hand control to anyone, and anyone who is not an observer may take it.
    pub fn is_allowed(&self) -> bool {
        self.target_is_participant
            && (self.sender_is_host
                || (!self.sender_is_observer
                    && (self.sender == self.holder || self.target == self.sender)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request<'a>(sender: &'a str, holder: &'a str, target: &'a str) -> ControlRequest<'a> {
        ControlRequest {
            sender,
            sender_is_host: false,
            sender_is_observer: false,
            holder,
            target,
            target_is_participant: true,
        }
    }

    #[test]
    fn holder_can_give_and_others_can_take() {
        assert!(request("a", "a", "b").is_allowed());
        assert!(request("b", "a", "b").is_allowed());
    }

    #[test]
    fn a_third_party_cannot_move_control() {
        assert!(!request("c", "a", "b").is_allowed());
    }

    #[test]
    fn observers_and_unknown_targets_are_refused() {
        let mut observer = request("b", "a", "b");
        observer.sender_is_observer = true;
        assert!(!observer.is_allowed());

        let mut unknown = request("a", "a", "nobody");
        unknown.target_is_participant = false;
        assert!(!unknown.is_allowed());
    }

    #[test]
    fn names_are_bounded() {
        assert!(is_valid_name("Pilot"));
        assert!(!is_valid_name("  "));
        assert!(!is_valid_name(&"x".repeat(MAX_NAME_LENGTH + 1)));
    }
}
