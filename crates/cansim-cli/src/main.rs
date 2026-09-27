#![forbid(unsafe_code)]

use cansim_application::run_motor_demo_preset;
use cansim_cli::{
    CliCommand, HELP_TEXT, parse_arguments, render_motor_demo, write_motor_demo_html,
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
