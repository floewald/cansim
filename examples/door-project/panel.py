"""Edit PANEL and explicitly generate inert JSON; opening a project never runs Python."""
import argparse
import json

PANEL = {
    "title": "Door CAN",
    "control_label": "Lock",
    "control_node": "lock_switch",
    "value_label": "Door lock reply",
    "message": "Door",
    "signal": "LockState",
}

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", required=True)
    args = parser.parse_args()
    with open(args.output, "x", encoding="utf-8", newline="\n") as output:
        json.dump(PANEL, output, indent=2)
        output.write("\n")
