"""Opt-in static checker contract: python check_editor_typing.py /path/to/pyright.

The checker inspects copied source without executing it. The checker executable
and its Node runtime are developer tooling, not workspace or engine dependencies.
"""
import json
from pathlib import Path
import subprocess
import sys
import tempfile


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("supply the path to the pyright executable")
    checker = sys.argv[1]
    root = Path(__file__).resolve().parent
    samples = [root / name / subpath for name in ("servo", "cyclic")
               for subpath in ("config/workspace.py", "panels/main.py")]
    with tempfile.TemporaryDirectory(prefix="cansim-editor-check-") as temp:
        directory = Path(temp)
        copied = []
        for index, source in enumerate(samples):
            target = directory / f"sample_{index}.py"
            target.write_text(source.read_text(encoding="utf-8"), encoding="utf-8")
            copied.append(target)
        sentinel = directory / "executed"
        # If a checker ran the file, it would create this sentinel.
        with copied[1].open("a", encoding="utf-8") as file:
            file.write(f'\nfrom pathlib import Path\nPath({str(sentinel)!r}).write_text("executed")\n')
        config = directory / "pyrightconfig.json"
        config.write_text(json.dumps({"include": [str(path) for path in copied],
                                      "extraPaths": [str(root)],
                                      "typeCheckingMode": "basic",
                                      "reportMissingModuleSource": False}), encoding="utf-8")
        def check():
            return subprocess.run([checker, "--project", str(config), "--outputjson"],
                                  capture_output=True, text=True, check=False)
        good = check()
        if good.returncode != 0:
            raise AssertionError(f"bundled examples did not type-check: {good.stdout}\n{good.stderr}")
        if sentinel.exists():
            raise AssertionError("static checker executed example code")
        source = copied[1].read_text(encoding="utf-8")
        copied[1].write_text(source.replace('panel.button("Low preset"', 'panel.buttn("Low preset"')
                             .replace('motor.reported_actual_ticks', 'motor.reported_actual_tickz')
                             .replace('actions.high', 'actions.hihg'), encoding="utf-8")
        bad = check()
        diagnostics = json.loads(bad.stdout).get("generalDiagnostics", [])
        messages = "\n".join(item.get("message", "") for item in diagnostics)
        if bad.returncode == 0 or "buttn" not in messages or "reported_actual_tickz" not in messages or "hihg" not in messages:
            raise AssertionError(f"checker missed near misses: {bad.stdout}\n{bad.stderr}")
        if sentinel.exists():
            raise AssertionError("static checker executed invalid example code")
    print("Pyright resolved bundled names and rejected panel/source/action misspellings without executing source.")


if __name__ == "__main__":
    main()
