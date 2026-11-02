"""CLI composition root; all output and errors are structured JSON."""

import argparse
import getpass
import json
import sys
from importlib import resources
from pathlib import Path

from . import application, vector, virtual
from .adapters import JsonAudit, load_matrix, read_json
from .diagnostics import DiagnosticError
from .model import Target


def write_new(path, value):
    with Path(path).open("x", encoding="utf-8") as stream:
        json.dump(value, stream, indent=2, allow_nan=False)
        stream.write("\n")


def load_action(path):
    path = Path(path)
    config = read_json(path)
    matrix = load_matrix(path.parent / config["database"]["path"])
    return application.prepare(config, matrix), matrix


def parser():
    p = argparse.ArgumentParser(
        description="Cansim ARXML / VN1640A single-command tracer (experimental)"
    )
    commands = p.add_subparsers(dest="command", required=True)
    commands.add_parser(
        "devices",
        help="Windows: list driver-reported Vector channels, without activating them",
    )
    commands.add_parser(
        "doctor",
        help="Windows: shareable runtime/discovery check; no channel activation or hardware identities",
    )
    example = commands.add_parser(
        "example", help="copy a software-only example into a new folder"
    )
    example.add_argument("--output", type=Path, required=True)
    inspect = commands.add_parser(
        "inspect", help="inspect an ARXML catalogue; no hardware"
    )
    inspect.add_argument("--arxml", required=True, type=Path)
    draft = commands.add_parser(
        "draft", help="create an inert action template; signal values need editing"
    )
    draft.add_argument("--arxml", required=True, type=Path)
    draft.add_argument("--message", required=True)
    draft.add_argument(
        "--bus", required=True, help="exact imported bus name; use <none> for null"
    )
    draft.add_argument("--output", required=True, type=Path)
    for name, help_text in (
        ("preview", "encode and review action bytes; no hardware"),
        ("rehearse", "send exact bytes through two in-process virtual endpoints"),
        ("send", "Windows: explicitly arm and submit one reviewed message"),
    ):
        cmd = commands.add_parser(name, help=help_text)
        cmd.add_argument("--project", required=True, type=Path)
        if name == "send":
            cmd.add_argument("--arm", required=True, metavar="REVIEW_TOKEN")
            cmd.add_argument(
                "--confirm-bench",
                action="store_true",
                help="confirm isolated target, correct wiring, exclusive ownership and independent actuator cutoff",
            )
            cmd.add_argument(
                "--audit",
                required=True,
                type=Path,
                help="new required audit JSONL file",
            )
    monitor = commands.add_parser(
        "monitor", help="Windows: bounded listen-only capture, with no application TX"
    )
    monitor.add_argument("--project", required=True, type=Path)
    monitor.add_argument("--seconds", required=True, type=float)
    monitor.add_argument(
        "--output", required=True, type=Path, help="new capture JSON file"
    )
    return p


def run(args):
    if args.command == "devices":
        return vector.discovery(include_identity=True)
    if args.command == "doctor":
        return vector.discovery()
    if args.command == "example":
        args.output.mkdir(parents=True, exist_ok=False)
        source = resources.files("cansim_vector") / "fixtures"
        for name in ("demo.arxml", "demo.json"):
            (args.output / name).write_bytes((source / name).read_bytes())
        return {
            "schema": 1,
            "project": str(args.output / "demo.json"),
            "hardware": "not used",
        }
    if args.command in ("inspect", "draft"):
        matrix = load_matrix(args.arxml)
        if args.command == "inspect":
            return matrix.inventory()
        message = matrix.select(
            args.message, None if args.bus == "<none>" else args.bus
        )
        if reasons := matrix.blockers(message):
            raise ValueError("cannot draft a transmit action: " + "; ".join(reasons))
        config = {
            "schema": 1,
            "database": {"path": str(args.arxml.resolve()), "sha256": matrix.digest},
            "network": {
                "serial": None,
                "channel": 0,
                "bitrate": 500000,
                "fd": message.is_fd,
                "data_bitrate": 2000000 if message.is_fd else None,
            },
            "action": {
                "name": "demo_action",
                "message": message.name,
                "bus": message.bus_name,
                "signals": {s.name: None for s in message.signals},
                "reviewed_single_frame": False,
                "brs": False,
            },
        }
        write_new(args.output, config)
        return {
            "schema": 1,
            "project": str(args.output),
            "state": "draft: set every signal, review network settings and single-frame suitability",
        }
    if args.command == "monitor":
        # A receive-only operation does not require a valid transmit action.
        config = read_json(args.project)
        matrix = load_matrix(args.project.parent / config["database"]["path"])
        if config["database"]["sha256"] != matrix.digest:
            raise ValueError("ARXML SHA256 changed")
        target = Target(**config["network"])
        # Reserve output before opening hardware; never overwrite another run.
        with args.output.open("x", encoding="utf-8") as stream:
            try:
                result = application.monitor(
                    target,
                    matrix,
                    config["action"]["bus"],
                    vector.open_vector,
                    args.seconds,
                )
                json.dump(result, stream, indent=2, allow_nan=False)
            except BaseException as error:
                stream.write(
                    json.dumps({"schema": 1, "state": "failed", "error": str(error)})
                )
                raise
        return {
            "schema": 1,
            "capture": str(args.output),
            "count": len(result["observations"]),
            "stop_reason": result["stop_reason"],
            "state": result["state"],
        }
    prepared, matrix = load_action(args.project)
    if args.command == "preview":
        return prepared.report()
    if args.command == "rehearse":
        return application.rehearse(prepared, matrix, virtual.exchange)
    application.authorize(prepared, args.arm, args.confirm_bench)
    with JsonAudit(args.audit) as audit:
        return application.send_once(
            prepared,
            args.arm,
            args.confirm_bench,
            vector.open_vector,
            audit,
            actor=getpass.getuser(),
            matrix=matrix,
        )


def main(argv=None):
    args = parser().parse_args(argv)
    try:
        result = run(args)
        print(json.dumps(result, indent=2, allow_nan=False))
        return 1 if result.get("state") == "failed" else 0
    except KeyboardInterrupt:
        print(
            json.dumps(
                {
                    "schema": 1,
                    "state": "interrupted",
                    "dispatch": "inspect audit; no retry inferred",
                }
            ),
            file=sys.stderr,
        )
        return 130
    except Exception as error:  # noqa: BLE001 -- preserve failure at the outer I/O boundary
        print(
            json.dumps(
                {
                    "schema": 1,
                    "state": "failed",
                    **(
                        error.fields
                        if isinstance(error, DiagnosticError)
                        else {"error": str(error)}
                    ),
                    "dispatch": "inspect audit if send was attempted; no automatic retry",
                }
            ),
            file=sys.stderr,
        )
        return 1


if __name__ == "__main__":
    sys.exit(main())
