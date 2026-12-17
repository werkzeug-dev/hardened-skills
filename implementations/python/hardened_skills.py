# SPDX-License-Identifier: Apache-2.0
"""Independent, read-only Hardened Skills 0.6.0 checker. No execution or publisher verification."""
import argparse
import fnmatch
import hashlib
import json
import re
import stat
import unicodedata
from pathlib import Path
from urllib.parse import urlsplit

import yaml
from jsonschema import Draft202012Validator

SPEC = Path(__file__).resolve().parents[2] / "contract/0.6.0"
SUITE = SPEC / "conformance"


def load(path):
    return json.loads(path.read_text(encoding="utf-8"))


SCHEMA = Draft202012Validator(load(SPEC / "hardened-skill.schema.json"))
TARGETS = load(SUITE / "lists/forbidden.json")
PORTS = {p for group in load(SUITE / "lists/local-ports.json").values()
         if isinstance(group, list) for p in group}
PROGRAMS = {item["argv"][0] for item in load(SUITE / "lists/command-capabilities.json")["entries"]}


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def parse(text, strict=True):
    """Compose without implicit YAML 1.1 scalar conversion."""
    require(not re.search(r"[\r\x85\u2028\u2029]", text), "non-LF separator")
    for token in yaml.scan(text, Loader=yaml.BaseLoader):
        require(not isinstance(token, (yaml.AnchorToken, yaml.AliasToken, yaml.TagToken,
                                       yaml.DirectiveToken)), "unsupported YAML token")

    def read(node, quoted):
        if isinstance(node, yaml.MappingNode):
            obj = {}
            for key, value in node.value:
                require(isinstance(key, yaml.ScalarNode) and key.value not in obj
                        and key.value != "<<", "invalid or duplicate key")
                obj[key.value] = read(value, quoted or key.value == "hardened")
            return obj
        if isinstance(node, yaml.SequenceNode):
            return [read(item, quoted) for item in node.value]
        require(isinstance(node, yaml.ScalarNode), "missing value")
        if node.style in ("'", '"'):
            return node.value
        if node.value in ("true", "false"):
            return node.value == "true"
        if re.fullmatch(r"-?(0|[1-9][0-9]*)", node.value):
            return int(node.value)
        require(not quoted and node.value, "unquoted manifest string")
        return node.value

    return read(yaml.compose(text, Loader=yaml.BaseLoader), strict)


def target(path):
    root, *parts = unicodedata.normalize("NFC", path).casefold().split("/")
    readonly = False
    for i in range(len(parts)):
        home = root == "$user_home" and i == 0

        def matches(group):
            for category, entries in TARGETS[group].items():
                if category in TARGETS["home_only"] and not home:
                    continue
                for entry in entries:
                    pattern = entry.casefold().split("/")
                    if len(pattern) <= len(parts) - i and all(
                        fnmatch.fnmatchcase(parts[i + j], word) for j, word in enumerate(pattern)
                    ):
                        return True
            return False

        if not home and matches("read_only"):
            readonly = True
        elif matches("hidden"):
            return "hidden"
    return "read-only" if readonly else None


INDEX = Path(__file__).resolve().parents[1] / "public_suffix_list.dat"
SUFFIXES = frozenset(
    line for line in INDEX.read_text(encoding="ascii").splitlines() if not line.startswith("//")
)


def blocked_wildcard(host):
    if not host.startswith("*."):
        return False
    base = host[2:].partition(":")[0]
    parent = base.partition(".")[2]
    return base in SUFFIXES or ("*." + parent in SUFFIXES and "!" + base not in SUFFIXES)


def validate(m, name):
    error = next(SCHEMA.iter_errors(m), None)
    if error:
        raise ValueError(f"schema {error.json_path}: {error.message}")
    caps = m["capabilities"]
    require(all(unicodedata.is_normalized("NFC", p) for p in m["files"]), "non-NFC name")
    require(len({p.casefold() for p in m["files"]}) == len(m["files"]), "file collision")
    require(all(s.split("@")[0] != name for s in m.get("skills", [])), "self reference")
    for host in caps.get("network", []):
        # Python's regex end anchor also matches before a final newline.
        require("\n" not in host, "network: newline in host")
        require(not blocked_wildcard(host), f"network: {host}: wildcard on or above a public suffix")
    for grant in ("read", "write"):
        for path in caps.get(grant, []):
            kind = target(path)
            require(kind is None or (grant == "read" and kind == "read-only"), "forbidden target")
    for tool in caps.get("tools", []):
        require(tool.split()[0] not in PROGRAMS, "reserved command")
    for service in caps.get("services", {}).values():
        via = service.get("via", {})
        require("cli" not in via and "env" not in service, "no vendor profile")
        hosts = via.get("http", [])
        for host in hosts + [urlsplit(via.get("mcp", "")).netloc.lower().split("@")[-1]]:
            if host.startswith("localhost:"):
                require(int(host.split(":")[1]) not in PORTS, "restricted local port")
        names = set()
        for cred in service.get("credentials", []):
            require(cred["name"] not in names, "duplicate credential")
            names.add(cred["name"])
            require("host" not in cred or cred["host"] in hosts, "credential outside route")


def risk(m):
    caps = m["capabilities"]
    run = set(caps.get("run", []))
    services = caps.get("services", {})
    if ("push" in caps.get("git", []) or "agents" in run or "session" in caps.get("browser", [])
            or any(set(s["access"]) - {"read"} for s in services.values())):
        return "outward"
    if run & {"install", "project-code", "scripts"} or caps.get("tools") or m.get("activation") == "session":
        return "exec"
    if any(caps.get(k) for k in ("services", "network", "browser", "provider")):
        return "network"
    return "local-write" if caps.get("write") or "local" in caps.get("git", []) else "read-only"


def digest(data):
    return "sha256:" + hashlib.sha256(data).hexdigest()


def unpack(data):
    text = data.decode("utf-8")
    require(text.startswith("---\n"), "opening delimiter")
    end = re.search(r"(?m)^---$", text[4:])
    require(end, "closing delimiter")
    header = text[4:4 + end.start()]
    starts = list(re.finditer(r"(?m)^hardened:", header))
    require(len(starts) == 1, "expected one hardened key")
    offset = starts[0].start()
    block = header[offset:]
    require(not re.search(r"(?m)^[^ \t#\n]", block.split("\n", 1)[-1]), "manifest must be last")
    fm = parse(header, False)
    require(isinstance(fm, dict) and set(fm) <= {"name", "description", "license", "metadata",
            "compatibility", "disable-model-invocation", "hardened"}, "unexpected frontmatter")
    require(fm.get("disable-model-invocation", True) is True, "activation flag")
    require(isinstance(fm.get("name"), str) and re.fullmatch("[a-z0-9-]{1,64}", fm["name"])
            and isinstance(fm.get("description"), str) and fm["description"].strip(), "name or description")
    require(parse(block) == {"hardened": fm["hardened"]}, "ambiguous manifest")
    validate(fm["hardened"], fm["name"])
    return fm["hardened"], digest(block.encode()), (text[:4 + offset] + text[4 + end.start():]).encode()


def inspect(root):
    files = {}

    def visit(directory):
        for item in directory.iterdir():
            rel = item.relative_to(root).as_posix()
            if rel in (".git", "hardened.sigstore.json"):
                continue
            info = item.lstat()
            if stat.S_ISDIR(info.st_mode):
                visit(item)
            else:
                require(stat.S_ISREG(info.st_mode) and info.st_nlink == 1, "link or special file")
                files[rel] = item

    visit(root)
    require("SKILL.md" in files, "missing SKILL.md")
    m, identity, raw = unpack(files["SKILL.md"].read_bytes())
    require(files.keys() == m["files"].keys(), "missing or extra file")
    for rel, item in files.items():
        data = raw if rel == "SKILL.md" else item.read_bytes()
        require(digest(data) == m["files"][rel], f"digest mismatch for {rel}")
    return {"manifest_digest": identity, "risk": risk(m), "context": m.get("context", "isolated")}


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("paths", type=Path, nargs="+")
    rows = []
    for path in cli.parse_args().paths:
        try:
            rows.append({"path": str(path), **inspect(path)})
        except (ValueError, OSError, yaml.YAMLError, RecursionError) as error:
            rows.append({"path": str(path), "error": str(error)})
    print(json.dumps(rows, indent=2))
    raise SystemExit(any("error" in row for row in rows))
