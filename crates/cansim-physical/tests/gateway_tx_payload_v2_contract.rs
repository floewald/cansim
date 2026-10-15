//! Synthetic C→Rust grammar, not an admitted command or physical result.
use cansim_physical::GatewayRequestId;
use cansim_physical::gateway_evidence_payload_v2::{EvidenceMetadataV2, EvidencePayloadV2};
use cansim_physical::gateway_packet_v2::{
    GatewayPacketV2, GatewayPacketV2Codec, GatewayPacketV2StreamDecoder,
    GatewayPacketV2Type as Kind,
};
use cansim_physical::gateway_session_payload_v2::{
    CaptureIdentityV2, SessionPayloadV2, SessionTerminalV2,
};
use cansim_physical::gateway_tx_payload_v2::*;

fn scope() -> TxScopeV2 {
    TxScopeV2 {
        identity: CaptureIdentityV2 {
            boot: 7,
            capture_epoch: 3,
            nonce: [0x11; 16],
        },
        configuration: 11,
    }
}
fn metadata() -> EvidenceMetadataV2 {
    EvidenceMetadataV2 {
        identity: scope().identity,
        configuration: 11,
        stream_sequence: 42,
        device_time_us: 1000,
    }
}
fn old_scope() -> TxScopeV2 {
    TxScopeV2 {
        identity: CaptureIdentityV2 {
            capture_epoch: 2,
            nonce: [0x22; 16],
            ..scope().identity
        },
        ..scope()
    }
}
fn request(name: &str) -> TxRequestPayloadV2 {
    let mut scope = scope();
    let control = match name {
        "arm" | "arm_other_nonce" => {
            if name == "arm_other_nonce" {
                scope.identity.nonce = [0x22; 16];
            }
            TxControlV2::Arm
        }
        "move_min" => TxControlV2::MoveTo {
            grant_id: [0x33; 16],
            target_ticks: 0,
        },
        "move_max" => TxControlV2::MoveTo {
            grant_id: [0x33; 16],
            target_ticks: 1000,
        },
        "disarm" => TxControlV2::Disarm {
            grant_id: [0x33; 16],
        },
        _ => panic!("unknown request {name}"),
    };
    TxRequestPayloadV2 { scope, control }
}
fn result(name: &str) -> TxResultPayloadV2 {
    let mut metadata = metadata();
    let body = match name {
        "grant" => TxResultBodyV2::Grant {
            grant_id: [0x33; 16],
            expires_at_us: 2000,
        },
        "accepted" => TxResultBodyV2::Accepted { tx_id: 9 },
        "success" | "arbitration_lost" | "no_ack" | "bus_off" | "controller_error" => {
            TxResultBodyV2::Terminal {
                tx_id: 9,
                outcome: match name {
                    "success" => SessionTerminalV2::ControllerSuccess,
                    "arbitration_lost" => SessionTerminalV2::ArbitrationLost,
                    "no_ack" => SessionTerminalV2::NoAcknowledgement,
                    "bus_off" => SessionTerminalV2::BusOff,
                    _ => SessionTerminalV2::ControllerError,
                },
            }
        }
        "disarmed" => TxResultBodyV2::Disarmed {
            grant_id: [0x33; 16],
        },
        "unknown" | "max_unknown" => {
            if name == "max_unknown" {
                metadata = EvidenceMetadataV2 {
                    identity: CaptureIdentityV2 {
                        boot: 0,
                        capture_epoch: u64::MAX,
                        nonce: [255; 16],
                    },
                    configuration: u64::MAX,
                    stream_sequence: u64::MAX,
                    device_time_us: u64::MAX,
                };
            }
            TxResultBodyV2::Unknown {
                tx_id: if name == "max_unknown" { u64::MAX } else { 9 },
            }
        }
        "max_grant" => {
            metadata.device_time_us = u64::MAX - 1;
            TxResultBodyV2::Grant {
                grant_id: [255; 16],
                expires_at_us: u64::MAX,
            }
        }
        "malformed" => TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::InvalidRequest,
            request: None,
        },
        _ => {
            let reason = match name {
                "not_armed" => TxRejectionReasonV2::NotArmed,
                "grant_mismatch" => TxRejectionReasonV2::GrantMismatch,
                "expired" => TxRejectionReasonV2::Expired,
                "consumed" => TxRejectionReasonV2::AlreadyConsumed,
                "invalid_known" | "invalid_foreign" => TxRejectionReasonV2::InvalidRequest,
                "queue" => TxRejectionReasonV2::ControllerQueueUnavailable,
                "fault" => TxRejectionReasonV2::ControllerFault,
                "stale" => TxRejectionReasonV2::StaleScope,
                "fenced" => TxRejectionReasonV2::SessionFenced,
                "capacity" => TxRejectionReasonV2::Capacity,
                _ => panic!("unknown result {name}"),
            };
            TxResultBodyV2::Rejected {
                reason,
                request: Some(TxRequestContextV2 {
                    scope: if name == "stale" || name == "invalid_foreign" {
                        old_scope()
                    } else {
                        scope()
                    },
                    operation: match name {
                        "fault" => TxOperationV2::Arm,
                        "grant_mismatch" => TxOperationV2::Disarm,
                        _ => TxOperationV2::MoveTo,
                    },
                }),
            }
        }
    };
    TxResultPayloadV2 { metadata, body }
}
fn vectors() -> Vec<(String, GatewayPacketV2, Vec<u8>)> {
    let source = include_str!("../../../hil/fixtures/gateway-tx-payload-v2.hex");
    assert_eq!(
        source.lines().next(),
        Some("# cansim-gateway-tx-payload-v2")
    );
    let mut seen = std::collections::BTreeSet::new();
    let values: Vec<_> = source
        .lines()
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
        .map(|s| {
            let (name, hex) = s.split_once(' ').unwrap();
            assert!(seen.insert(name));
            assert_eq!(hex.len() % 2, 0);
            let bytes: Vec<_> = hex
                .as_bytes()
                .chunks_exact(2)
                .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
                .collect();
            (
                name.to_owned(),
                GatewayPacketV2Codec::decode_framed(&bytes).unwrap(),
                bytes,
            )
        })
        .collect();
    assert_eq!(values.len(), 28);
    values
}
fn decode_ok(packet: &GatewayPacketV2) -> bool {
    match packet.packet_type() {
        Kind::TxRequest => TxRequestPayloadV2::decode(packet).is_ok(),
        Kind::TxResult => TxResultPayloadV2::decode(packet).is_ok(),
        _ => false,
    }
}
fn changed(packet: &GatewayPacketV2, bytes: Vec<u8>) -> GatewayPacketV2 {
    let p = GatewayPacketV2::new(packet.packet_type(), packet.request_id(), bytes).unwrap();
    // Recompute CRC so grammar rejection is independent of damaged envelopes.
    GatewayPacketV2Codec::decode_framed(&GatewayPacketV2Codec::encode(&p)).unwrap()
}
#[test]
fn actual_c_vectors_preserve_scopes_requests_and_truthful_results() {
    for (name, packet, bytes) in vectors() {
        assert_eq!(packet.request_id(), GatewayRequestId::new(99));
        let reencoded = if packet.packet_type() == Kind::TxRequest {
            assert_eq!(TxRequestPayloadV2::decode(&packet).unwrap(), request(&name));
            request(&name).to_packet(packet.request_id()).unwrap()
        } else {
            assert_eq!(TxResultPayloadV2::decode(&packet).unwrap(), result(&name));
            result(&name).to_packet(packet.request_id()).unwrap()
        };
        assert_eq!(GatewayPacketV2Codec::encode(&reencoded), bytes, "{name}");
        for split in 0..=bytes.len() {
            let mut decoder = GatewayPacketV2StreamDecoder::new();
            let mut out = decoder.push(&bytes[..split]);
            out.extend(decoder.push(&bytes[split..]));
            assert_eq!(out.len(), 1);
            assert_eq!(out[0].as_ref().unwrap(), &packet);
            assert!(decode_ok(out[0].as_ref().unwrap()));
        }
    }
}
#[test]
fn truncation_padding_and_zero_correlation_refuse_without_a_typed_value() {
    for (name, packet, _) in vectors() {
        for len in 0..packet.payload().len() {
            assert!(
                !decode_ok(&changed(&packet, packet.payload()[..len].to_vec())),
                "{name}:{len}"
            );
        }
        let mut extra = packet.payload().to_vec();
        extra.push(0);
        assert!(!decode_ok(&changed(&packet, extra)));
        let zero = GatewayPacketV2::new(
            packet.packet_type(),
            GatewayRequestId::new(0),
            packet.payload().to_vec(),
        )
        .unwrap();
        assert!(!decode_ok(&zero));
    }
}
#[test]
fn invalid_fields_with_valid_crc_never_become_commands_or_results() {
    for (name, packet, _) in vectors() {
        let is_request = packet.packet_type() == Kind::TxRequest;
        let mut mutations = if is_request {
            vec![(40, 0), (40, 4)]
        } else {
            vec![(56, 1), (57, 0), (57, 7)]
        };
        match name.as_str() {
            "move_min" => mutations.extend([(57, 0xe9), (58, 3), (59, 0), (59, 2)]), // 1001 and disabled/reserved enable.
            "success" => mutations.push((66, 5)), // Unknown is not a known terminal.
            "malformed" => mutations.extend([(58, 1), (59, 2)]),
            "stale" => mutations.extend([(58, 1), (59, 0), (100, 0), (100, 4)]),
            "invalid_known" => mutations.extend([(58, 0), (58, 11), (59, 2), (100, 255)]),
            _ => {}
        }
        // A target 1001 must modify both LE bytes in one candidate.
        if name == "move_min" {
            let mut bytes = packet.payload().to_vec();
            bytes[57..59].copy_from_slice(&1001u16.to_le_bytes());
            assert!(!decode_ok(&changed(&packet, bytes)));
            mutations.retain(|(offset, _)| *offset != 57 && *offset != 58);
        }
        for (offset, byte) in mutations {
            let mut bytes = packet.payload().to_vec();
            bytes[offset] = byte;
            assert!(
                !decode_ok(&changed(&packet, bytes)),
                "{name}:{offset}={byte}"
            );
        }
        for range in [8..16, 16..32] {
            let mut bytes = packet.payload().to_vec();
            bytes[range].fill(0);
            assert!(!decode_ok(&changed(&packet, bytes)));
        }
        let zero_range = match name.as_str() {
            "move_min" | "disarm" => Some(41..57),
            "grant" | "disarmed" => Some(58..74),
            "accepted" | "success" | "unknown" => Some(58..66),
            _ => None,
        };
        if let Some(range) = zero_range {
            let mut bytes = packet.payload().to_vec();
            bytes[range].fill(0);
            assert!(
                !decode_ok(&changed(&packet, bytes)),
                "{name}:zero reference"
            );
        }
    }
}
#[test]
fn stale_request_and_current_evidence_remain_different_identities() {
    let stale = result("stale");
    let TxResultBodyV2::Rejected {
        request: Some(context),
        ..
    } = stale.body
    else {
        panic!("not rejection");
    };
    assert_eq!(stale.metadata, metadata());
    assert_eq!(context.scope, old_scope());
    assert_ne!(context.scope.identity, stale.metadata.identity);
    assert_eq!(
        stale
            .to_packet(GatewayRequestId::new(99))
            .unwrap()
            .payload()
            .len(),
        101
    );
    assert_ne!(request("arm"), request("arm_other_nonce"));
    // Old context cannot be substituted into a normal rejection to hide a fence.
    let invalid = TxResultPayloadV2 {
        body: TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::NotArmed,
            request: Some(context),
        },
        ..stale
    };
    assert!(invalid.to_packet(GatewayRequestId::new(99)).is_err());
    for changed_scope in [
        TxScopeV2 {
            configuration: 12,
            ..scope()
        },
        TxScopeV2 {
            identity: CaptureIdentityV2 {
                boot: 8,
                ..scope().identity
            },
            ..scope()
        },
        TxScopeV2 {
            identity: CaptureIdentityV2 {
                nonce: [0x22; 16],
                ..scope().identity
            },
            ..scope()
        },
    ] {
        let candidate = TxResultPayloadV2 {
            metadata: metadata(),
            body: TxResultBodyV2::Rejected {
                reason: TxRejectionReasonV2::StaleScope,
                request: Some(TxRequestContextV2 {
                    scope: changed_scope,
                    operation: TxOperationV2::Arm,
                }),
            },
        };
        assert_eq!(
            TxResultPayloadV2::decode(&candidate.to_packet(GatewayRequestId::new(99)).unwrap())
                .unwrap(),
            candidate
        );
    }
}
#[test]
fn mutable_encode_validation_never_invents_authority_or_known_completion() {
    let id = GatewayRequestId::new(99);
    let mut req = request("move_max");
    req.control = TxControlV2::MoveTo {
        grant_id: [0x33; 16],
        target_ticks: 1001,
    };
    assert!(req.to_packet(id).is_err());
    req = request("arm");
    req.scope.identity.nonce = [0; 16];
    assert!(req.to_packet(id).is_err());
    assert!(request("arm").to_packet(GatewayRequestId::new(0)).is_err());
    for expires_at_us in [0, 999, 1000] {
        let bad = TxResultPayloadV2 {
            metadata: metadata(),
            body: TxResultBodyV2::Grant {
                grant_id: [0x33; 16],
                expires_at_us,
            },
        };
        assert!(bad.to_packet(id).is_err());
    }
    for body in [
        TxResultBodyV2::Grant {
            grant_id: [0; 16],
            expires_at_us: 2000,
        },
        TxResultBodyV2::Disarmed { grant_id: [0; 16] },
        TxResultBodyV2::Accepted { tx_id: 0 },
        TxResultBodyV2::Unknown { tx_id: 0 },
        TxResultBodyV2::Terminal {
            tx_id: 0,
            outcome: SessionTerminalV2::ControllerSuccess,
        },
        TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::StaleScope,
            request: None,
        },
        TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::NotArmed,
            request: None,
        },
        TxResultBodyV2::Rejected {
            reason: TxRejectionReasonV2::StaleScope,
            request: Some(TxRequestContextV2 {
                scope: scope(),
                operation: TxOperationV2::Arm,
            }),
        },
    ] {
        assert!(
            TxResultPayloadV2 {
                metadata: metadata(),
                body
            }
            .to_packet(id)
            .is_err()
        );
    }
    let unknown = result("unknown").to_packet(id).unwrap();
    assert_eq!(unknown.payload()[57], 6);
    assert_eq!(
        TxResultPayloadV2::decode(&unknown).unwrap(),
        result("unknown")
    );
    assert_ne!(result("unknown"), result("success"));
}
#[test]
fn packet_lanes_do_not_cross_or_implicitly_select_legacy() {
    for (_, packet, _) in vectors() {
        assert!(SessionPayloadV2::decode(&packet).is_err());
        assert!(EvidencePayloadV2::decode(&packet).is_err());
        if packet.packet_type() == Kind::TxRequest {
            assert!(TxResultPayloadV2::decode(&packet).is_err());
        } else {
            assert!(TxRequestPayloadV2::decode(&packet).is_err());
        }
        for kind in [Kind::Ready, Kind::Evidence, Kind::Refused] {
            let wrong =
                GatewayPacketV2::new(kind, packet.request_id(), packet.payload().to_vec()).unwrap();
            assert!(TxRequestPayloadV2::decode(&wrong).is_err());
            assert!(TxResultPayloadV2::decode(&wrong).is_err());
        }
    }
}
