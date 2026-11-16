"""Check local Cansim companions; Python 3.9+, no installation or registration."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import selectors
import signal
import time
import sys
import tempfile

PROTOCOL = "2025-11-25"
MAX_OUTPUT = 1_000_000


def require(condition, message):
    if not condition:
        raise ValueError(message)


def binary_paths(directory):
    suffix = ".exe" if os.name == "nt" else ""
    paths = tuple((directory / (name + suffix)).resolve() for name in ("cansim-cli", "cansim-automation"))
    for path in paths:
        require(path.is_file(), "missing companion executable: " + path.name)
    return paths


def run_process(command, cwd, *, data=b"", timeout=30, limit=MAX_OUTPUT):
    """Apply one deadline to the owned process group and all inherited pipes."""
    require(sys.platform == "darwin" or sys.platform.startswith("linux"),
            "pilot checker supports macOS and Linux only; Windows support is pending")
    proc = subprocess.Popen(command, cwd=cwd, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                            stderr=subprocess.PIPE, start_new_session=True, bufsize=0)
    selector = selectors.DefaultSelector()
    buffers = {"stdout": bytearray(), "stderr": bytearray()}
    remaining = memoryview(data)
    deadline = time.monotonic() + timeout
    try:
        for name, stream in (("stdout", proc.stdout), ("stderr", proc.stderr)):
            os.set_blocking(stream.fileno(), False)
            selector.register(stream, selectors.EVENT_READ, name)
        if remaining:
            os.set_blocking(proc.stdin.fileno(), False)
            selector.register(proc.stdin, selectors.EVENT_WRITE, "stdin")
        else:
            proc.stdin.close()
        while selector.get_map() or proc.poll() is None:
            interval = deadline - time.monotonic()
            require(interval > 0, "process timed out")
            # Poll the leader even when it closes all pipes before exiting.
            for key, _ in selector.select(min(interval, 0.05)):
                stream, name = key.fileobj, key.data
                if name == "stdin":
                    try:
                        count = os.write(stream.fileno(), remaining[:65536])
                        remaining = remaining[count:]
                    except BrokenPipeError:
                        remaining = remaining[:0]
                    if not remaining:
                        selector.unregister(stream)
                        stream.close()
                else:
                    chunk = os.read(stream.fileno(), 8192)
                    if not chunk:
                        selector.unregister(stream)
                        stream.close()
                    else:
                        output = buffers[name]
                        require(len(output) + len(chunk) <= limit, "process output limit exceeded")
                        output.extend(chunk)
        require(proc.returncode == 0, "process exited unsuccessfully")
        return bytes(buffers["stdout"])
    finally:
        # Even a successful leader may have left a child holding inherited pipes.
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        selector.close()
        for stream in (proc.stdin, proc.stdout, proc.stderr):
            if not stream.closed:
                stream.close()
        proc.wait()


def parse_replies(raw, expected):
    try:
        replies = [json.loads(line) for line in raw.decode("utf-8").splitlines()]
    except (ValueError, UnicodeDecodeError) as error:
        raise ValueError("malformed MCP reply") from error
    require(len(replies) == len(expected), "unexpected MCP reply count")
    for reply, identity in zip(replies, expected):
        require(isinstance(reply, dict) and reply.get("jsonrpc") == "2.0" and reply.get("id") == identity,
                "mismatched MCP reply identity")
        require(not ("result" in reply and "error" in reply), "ambiguous MCP reply")
        if identity != 5:
            require(isinstance(reply.get("result"), dict) and "error" not in reply, "MCP request failed")
    return replies


def check_denial(reply):
    error = reply.get("error")
    require(isinstance(error, dict) and error.get("code") == -32602 and
            error.get("message") == "tool unavailable under this launch policy" and "result" not in reply,
            "virtual-control refusal was not confirmed")


def request(identity, method, params):
    return {"jsonrpc": "2.0", "id": identity, "method": method, "params": params}


def initialize():
    return request(1, "initialize", {"protocolVersion": PROTOCOL, "capabilities": {},
        "clientInfo": {"name": "cansim-pilot-check", "version": "1"}})


def call(identity, name, arguments):
    return request(identity, "tools/call", {"name": name, "arguments": arguments})


def communicate(executable, cwd, messages, allow_virtual=False):
    command = [str(executable)] + (["--allow-virtual-control"] if allow_virtual else [])
    data = ("\n".join(json.dumps(message) for message in messages) + "\n").encode()
    return run_process(command, cwd, data=data)


def structured(reply):
    result = reply.get("result", {})
    require(result.get("isError") is False and isinstance(result.get("structuredContent"), dict),
            "MCP tool did not return structured success")
    return result["structuredContent"]


def check_mixed_fd(report):
    require(report.get("format") == "cansim-configured-node-measurement-v2" and
            report.get("mode") == "virtual" and report.get("hardware_access") is False and
            report.get("running") is False and report.get("time_ms") == 100,
            "unexpected mixed FD result")
    rows = report.get("observations")
    require(isinstance(rows, list) and len(rows) == 3, "mixed FD observation count differs")
    expected = [
        ("fd_publisher", 1280, list(range(64)), "fd_data", 15, {"bit_rate_switch": True, "error_state_indicator": False}, 0),
        ("fd_responder", 1282, [170] * 12, "fd_data", 9, {"bit_rate_switch": False, "error_state_indicator": True}, 0),
        ("classic_publisher", 1281, [1, 2, 3, 4], "classic_data", 4, None, 100_000_000),
    ]
    for row, (source, can_id, data, form, dlc, flags, time_ns) in zip(rows, expected):
        require(isinstance(row, dict) and (row.get("source"), row.get("can_id"), row.get("data"),
            row.get("frame_form"), row.get("dlc"), row.get("fd_flags"), row.get("time_ns")) ==
            (source, can_id, data, form, dlc, flags, time_ns), "mixed FD original observation differs")
    sequences = [row.get("sequence") for row in rows]
    require(all(type(n) is int and n > 0 for n in sequences) and sequences == sorted(set(sequences)),
            "invalid mixed FD sequence")


def digest(path):
    h = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()


def run_check(bin_dir, virtual=False):
    cli, mcp = binary_paths(bin_dir.resolve())
    hashes = {"cli_sha256": digest(cli), "mcp_sha256": digest(mcp)}
    notice = {"jsonrpc": "2.0", "method": "notifications/initialized"}
    with tempfile.TemporaryDirectory(prefix="cansim-pilot-") as directory:
        cwd = Path(directory)
        help_text = run_process([str(cli), "--help"], cwd)
        require(b"Cansim local commands:" in help_text and b"configured-measurement" in help_text,
                "CLI help did not identify Cansim")
        messages = [initialize(), notice, request(2, "tools/list", {}), call(3, "cansim_capabilities", {}),
                    call(4, "cansim_workflow_guide", {}), call(5, "cansim_virtual_lin_demo", {})]
        init, listing, capabilities, guidance, denial = parse_replies(communicate(mcp, cwd, messages), [1, 2, 3, 4, 5])
        server = init["result"].get("serverInfo", {})
        require(init["result"].get("protocolVersion") == PROTOCOL and server.get("name") == "cansim-virtual" and
                isinstance(server.get("version"), str) and bool(server["version"]), "unexpected MCP server identity")
        tools = listing["result"].get("tools")
        require(isinstance(tools, list), "missing MCP tools")
        names = [tool.get("name") for tool in tools if isinstance(tool, dict)]
        require(all(name in names for name in ("cansim_capabilities", "cansim_workflow_guide")) and
                "cansim_virtual_lin_demo" not in names, "unexpected read-only tool discovery")
        caps, guide = structured(capabilities), structured(guidance)
        require(caps.get("read_only") is True and caps.get("session_ownership") == "standalone", "read-only standalone mode not confirmed")
        require(guide.get("guide_version") == 1 and guide.get("executes_actions") is False and
                guide.get("repository_required") is False, "invalid embedded workflow guide")
        workflows = guide.get("workflows")
        require(isinstance(workflows, list), "missing embedded workflows")
        examples = [flow.get("example") for flow in workflows if isinstance(flow, dict) and flow.get("id") == "configured_bench"]
        require(len(examples) == 1 and isinstance(examples[0], dict), "missing embedded configured example")
        example = examples[0]
        check_denial(denial)
        if virtual:
            rehearsal = Path(__file__).resolve().with_name("rehearse.py")
            require(rehearsal.is_file(), "missing virtual rehearsal")
            raw = run_process([sys.executable, str(rehearsal), "all", "--bin-dir", str(cli.parent)], cwd, timeout=120)
            try:
                result = json.loads(raw)
            except (ValueError, UnicodeDecodeError) as error:
                raise ValueError("malformed rehearsal result") from error
            require(result.get("mode") == "virtual" and result.get("passed") == ["door", "missing-door", "can-fd", "lin"],
                    "virtual rehearsal did not pass all cases")
            # Recheck evidence so a success exit or a list of names cannot create a false pass.
            import rehearse
            cases = result.get("results", {})
            for name in ("door", "missing-door"):
                require(cases[name]["checks"].get("cli_matches_mcp") is True, "CLI/MCP comparison missing")
                rehearse.check_door(cases[name]["evidence"], name == "missing-door")
            rehearse.check_fd(cases["can-fd"]["evidence"])
            rehearse.check_lin(cases["lin"]["evidence"])
            require(example.get("tool") == "cansim_configured_measurement_run" and isinstance(example.get("arguments"), dict), "invalid embedded example")
            response = parse_replies(communicate(mcp, cwd, [initialize(), notice, call(2, example["tool"], example["arguments"])], True), [1, 2])
            mixed = structured(response[1])
            check_mixed_fd(mixed)
            require(mixed.get("document_sha256") == hashlib.sha256(example["arguments"]["document"].encode()).hexdigest(), "embedded document digest mismatch")
        require(hashes == {"cli_sha256": digest(cli), "mcp_sha256": digest(mcp)}, "companion changed during check")
    return {"format": "cansim-pilot-readiness-v1", "read_only_checks": "passed", "virtual_checks": "passed" if virtual else "not_requested",
            "observed": dict(hashes, mcp_server_version=server["version"], mcp_protocol=PROTOCOL),
            "manual_client_configuration": {"mcpServers": {"cansim": {"command": str(mcp), "args": []}}},
            "configuration_note": "Moving the executable requires regenerating its absolute path.",
            "limits": "Observed local companion behavior only; not source provenance, signed distribution, clean-machine or client acceptance."}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin-dir", type=Path, required=True, help="Directory containing CLI and MCP executables")
    parser.add_argument("--virtual", action="store_true", help="Also run isolated virtual examples")
    args = parser.parse_args()
    print(json.dumps(run_check(args.bin_dir, args.virtual), indent=2))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError) as error:
        print("Pilot check failed: " + str(error), file=sys.stderr)
        sys.exit(1)
