use cansim_application::RxSessionV2Port;
use cansim_esp32_serial::SessionV2RxSerial;
use std::io::{self, Read, Write};

#[derive(Default)]
struct Stream {
    written: Vec<u8>,
    flush_failed: bool,
    write_failed: bool,
    read_error: Option<io::ErrorKind>,
    eof: bool,
}
impl Read for Stream {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        if let Some(kind) = self.read_error {
            return Err(kind.into());
        }
        if self.eof {
            return Ok(0);
        }
        bytes.fill(0x55);
        Ok(bytes.len())
    }
}
impl Write for Stream {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        // Short progress is normal; a later failure still makes dispatch uncertain.
        if self.write_failed && !self.written.is_empty() {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        let n = bytes.len().min(3);
        self.written.extend_from_slice(&bytes[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        if self.flush_failed {
            Err(io::ErrorKind::BrokenPipe.into())
        } else {
            Ok(())
        }
    }
}
fn fixture(key: &str) -> Vec<u8> {
    let hex = include_str!("../../../hil/fixtures/session-v2-rx-cli.hex")
        .lines()
        .find_map(|line| line.strip_prefix(&format!("{key} ")))
        .unwrap();
    hex.as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}
#[test]
fn accepts_only_capture_control_and_reports_partial_or_flush_failure() {
    for key in ["write.0", "write.1", "write.2"] {
        assert!(
            SessionV2RxSerial::new(Stream::default())
                .write_frame(&fixture(key))
                .is_ok()
        );
    }
    assert!(
        SessionV2RxSerial::new(Stream::default())
            .write_frame(&fixture("read.2"))
            .is_err()
    );
    assert!(
        SessionV2RxSerial::new(Stream::default())
            .write_frame(&[1, 2, 0])
            .is_err()
    );
    for stream in [
        Stream {
            flush_failed: true,
            ..Stream::default()
        },
        Stream {
            write_failed: true,
            ..Stream::default()
        },
    ] {
        assert!(
            SessionV2RxSerial::new(stream)
                .write_frame(&fixture("write.0"))
                .unwrap_err()
                .contains("uncertain")
        );
    }
}
#[test]
fn bounded_reads_distinguish_idle_from_eof_and_disconnect() {
    let mut bytes = [0; 512];
    assert_eq!(
        SessionV2RxSerial::new(Stream::default())
            .read(&mut bytes)
            .unwrap(),
        256
    );
    for kind in [
        io::ErrorKind::TimedOut,
        io::ErrorKind::WouldBlock,
        io::ErrorKind::Interrupted,
    ] {
        assert_eq!(
            SessionV2RxSerial::new(Stream {
                read_error: Some(kind),
                ..Stream::default()
            })
            .read(&mut bytes)
            .unwrap(),
            0
        );
    }
    assert!(
        SessionV2RxSerial::new(Stream {
            eof: true,
            ..Stream::default()
        })
        .read(&mut bytes)
        .is_err()
    );
    assert!(
        SessionV2RxSerial::new(Stream {
            read_error: Some(io::ErrorKind::BrokenPipe),
            ..Stream::default()
        })
        .read(&mut bytes)
        .is_err()
    );
}
