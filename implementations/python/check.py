# SPDX-License-Identifier: Apache-2.0
"""Run shared vectors, then optionally compare registry results with another checker."""
import argparse
import json
from pathlib import Path
from tempfile import TemporaryDirectory

import yaml

from hardened_skills import SCHEMA, SUITE, inspect, load, parse, require, risk, target, validate


def cases(file, section="cases"):
    return load(SUITE / f"{file}.json")[section]


def verdict(check, case):
    try:
        check()
        error = None
    except (ValueError, yaml.YAMLError) as exc:
        error = str(exc)
    require((error is None) == case["valid"], f"{case.get('id', case)}: {error or 'accepted'}")


def directory(case):
    with TemporaryDirectory() as tmp:
        path = Path(tmp)
        (path / "SKILL.md").write_bytes(case["skill"].encode())
        if "extra" in case:
            (path / "extra.txt").write_bytes(case["extra"].encode())
        result = inspect(path)
        if case["valid"]:
            require(result["manifest_digest"] == case["manifest_digest"], "manifest digest")


def vectors():
    SCHEMA.check_schema(SCHEMA.schema)
    passed = {}
    skipped = []
    for case in cases("manifests"):
        verdict(lambda: validate(parse(case["manifest"]), "self"), case)
    passed["manifests"] = len(cases("manifests"))
    for case in cases("directories"):
        verdict(lambda: directory(case), case)
    passed["directories"] = len(cases("directories"))
    for case in cases("values"):
        if case.get("needs") == "public-suffix-list":
            skipped.append(case["value"])
            continue
        m = {"version": "0.6.0", "capabilities": {}, "files": {"SKILL.md": "sha256:" + "0"*64},
             "hardened-by": {"tool": "test"}}
        if case["kind"] == "skill":
            m["skills"] = [case["value"]]
        else:
            m["capabilities"][case["kind"]] = [case["value"]]
        verdict(lambda: validate(m, "self"), case)
    passed["values"] = len(cases("values")) - len(skipped)
    for case in cases("paths", "forbidden"):
        require(target(case["path"]) == case["target"], str(case))
    passed["forbidden"] = len(cases("paths", "forbidden"))
    for case in cases("risk-classes"):
        require(risk(case) == case["class"], str(case))
    passed["risk-classes"] = len(cases("risk-classes"))
    return {"passed": passed, "skipped_public_suffix": skipped}


def compare(report):
    rows = load(report)
    paths = sorted(Path("registry").glob("*/*")) + sorted(Path("examples").glob("*"))
    require(len(rows) == len(paths) and {row["path"] for row in rows} == set(map(str, paths)),
            "expected one result for every registry directory and example")
    for row in rows:
        path = Path(row["path"])
        require(row["integrity"] == "verified", str(path))
        result = inspect(path)
        for key, value in result.items():
            require(row[key] == value, f"{path}: different {key}")
    return len(rows)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--compare", type=Path)
    args = cli.parse_args()
    result = vectors()
    if args.compare:
        result["matching_directories"] = compare(args.compare)
    print(json.dumps(result, indent=2))
