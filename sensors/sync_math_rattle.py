#!/usr/bin/env python3
"""Deterministic LF-preserving sync between repo math-rattle/ and WSL2 ext4 mirror."""

from __future__ import annotations

import argparse
import shutil
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
SRC_DEFAULT = REPO_ROOT / "math-rattle"
SKIP_NAMES = {"bazel-bin", "bazel-out", "bazel-testlogs", "bazel-land-survey-math", ".git", ".antt-cache"}


def sync_dir(src: Path, dst: Path) -> int:
    if not src.exists():
        raise FileNotFoundError(f"source does not exist: {src}")
    dst.mkdir(parents=True, exist_ok=True)
    copied = 0
    for item in sorted(src.rglob("*")):
        rel = item.relative_to(src)
        if any(part in SKIP_NAMES for part in rel.parts):
            continue
        target = dst / rel
        if item.is_dir():
            target.mkdir(parents=True, exist_ok=True)
            continue
        raw = item.read_bytes()
        if item.suffix in {".rt", ".antt", ".bazel", ".bzl", ".md", ".py", ".sh"} or item.name in {
            "MODULE.bazel",
            ".bazelrc",
            ".bazelversion",
        }:
            raw = raw.replace(b"\r\n", b"\n")
        if target.exists() and target.read_bytes() == raw:
            continue
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(raw)
        copied += 1
    # Remove stale files in dst that are no longer in src.
    for existing in sorted(dst.rglob("*"), reverse=True):
        rel = existing.relative_to(dst)
        if any(part in SKIP_NAMES for part in rel.parts):
            continue
        if not (src / rel).exists():
            if existing.is_file():
                existing.unlink()
            elif existing.is_dir():
                shutil.rmtree(existing, ignore_errors=True)
    return copied


def main() -> int:
    parser = argparse.ArgumentParser(description="Sync math-rattle with LF line endings.")
    parser.add_argument("--src", type=Path, default=SRC_DEFAULT)
    parser.add_argument("--dst", type=Path, required=True)
    args = parser.parse_args()
    count = sync_dir(args.src, args.dst)
    print(f"synced {count} updated file(s): {args.src} -> {args.dst}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
