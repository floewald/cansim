"""Exercise the public bench over local CLI and MCP. Python 3.9+, standard library."""
import argparse
import hashlib
import json
from pathlib import Path
import os
import subprocess
import sys
import tempfile


def require(condition, message):
    if not condition:
        raise ValueError(message)


def execute(tool, arguments, *, stdin=None):
    result = subprocess.run([str(tool), *arguments], input=stdin, text=True,
                            capture_output=True, timeout=30, check=False)
    require(result.returncode == 0, result.stderr.strip() or f"{tool.name} exited {result.returncode}")
    return json.loads(result.stdout)


def mcp(tool, name, arguments=None):
    # The local server supports per-request negotiation on its modern stdio protocol.
    meta = {"io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientCapabilities": {},
            "io.modelcontextprotocol/clientInfo": {"name": "engineering-rehearsal", "version": "1"}}
    request = {"jsonrpc": "2.0", "id": 1, "method": "tools/call",
               "params": {"name": name, "arguments": arguments or {}, "_meta": meta}}
    reply = execute(tool, ["--allow-virtual-control"], stdin=json.dumps(request) + "\n")
    require(reply.get("id") == 1 and "result" in reply, f"MCP {name}: {reply.get('error')}")
    result = reply["result"]
    require(result.get("isError") is False, f"MCP {name}: {result.get('content')}")
    return result["structuredContent"]


def check_lin(report):
    events = report["events"]
    require(report["ownership"] == "isolated_lin_demo" and len(events) == 10,
            "Expected five original header/response pairs")
    for slot in range(5):
        header, response = events[2*slot:2*slot+2]
        time_ns = (slot + 1) * 10_000_000
        require(header["kind"] == "header" and header["participant"] == "lin_controller"
                and header["identifier"] == 0x10 and header["protected_identifier"] == 0x50
                and header["break"] == "symbolic" and header["sync_byte"] == 0x55
                and int(header["sequence"]) == 2*slot+1 and int(header["at_ns"]) == time_ns,
                f"Unexpected LIN header in slot {slot+1}")
        require(response["kind"] == "response" and response["participant"] == "lin_responder"
                and response["data"] == [0x4a, 0x55, 0x93, 0xe5] and response["checksum"] == 0x96
                and response["header_sequence"] == header["sequence"]
                and int(response["sequence"]) == 2*slot+2 and int(response["at_ns"]) == time_ns,
                f"Unexpected LIN response in slot {slot+1}")


def check_fd(report):
    frame = report["frame"]
    expected = bytes(10) + bytes.fromhex("a5 02 00 00 00 00")
    require(report["ownership"] == "isolated_fd_arxml_demo" and frame["identifier"] == 0x321
            and frame["identifier_format"] == "standard" and frame["frame_form"] == "fd_data"
            and frame["bit_rate_switch"] is True and frame["dlc"] == 10
            and bytes(frame["data"]) == expected, "CAN FD fixture identity, flags or bytes differ")
    samples = report["decode"]["samples"]
    require(report["decode"]["kind"] == "decoded" and len(samples) == 1
            and samples[0]["signal_name"] == "ProbeValue" and samples[0]["raw_value"] == "677"
            and samples[0]["physical_value"]["display"] == "67.7",
            "The FD observation did not decode to ProbeValue 67.7")


def assert_door_response(observations, request, deadline_ms):
    for frame in observations:
        if (frame["source"] == "door_ecu" and frame["can_id"] == 0x302 and frame["data"] == [2, 0]
                and frame["sequence"] > request["sequence"]
                and 0 <= frame["time_ns"] - request["time_ns"] <= deadline_ms * 1_000_000):
            return frame["sequence"]
    raise ValueError(f"Door ECU response timeout after {deadline_ms} ms (request #{request['sequence']})")


def check_door(report, absent):
    frames = report["observations"]
    require(report["running"] is False and report["time_ms"] == 110, "Expected a stopped 110 ms run")
    requests = [frame for frame in frames if frame["source"] == "lock_switch" and frame["can_id"] == 0x301]
    require(len(requests) == 2 and requests[0]["data"] == requests[1]["data"]
            and requests[0]["sequence"] < requests[1]["sequence"], "Missing repeated Lock request")
    if absent:
        require(frames == requests and not report["decisions"], "Unexpected traffic with Door ECU absent")
        # The full 100 ms deadline has elapsed even for the second request.
        require(report["time_ms"] * 1_000_000 - requests[-1]["time_ns"] >= 100_000_000,
                "The virtual timeout window has not elapsed")
        return {"expected_timeout": True, "request_sequence": requests[0]["sequence"]}
    response_sequence = assert_door_response(frames, requests[0], 100)
    require(len(frames) == 3 and response_sequence < requests[1]["sequence"],
            "Unexpected reply after the captured command was replayed")
    expected = ["accepted", "repeated_counter"]
    decisions = report["decisions"]
    require(len(decisions) == 2, "Expected two separate receiver decisions")
    for decision, verdict, frame in zip(decisions, expected, requests):
        require(decision["node_id"] == "door_ecu" and decision["verdict"] == verdict
                and decision["locked"] is True and decision["input_sequence"] == frame["sequence"]
                and decision["last_accepted_sequence"] == requests[0]["sequence"],
                "The receiver's verdict does not refer to the original frame")
    return {"response_sequence": response_sequence, "replay_sequence": requests[1]["sequence"]}


def run_door(cli, automation, absent):
    example = Path(__file__).with_name("body-can-authenticated.bench.json")
    with tempfile.TemporaryDirectory() as directory:
        project = example
        if absent:
            bench = json.loads(example.read_bytes())
            bench["nodes"] = [n for n in bench["nodes"] if n["id"] != "door_ecu"]
            bench["placement"] = [p for p in bench["placement"] if p["id"] != "door_ecu"]
            project = Path(directory) / "no-receiver.bench.json"
            project.write_text(json.dumps(bench), encoding="utf-8")
        actions = Path(directory) / "actions.json"
        send = {"kind": "send", "nodeId": "lock_switch"}
        actions.write_text(json.dumps([send, {"kind": "advance", "deltaMs": 10},
                                       send, {"kind": "advance", "deltaMs": 100}]), encoding="utf-8")
        report = execute(cli, ["run", "configured-measurement", "--input", str(project),
                               "--operations", str(actions)])
        require(report["document_sha256"] == hashlib.sha256(project.read_bytes()).hexdigest(),
                "Report belongs to another document")
        peer = mcp(automation, "cansim_configured_measurement_run",
                   {"document": project.read_bytes().decode("utf-8"), "operations": json.loads(actions.read_bytes())})
        require(peer == report, "MCP and CLI disagree on the configured measurement")
        checks = check_door(report, absent)
        checks["cli_matches_mcp"] = True
        return {"checks": checks, "evidence": report}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("case", choices=["all", "door", "missing-door", "can-fd", "lin"])
    parser.add_argument("--bin-dir", required=True, type=Path, help="Folder containing Cansim executables")
    parser.add_argument("--summary", action="store_true", help="Print short human-readable results instead of JSON")
    args = parser.parse_args()
    directory = args.bin_dir.resolve()
    suffix = ".exe" if os.name == "nt" else ""
    cli = directory / ("cansim-cli" + suffix)
    automation = directory / ("cansim-automation" + suffix)
    results = {}
    for case in (["door", "missing-door", "can-fd", "lin"] if args.case == "all" else [args.case]):
        if case in ("door", "missing-door"):
            results[case] = run_door(cli, automation, case == "missing-door")
        else:
            report = mcp(automation, "cansim_virtual_fd_arxml_demo" if case == "can-fd"
                         else "cansim_virtual_lin_demo")
            (check_fd if case == "can-fd" else check_lin)(report)
            results[case] = {"evidence": report}
    if not args.summary:
        print(json.dumps({"mode": "virtual", "passed": list(results), "results": results}, indent=2))
        return
    print("Cansim · virtual bench")
    for case, result in results.items():
        evidence = result["evidence"]
        if case == "door":
            print(f"PASS  Door replied at #{result['checks']['response_sequence']}. "
                  f"Replay #{result['checks']['replay_sequence']} was rejected.")
        elif case == "missing-door":
            print("PASS  Removed Door ECU. The expected 100 ms response timeout was observed.")
        elif case == "can-fd":
            print(f"PASS  FD frame 0x{evidence['frame']['identifier']:X} · "
                  f"ProbeValue = {evidence['decode']['samples'][0]['physical_value']['display']}.")
        else:
            print(f"PASS  LIN · {len(evidence['events'])//2} header/response pairs "
                  f"with checksum 0x{evidence['events'][1]['checksum']:02X}.")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError, subprocess.TimeoutExpired) as error:
        print(f"Rehearsal failed: {error}", file=sys.stderr)
        sys.exit(1)
