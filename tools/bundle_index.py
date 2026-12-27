#!/usr/bin/env python3
"""Write or verify/update a prebuilt resource bundle index JSON (e.g. 26.4.1.json)."""

import argparse
import hashlib
import json
import pathlib
import sys


def sha256_file(path: pathlib.Path) -> tuple[str, int]:
    h = hashlib.sha256()
    size = 0
    with path.open("rb") as f:
        while True:
            chunk = f.read(1024 * 1024)
            if not chunk:
                break
            h.update(chunk)
            size += len(chunk)
    return h.hexdigest(), size


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--version", required=True)
    ap.add_argument("--archive", required=True, type=pathlib.Path)
    ap.add_argument("--index", required=True, type=pathlib.Path)
    ap.add_argument("--url", required=True)
    ap.add_argument(
        "--check",
        action="store_true",
        help="Re-hash existing archive and rewrite index if it drifted",
    )
    args = ap.parse_args()

    if not args.archive.is_file():
        print(f"error: missing archive {args.archive}", file=sys.stderr)
        return 1

    sha256, size = sha256_file(args.archive)
    expected = {
        "version": args.version,
        "url": args.url,
        "sha256": sha256,
        "size": size,
    }

    if args.check and args.index.is_file():
        try:
            current = json.loads(args.index.read_text(encoding="utf-8"))
        except Exception:
            current = None
        if current == expected:
            print(f"{args.index} is up to date ({sha256}, {size} bytes)")
            return 0
        print(f"{args.index} drifted; rewriting ({sha256}, {size} bytes)")

    args.index.parent.mkdir(parents=True, exist_ok=True)
    args.index.write_text(json.dumps(expected) + "\n", encoding="utf-8")
    print(f"Wrote {args.index} ({sha256}, {size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
