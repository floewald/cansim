//! Public virtual door fixture. Its counter and key have measurement-local test semantics.
use cansim_core::{CanFrame, CanFrameForm};
use hmac::{Hmac, Mac};
use sha2::Sha256;

const COMMAND_ID: u16 = 0x301;
// The key is deliberately public so any client can reproduce the demo offline.
const TEST_KEY: &[u8] = b"Cansim public virtual lock example v1";
const DOMAIN: &[u8] = b"Cansim/virtual-lock/v1\0";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VirtualLockVerdict {
    Accepted,
    InvalidFormat,
    InvalidTag,
    RepeatedCounter,
    StaleCounter,
}

impl VirtualLockVerdict {
    pub(crate) fn accepted(self) -> bool {
        self == Self::Accepted
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Accepted => "accepted",
            Self::InvalidFormat => "invalid_format",
            Self::InvalidTag => "invalid_tag",
            Self::RepeatedCounter => "repeated_counter",
            Self::StaleCounter => "stale_counter",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct VirtualLockReceiver {
    locked: bool,
    // A counter is consumed only after authenticating and admitting the command.
    accepted: Option<(u16, u64)>,
}

pub(crate) struct VirtualLockDecision {
    pub(crate) verdict: VirtualLockVerdict,
    pub(crate) locked: bool,
    pub(crate) last_accepted_sequence: Option<u64>,
}

impl VirtualLockReceiver {
    pub(crate) fn inspect(&mut self, frame: &CanFrame, sequence: u64) -> VirtualLockDecision {
        let verdict = self.verify(frame, sequence);
        VirtualLockDecision {
            verdict,
            locked: self.locked,
            last_accepted_sequence: self.accepted.map(|(_, raw_sequence)| raw_sequence),
        }
    }

    fn verify(&mut self, frame: &CanFrame, sequence: u64) -> VirtualLockVerdict {
        use VirtualLockVerdict::*;
        let Some(bytes) = frame.payload() else {
            return InvalidFormat;
        };
        if frame.identifier().is_extended()
            || frame.identifier().raw() != u32::from(COMMAND_ID)
            || frame.form() != CanFrameForm::ClassicData
            || bytes.len() != 8
            || bytes[0] > 1
        {
            return InvalidFormat;
        }
        let counter = u16::from_be_bytes([bytes[1], bytes[2]]);
        if counter == 0 {
            return InvalidFormat;
        }
        let mut mac =
            Hmac::<Sha256>::new_from_slice(TEST_KEY).expect("HMAC accepts any key length");
        mac.update(DOMAIN);
        mac.update(&COMMAND_ID.to_be_bytes());
        mac.update(&bytes[..3]);
        if mac.verify_truncated_left(&bytes[3..]).is_err() {
            return InvalidTag;
        }
        if let Some((previous, _)) = self.accepted {
            if counter == previous {
                return RepeatedCounter;
            }
            if counter < previous {
                return StaleCounter;
            }
        }
        self.accepted = Some((counter, sequence));
        self.locked = bytes[0] == 1;
        Accepted
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cansim_core::{CanFrame, CanIdentifier};

    fn request(data: &[u8]) -> CanFrame {
        CanFrame::classic_data(CanIdentifier::standard(0x301).unwrap(), data).unwrap()
    }

    // Independent Python stdlib HMAC vectors. Keep them literal to detect
    // disagreement over the key, counter byte order, tag length or CAN identity.
    const LOCK: [u8; 8] = [1, 0, 1, 255, 224, 188, 146, 61];
    const UNLOCK: [u8; 8] = [0, 0, 2, 217, 16, 138, 35, 88];

    #[test]
    fn replay_refers_to_the_original_observation_and_never_changes_state() {
        let mut rx = VirtualLockReceiver::default();
        let first = rx.inspect(&request(&LOCK), 3);
        assert_eq!(first.verdict.as_str(), "accepted");
        assert!(first.locked);
        let replay = rx.inspect(&request(&LOCK), 11);
        assert_eq!(replay.verdict.as_str(), "repeated_counter");
        assert!(replay.locked);
        assert_eq!(replay.last_accepted_sequence, Some(3));

        assert!(!rx.inspect(&request(&UNLOCK), 15).locked);
        let older = rx.inspect(&request(&LOCK), 19);
        assert_eq!(older.verdict.as_str(), "stale_counter");
        assert!(!older.locked);
        assert_eq!(older.last_accepted_sequence, Some(15));
    }

    #[test]
    fn altered_frame_and_bad_layout_leave_freshness_and_state_untouched() {
        let mut rx = VirtualLockReceiver::default();
        let mut tampered = LOCK;
        tampered[0] = 0;
        let bad = rx.inspect(&request(&tampered), 3);
        assert_eq!(bad.verdict.as_str(), "invalid_tag");
        assert_eq!(bad.last_accepted_sequence, None);
        assert!(!bad.locked);
        assert_eq!(
            rx.inspect(&request(&LOCK[..7]), 7).verdict.as_str(),
            "invalid_format"
        );
        assert!(rx.inspect(&request(&LOCK), 11).verdict.accepted());
        tampered[1] = 255;
        assert_eq!(
            rx.inspect(&request(&tampered), 15).verdict.as_str(),
            "invalid_tag"
        );
        assert!(rx.inspect(&request(&UNLOCK), 19).verdict.accepted());
    }
}
