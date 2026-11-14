use cansim_application::{export_binary_can_trace, inspect_binary_can_trace};
use cansim_core::CanFrameForm;
use cansim_trace_blf::BlfCodec;
const PLAIN: &[u8] = include_bytes!("fixtures/mixed-plain.blf");
const ZLIB: &[u8] = include_bytes!("fixtures/mixed-zlib.blf");
#[test]
fn independent_fixtures_and_native_roundtrip_preserve_exact_frames() {
    let plain = inspect_binary_can_trace(&BlfCodec, PLAIN).unwrap();
    let zipped = inspect_binary_can_trace(&BlfCodec, ZLIB).unwrap();
    assert_eq!(plain.records, zipped.records);
    assert_eq!(plain.records.len(), 6);
    assert_eq!(plain.records[3].at_ns, 1_234_567_000);
    assert_eq!(plain.records[5].frame.form(), CanFrameForm::FdData);
    assert_eq!(plain.records[5].frame.payload(), Some(&[][..]));
    assert!(export_binary_can_trace(&BlfCodec, PLAIN, false).is_err());
    let out = export_binary_can_trace(&BlfCodec, PLAIN, true).unwrap();
    let reopened = inspect_binary_can_trace(&BlfCodec, &out.document).unwrap();
    assert_eq!(plain.records, reopened.records);
}
#[test]
fn every_truncated_prefix_and_structural_near_miss_refuses() {
    for source in [PLAIN, ZLIB] {
        for end in 0..source.len() {
            assert!(
                inspect_binary_can_trace(&BlfCodec, &source[..end]).is_err(),
                "accepted prefix {end}"
            );
        }
    }
    for (offset, byte) in [
        (4, 143),
        (16, 0),
        (32, 99),
        (144, b'X'),
        (148, 17),
        (154, 0xff),
        (156, 11),
        (160, 1),
        (164, 0xff),
        (188, 73),
        (192, 0),
        (198, 1),
        (210, 0x80),
        (211, 9),
        (213, 0xff),
    ] {
        let mut bad = PLAIN.to_vec();
        bad[offset] = byte;
        assert!(
            inspect_binary_can_trace(&BlfCodec, &bad).is_err(),
            "accepted mutation {offset}"
        );
    }
    let mut corrupt = ZLIB.to_vec();
    let size = u32::from_le_bytes(corrupt[152..156].try_into().unwrap()) as usize;
    corrupt[144 + size - 1] ^= 0x80;
    assert!(inspect_binary_can_trace(&BlfCodec, &corrupt).is_err());
    let mut overflow = PLAIN.to_vec();
    overflow[192..196].copy_from_slice(&1u32.to_le_bytes());
    overflow[200..208].copy_from_slice(&u64::MAX.to_le_bytes());
    assert!(inspect_binary_can_trace(&BlfCodec, &overflow).is_err());
}

#[test]
fn compressed_stream_requires_completion_and_bounded_exact_output() {
    use std::io::Write;
    fn wrap(payload: &[u8], expected: u32) -> Vec<u8> {
        let size = 32 + payload.len();
        let mut out = PLAIN[..176].to_vec();
        out[160..162].copy_from_slice(&2u16.to_le_bytes());
        out[152..156].copy_from_slice(&(size as u32).to_le_bytes());
        out[168..172].copy_from_slice(&expected.to_le_bytes());
        out[24..32].copy_from_slice(&(176 + u64::from(expected)).to_le_bytes());
        out.extend_from_slice(payload);
        out.extend(vec![0; size % 4]);
        let length = out.len() as u64;
        out[16..24].copy_from_slice(&length.to_le_bytes());
        out
    }
    let size = u32::from_le_bytes(ZLIB[152..156].try_into().unwrap()) as usize;
    let compressed = &ZLIB[176..144 + size];
    // Repair all outer sizes: only zlib end/checksum is missing, not the container.
    assert!(
        inspect_binary_can_trace(&BlfCodec, &wrap(&compressed[..compressed.len() - 1], 492))
            .is_err()
    );
    let mut extra = compressed.to_vec();
    extra.push(0);
    assert!(inspect_binary_can_trace(&BlfCodec, &wrap(&extra, 492)).is_err());
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    encoder.write_all(&vec![0; 8193]).unwrap();
    let bomb = encoder.finish().unwrap();
    assert!(
        inspect_binary_can_trace(&BlfCodec, &wrap(&bomb, 8193))
            .unwrap_err()
            .contains("8192")
    );
    assert!(inspect_binary_can_trace(&BlfCodec, &wrap(&bomb, 1)).is_err());
}
