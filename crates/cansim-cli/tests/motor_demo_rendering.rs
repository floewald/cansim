use cansim_application::run_motor_demo;
use cansim_cli::{CliCommand, CliParseError, parse_arguments, render_motor_demo};

#[test]
fn parser_accepts_only_the_small_explicit_demo_grammar() {
    assert_eq!(parse_arguments(&[]).unwrap(), CliCommand::Help);
    assert_eq!(
        parse_arguments(&["demo".into(), "motor-v1".into()]).unwrap(),
        CliCommand::DemoMotorV1 {
            include_trace: false
        }
    );
    assert_eq!(
        parse_arguments(&["demo".into(), "motor-v1".into(), "--trace".into()]).unwrap(),
        CliCommand::DemoMotorV1 {
            include_trace: true
        }
    );
    assert_eq!(
        parse_arguments(&["demo".into(), "unknown".into()]),
        Err(CliParseError::UnknownDemoName {
            value: "unknown".into()
        })
    );
}

#[test]
fn rendered_default_demo_is_concise_and_trace_mode_includes_raw_bytes() {
    let report = run_motor_demo().unwrap();
    let default_rendered = render_motor_demo(&report, false);
    let trace_rendered = render_motor_demo(&report, true);

    assert!(default_rendered.starts_with("Cansim virtual motor-v1 demo\n"));
    assert!(default_rendered.contains("mode: virtual; hardware: not used"));
    assert!(default_rendered.contains("time: 1.000 s virtual"));
    assert!(default_rendered.contains("motor: position=100 ticks; direction=Forward; moving=true"));
    assert!(default_rendered.contains("trace: 11 frame observations; Classic CAN=1; CAN FD=10"));
    assert!(
        default_rendered
            .contains("latest status: position=100 ticks; speed=100 percent; counter=9")
    );
    assert!(!default_rendered.contains("raw trace rows:"));
    assert!(trace_rendered.contains("raw trace rows:"));
    assert!(trace_rendered.contains("0.000 ms      0x100  Classic CAN     [01 01 64]"));
    assert!(trace_rendered.contains("1000.000 ms   0x101  CAN FD (16B)    [64 00 03 64 09"));
}

#[test]
fn repeat_rendering_is_byte_identical() {
    let first = render_motor_demo(&run_motor_demo().unwrap(), true);
    let second = render_motor_demo(&run_motor_demo().unwrap(), true);

    assert_eq!(first, second);
}
