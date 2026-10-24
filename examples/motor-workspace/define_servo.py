"""Generate virtual reduced-range presets; this does not enable servo hardware.

Powered use requires separate native preflight and explicit neutral500 first.
Python remains build-time only; native validates/binds the saved JSON later.
"""
import argparse
from pathlib import Path

from definitions import MotorWorkspace, TargetAction


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True, help="new JSON file; never overwritten")
    args = parser.parse_args()
    workspace = MotorWorkspace(
        name="Servo demo presets",
        status_period_ms=100,
        actions=(TargetAction(id="direction_1", target_ticks=600),
                 TargetAction(id="direction_2", target_ticks=400)),
    )
    try:
        workspace.write(args.output)
    except (OSError, ValueError) as error:
        parser.exit(1, f"Workspace generation failed: {error}\n")
    print(f"Generated {args.output}; still virtual. Native powered preflight and neutral500 required separately.")


if __name__ == "__main__":
    main()
