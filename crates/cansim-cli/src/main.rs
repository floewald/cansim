#![forbid(unsafe_code)]

use cansim_application::{LocalRecordingAnalysis, run_motor_demo_preset, run_recording_demo};
use cansim_cli::{
    CliCommand, HELP_TEXT, parse_arguments, render_motor_demo, render_recording_inspection,
    write_motor_demo_html,
};

fn main() {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    match parse_arguments(&arguments) {
        Ok(CliCommand::DemoMotorV1 {
            include_trace,
            html_output,
            preset,
        }) => match run_motor_demo_preset(preset) {
            Ok(report) => {
                print!("{}", render_motor_demo(&report, include_trace));
                if let Some(path) = html_output {
                    if let Err(error) = write_motor_demo_html(&path, &report) {
                        eprintln!("Cansim visual report failed: {error}");
                        std::process::exit(1);
                    }
                    println!("Wrote read-only workbench snapshot: {}", path.display());
                }
            }
            Err(error) => {
                eprintln!("Cansim motor demo failed: {error}");
                std::process::exit(1);
            }
        },
        Ok(CliCommand::DemoRecordingV1 { output }) => match run_recording_demo(&output) {
            Ok(report) => println!(
                "Cansim virtual recording-v1 demo\nmode: virtual; hardware: not used\nrecording: {}\nstatus: finalized (file-sync-all-succeeded)\nrecording id: {}\ncommitted facts: {} through sequence {}\nreplay: not implemented",
                output.display(),
                report.recording_id(),
                report.fact_count(),
                report.final_sequence(),
            ),
            Err(error) => {
                eprintln!("Cansim recording demo failed: {error}");
                std::process::exit(1);
            }
        },
        Ok(CliCommand::InspectRecordingV1 { input, limit }) => {
            match LocalRecordingAnalysis::open(input) {
                Ok(analysis) => match analysis.page(None, limit) {
                    Ok(page) => print!("{}", render_recording_inspection(&page)),
                    Err(error) => {
                        eprintln!("Cansim recording inspection failed: {error}");
                        std::process::exit(1);
                    }
                },
                Err(error) => {
                    eprintln!("Cansim recording inspection failed: {error}");
                    std::process::exit(1);
                }
            }
        }
        Ok(CliCommand::Help) => print_help(),
        Err(error) => {
            eprintln!("{error}");
            print_help();
            std::process::exit(2);
        }
    }
}

fn print_help() {
    print!("{HELP_TEXT}");
}
