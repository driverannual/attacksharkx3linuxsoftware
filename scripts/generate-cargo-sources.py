#!/usr/bin/env python3
"""Generate Flathub-compatible offline cargo-sources.json directly from Cargo.lock.

Uses only Python 3.11+ standard library (`tomllib`, `json`) with zero external
dependencies. Re-run whenever Cargo.lock changes before submitting to Flathub.
"""

from __future__ import annotations

import json
import pathlib
import sys
import tomllib


def main() -> int:
    root = pathlib.Path(__file__).resolve().parent.parent
    lock_path = root / "Cargo.lock"
    out_path = root / "packaging" / "flatpak" / "cargo-sources.json"

    if not lock_path.is_file():
        print(f"error: {lock_path} not found", file=sys.stderr)
        return 1

    with lock_path.open("rb") as f:
        lock = tomllib.load(f)

    cargo_config = (
        '[source.crates-io]\n'
        'replace-with = "vendored-sources"\n'
        '\n'
        '[source.vendored-sources]\n'
        'directory = "cargo/vendor"\n'
    )

    sources: list[dict] = [
        {
            "type": "inline",
            "contents": cargo_config,
            "dest": ".cargo",
            "dest-filename": "config.toml",
        }
    ]

    crate_count = 0
    for pkg in lock.get("package", []):
        source = pkg.get("source", "")
        if not source.startswith("registry+"):
            # Skip local workspace crates (x3-core, x3-cli, x3-gui)
            continue

        name = pkg["name"]
        version = pkg["version"]
        checksum = pkg.get("checksum")
        if not checksum:
            print(f"warning: skipping {name} {version} (no checksum)", file=sys.stderr)
            continue

        dest = f"cargo/vendor/{name}-{version}"
        sources.append(
            {
                "type": "archive",
                "archive-type": "tar-gzip",
                "url": f"https://static.crates.io/crates/{name}/{name}-{version}.crate",
                "sha256": checksum,
                "dest": dest,
            }
        )
        sources.append(
            {
                "type": "inline",
                "contents": json.dumps({"package": checksum, "files": {}}),
                "dest": dest,
                "dest-filename": ".cargo-checksum.json",
            }
        )
        crate_count += 1

    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(sources, indent=2) + "\n", encoding="utf-8")
    print(f"Generated {out_path} ({crate_count} crates, {len(sources)} source entries)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
