"""Edit these definitions in any editor, then explicitly generate a workspace."""

import argparse
from pathlib import Path

from definitions import MotorWorkspace, TargetAction


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True, help="new JSON file; never overwritten")
    parser.add_argument("--status-period-ms", type=int, default=100)
    args = parser.parse_args()

    workspace = MotorWorkspace(
        name="Virtual motor bench",
        status_period_ms=args.status_period_ms,
        actions=(
            TargetAction(id="direction_1", target_ticks=750),
            TargetAction(id="direction_2", target_ticks=250),
        ),
    )
    try:
        workspace.write(args.output)
    except (OSError, ValueError) as error:
        parser.exit(1, f"Workspace generation failed: {error}\n")
    print(f"Generated {args.output}; validate natively before running. No hardware was accessed.")


if __name__ == "__main__":
    main()
