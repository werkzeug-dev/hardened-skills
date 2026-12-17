# SPDX-License-Identifier: Apache-2.0
"""Check a reader executable against draft directory cases. Standard library only."""
import argparse
import json
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

SUITE = Path(__file__).resolve().parents[1] / "contract/0.1.0/conformance/directories.json"


def check(command, case):
    with TemporaryDirectory() as tmp:
        path = Path(tmp) / "outline"
        path.mkdir()
        (path / "SKILL.md").write_bytes(case["skill"].encode())
        if "extra" in case:
            (path / "extra.txt").write_bytes(case["extra"].encode())
        process = subprocess.run([*command, str(path)], capture_output=True, timeout=30, check=False)
        if process.returncode not in (0, 1):
            raise ValueError(f"reader failed with exit status {process.returncode}")
        rows = json.loads(process.stdout)
        if not isinstance(rows, list) or len(rows) != 1 or not isinstance(rows[0], dict):
            raise ValueError("expected one report in a JSON array")
        row = rows[0]
        if case["valid"]:
            if process.returncode or row.get("manifest_digest") != case["manifest_digest"] or "error" in row:
                raise ValueError("expected a valid skill with the specified manifest digest")
        elif process.returncode != 1 or not isinstance(row.get("error"), str) or not row["error"]:
            raise ValueError("expected rejection with an error message")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reader", nargs="+", help="executable and arguments after --")
    args = parser.parse_args()
    cases = json.loads(SUITE.read_text(encoding="utf-8"))["cases"]
    failures = {}
    for case in cases:
        try:
            check(args.reader, case)
        except (ValueError, OSError, subprocess.TimeoutExpired) as error:
            failures[case["id"]] = str(error)
    print(json.dumps({"group": "directories", "cases": len(cases), "failures": failures}, indent=2))
    return int(bool(failures) or not cases)


if __name__ == "__main__":
    raise SystemExit(main())
