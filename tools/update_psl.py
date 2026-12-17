# SPDX-License-Identifier: Apache-2.0
"""Build the offline wildcard index from the official Public Suffix List."""
import re
import sys
from pathlib import Path
from urllib.request import urlopen

import idna

URL = "https://publicsuffix.org/list/public_suffix_list.dat"
OUTPUT = Path(__file__).resolve().parents[1] / "implementations/public_suffix_list.dat"


def build(source):
    version = re.search(r"^// VERSION: ([0-9_-]+UTC)$", source, re.M)
    commit = re.search(r"^// COMMIT: ([0-9a-f]{40})$", source, re.M)
    if not version or not commit:
        raise ValueError("Missing PSL version or commit")
    rules = set()
    for section in ("ICANN", "PRIVATE"):
        start = source.index(f"// ===BEGIN {section} DOMAINS===")
        end = source.index(f"// ===END {section} DOMAINS===", start)
        for line in source[start:end].splitlines():
            if not line or line.startswith("//"):
                continue
            prefix = "!" if line.startswith("!") else "*." if line.startswith("*.") else ""
            base = idna.encode(line[len(prefix):]).decode("ascii").lower()
            if base.endswith("."):
                raise ValueError("Unexpected trailing dot")
            rules.add(prefix + base)
            # A grant above any rule would include a public suffix. An exception
            # exempts its own name only, not the ancestors of that name.
            if prefix == "*.":
                rules.add(base)
            while "." in base:
                base = base.partition(".")[2]
                rules.add(base)
    if len(rules) < 10000 or not {"co.uk", "github.io", "*.ck", "!www.ck"} <= rules:
        raise ValueError("Incomplete Public Suffix List")
    notice = source.split("\n\n", 1)[0]
    if "Mozilla Public" not in notice or not all(s.startswith("//") for s in notice.splitlines()):
        raise ValueError("Missing MPL notice")
    return "\n".join([notice, f"// Source: {URL}", version[0], commit[0],
                      "// Modified by tools/update_psl.py: ASCII rules with ancestors.",
                      *sorted(rules), ""])


if __name__ == "__main__":
    if len(sys.argv) == 2:
        data = Path(sys.argv[1]).read_bytes()
    else:
        with urlopen(URL, timeout=30) as response:
            data = response.read(2_000_000)
    snapshot = build(data.decode("utf-8"))
    OUTPUT.write_bytes(snapshot.encode("ascii"))
