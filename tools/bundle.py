# SPDX-License-Identifier: Apache-2.0
"""Build a reproducible Hardened Skills draft archive with the standard library."""
import hashlib
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "dist"
SPEC = ROOT / "contract/0.6.0"
BUNDLE = "hardened-skills-0.6.0-draft.zip"


def bundle():
    files = [
        SPEC / "README.md",
        *SPEC.rglob("*.json"),
        SPEC / "conformance/README.md",
        ROOT / "examples/outline/SKILL.md",
        ROOT / "tools/check_reader.py",
        ROOT / "LICENSE",
        ROOT / "LICENSES/Apache-2.0.txt",
        ROOT / "LICENSES/CC-BY-4.0.txt",
    ]
    with zipfile.ZipFile(OUT / BUNDLE, "w") as archive:
        for path in sorted(files):
            name = path.relative_to(ROOT).as_posix()
            info = zipfile.ZipInfo(name)
            info.create_system = 3
            info.external_attr = 0o100644 << 16
            archive.writestr(info, path.read_bytes())
    checksum = hashlib.sha256((OUT / BUNDLE).read_bytes()).hexdigest()
    (OUT / "SHA256SUMS").write_text(f"{checksum}  {BUNDLE}\n", encoding="utf-8")


if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    bundle()
    print(OUT / BUNDLE)
