use cansim_core::{AdapterId, CanFrame, CanFrameForm, CanIdentifier};
use cansim_motor_target_v1::{MotorCommandFrameDisposition, decode_motor_command};
use cansim_physical::{
    BenchGrant, BenchGrantId, BenchGrantScope, BenchLease, BenchLeaseAdmission, BenchLeaseError,
    BenchLeaseInvalidation, BenchRateLimit, CanFrameRule, GatewayBootId, PhysicalChannelId,
    PhysicalConfigEpoch, PhysicalTimeUs, PhysicalTxRequest,
};

const ADAPTER: AdapterId = AdapterId::new(1);
const CHANNEL: PhysicalChannelId = PhysicalChannelId::new(0);
const BOOT: GatewayBootId = GatewayBootId::new(9);
const CONFIG: PhysicalConfigEpoch = PhysicalConfigEpoch::new(3);
const GRANT_A: BenchGrantId = BenchGrantId::from_bytes([0xa1; 16]);
const GRANT_B: BenchGrantId = BenchGrantId::from_bytes([0xb2; 16]);

#[test]
fn matching_grant_admits_only_the_declared_target_command_identity() {
    let mut lease = lease(GRANT_A, 1_000, BenchRateLimit::new(2, 100).unwrap());
    let admitted_request = request(GRANT_A, command_frame());

    assert_eq!(
        lease.admit(PhysicalTimeUs::new(10), admitted_request),
        Ok(BenchLeaseAdmission::Accepted)
    );

    let wrong_length = CanFrame::classic_data(command_id(), &[0, 0]).unwrap();
    assert_eq!(
        lease.admit(PhysicalTimeUs::new(11), request(GRANT_A, wrong_length)),
        Err(BenchLeaseError::FrameNotPermitted {
            actual_form: CanFrameForm::ClassicData,
            actual_identifier: command_id(),
            actual_payload_length: 2,
        })
    );

    let malformed_target = CanFrame::classic_data(command_id(), &[0xe9, 0x03, 0x01]).unwrap();
    assert_eq!(
        lease.admit(PhysicalTimeUs::new(12), request(GRANT_A, malformed_target)),
        Err(BenchLeaseError::FrameNotPermitted {
            actual_form: CanFrameForm::ClassicData,
            actual_identifier: command_id(),
            actual_payload_length: 3,
        })
    );
    assert_eq!(
        lease.admit(PhysicalTimeUs::new(13), request(GRANT_A, command_frame())),
        Ok(BenchLeaseAdmission::Accepted),
        "a rejected semantic payload must not consume rate capacity"
    );
}

#[test]
fn expiry_and_explicit_disarm_close_the_lease_without_admission() {
    let mut lease = lease(GRANT_A, 100, BenchRateLimit::new(1, 100).unwrap());
    assert_eq!(
        lease.admit(PhysicalTimeUs::new(100), request(GRANT_A, command_frame())),
        Err(BenchLeaseError::Expired)
    );

    lease.invalidate(BenchLeaseInvalidation::ExplicitDisarm);
    assert_eq!(
        lease.admit(PhysicalTimeUs::new(101), request(GRANT_A, command_frame())),
        Err(BenchLeaseError::Inactive {
            reason: BenchLeaseInvalidation::ExplicitDisarm,
        })
    );
}

#[test]
fn stale_grant_or_boot_cannot_be_reused_after_rearm_or_reboot() {
    let mut lease = lease(GRANT_B, 1_000, BenchRateLimit::new(1, 100).unwrap());
    assert_eq!(
        lease.admit(PhysicalTimeUs::new(1), request(GRANT_A, command_frame())),
        Err(BenchLeaseError::GrantMismatch)
    );

    let rebooted = PhysicalTxRequest::new(
        GRANT_B,
        scope(GatewayBootId::new(10), CONFIG),
        command_frame(),
    );
    assert_eq!(
        lease.admit(PhysicalTimeUs::new(2), rebooted),
        Err(BenchLeaseError::BootMismatch)
    );
}

#[test]
fn configuration_channel_and_time_are_part_of_admission_not_display_metadata() {
    let mut lease = lease(GRANT_A, 1_000, BenchRateLimit::new(1, 100).unwrap());
    let wrong_config = PhysicalTxRequest::new(
        GRANT_A,
        scope(BOOT, PhysicalConfigEpoch::new(4)),
        command_frame(),
    );
    assert_eq!(
        lease.admit(PhysicalTimeUs::new(10), wrong_config),
        Err(BenchLeaseError::ConfigurationMismatch)
    );
    assert_eq!(
        lease.admit(PhysicalTimeUs::new(10), request(GRANT_A, command_frame())),
        Ok(BenchLeaseAdmission::Accepted)
    );
    assert_eq!(
        lease.admit(PhysicalTimeUs::new(9), request(GRANT_A, command_frame())),
        Err(BenchLeaseError::NonMonotonicTime)
    );
}

#[test]
fn rate_limit_rejects_without_consuming_future_capacity() {
    let mut lease = lease(GRANT_A, 1_000, BenchRateLimit::new(1, 100).unwrap());
    assert_eq!(
        lease.admit(PhysicalTimeUs::new(10), request(GRANT_A, command_frame())),
        Ok(BenchLeaseAdmission::Accepted)
    );
    assert_eq!(
        lease.admit(PhysicalTimeUs::new(11), request(GRANT_A, command_frame())),
        Err(BenchLeaseError::RateLimited)
    );
    assert_eq!(
        lease.admit(PhysicalTimeUs::new(110), request(GRANT_A, command_frame())),
        Ok(BenchLeaseAdmission::Accepted)
    );
}

fn lease(grant_id: BenchGrantId, expires_at_us: u64, rate_limit: BenchRateLimit) -> BenchLease {
    BenchLease::new(BenchGrant::new(
        grant_id,
        scope(BOOT, CONFIG),
        PhysicalTimeUs::new(expires_at_us),
        CanFrameRule::classic_data(command_id(), 3, valid_motor_target_command_payload),
        rate_limit,
    ))
}

fn request(grant_id: BenchGrantId, frame: CanFrame) -> PhysicalTxRequest {
    PhysicalTxRequest::new(grant_id, scope(BOOT, CONFIG), frame)
}

fn scope(boot: GatewayBootId, configuration: PhysicalConfigEpoch) -> BenchGrantScope {
    BenchGrantScope::new(ADAPTER, CHANNEL, boot, configuration)
}

fn command_id() -> CanIdentifier {
    CanIdentifier::standard(0x100).unwrap()
}

fn command_frame() -> CanFrame {
    CanFrame::classic_data(command_id(), &[0xd5, 0x02, 0x01]).unwrap()
}

fn valid_motor_target_command_payload(payload: &[u8]) -> bool {
    let frame = CanFrame::classic_data(command_id(), payload)
        .expect("the rule only evaluates a Classic-CAN payload of at most eight bytes");
    matches!(
        decode_motor_command(&frame),
        MotorCommandFrameDisposition::Accepted(_)
    )
}
