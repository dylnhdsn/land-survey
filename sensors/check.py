#!/usr/bin/env python3
"""Skippy-style monotonic ratchet sensors for land-survey (Rattle + Rust + GPUI).

Modelled after skippy's `lib/sensors/guard.ts`: every `sensors/held/*.json` file
records counts/entries that may only stay flat or shrink.

Usage:
    python sensors/check.py
    python sensors/check.py --json
    python sensors/check.py --lower
    python sensors/check.py --commit-range main..HEAD
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parent.parent
HELD_DIR = Path(__file__).resolve().parent / "held"

APPROVED_AXIOMS = {"Prim.Axiom.lem", "Prim.Axiom.ac"}

MATH_DAG_ORDER = {
    "core": 1,
    "geodesy": 2,
    "observations": 3,
    "adjust": 4,
    "cogo": 5,
    "gnss": 5,
    "imaging": 5,
    "engine": 6,
}

FILE_LINE_LIMIT = 300
NEW_RUST_CRATES = ("crates/math-bridge", "crates/presenter", "crates/docs", "ui")

HELD_FILES = (
    "rattle-unproved.json",
    "rattle-axioms.json",
    "rattle-holes.json",
    "layer-violations.json",
    "file-limits.json",
    "silent-errors.json",
)


def rel(path: Path, root: Path) -> str:
    return path.relative_to(root).as_posix()


def load_held(root: Path, name: str) -> dict[str, int]:
    path = root / "sensors" / "held" / name
    if not path.exists():
        return {}
    data = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(data, dict):
        return {}
    return {str(k): int(v) for k, v in data.items()}


def save_held(root: Path, name: str, data: dict[str, int]) -> None:
    path = root / "sensors" / "held" / name
    path.parent.mkdir(parents=True, exist_ok=True)
    ordered = dict(sorted(data.items()))
    path.write_text(json.dumps(ordered, indent=2) + "\n", encoding="utf-8", newline="\n")


def strip_line_comment(line: str, prefix: str = "//") -> str:
    in_str = False
    escaped = False
    for idx in range(len(line)):
        ch = line[idx]
        if escaped:
            escaped = False
            continue
        if ch == "\\" and in_str:
            escaped = True
            continue
        if ch == '"':
            in_str = not in_str
            continue
        if not in_str and line.startswith(prefix, idx):
            return line[:idx]
    return line


def scan_rattle_unproved(root: Path) -> dict[str, int]:
    findings: dict[str, int] = {}
    mr = root / "math-rattle"
    if not mr.exists():
        return findings
    for bazel in sorted(mr.rglob("BUILD.bazel")):
        text = bazel.read_text(encoding="utf-8")
        rpath = rel(bazel, root)
        for lineno, line in enumerate(text.splitlines(), 1):
            code = strip_line_comment(line, "#")
            if re.search(r"\bproved\s*=\s*False\b", code):
                key = f"{rpath}: proved=False"
                findings[key] = findings.get(key, 0) + 1
            if re.search(r"\bunproved\s*=", code):
                key = f"{rpath}: unproved"
                findings[key] = findings.get(key, 0) + 1
    return findings


def scan_rattle_axioms(root: Path) -> dict[str, int]:
    findings: dict[str, int] = {}
    mr = root / "math-rattle"
    if not mr.exists():
        return findings
    for bazel in sorted(mr.rglob("BUILD.bazel")):
        text = bazel.read_text(encoding="utf-8")
        rpath = rel(bazel, root)
        for match in re.finditer(r"axioms\s*=\s*\[([^\]]*)\]", text, re.DOTALL):
            items = re.findall(r'"([^"]+)"', match.group(1))
            for item in items:
                tag = "approved-axiom" if item in APPROVED_AXIOMS else "unapproved-axiom"
                key = f"{rpath}: {tag}:{item}"
                findings[key] = findings.get(key, 0) + 1
    for rt in sorted(mr.rglob("*.rt")):
        text = rt.read_text(encoding="utf-8")
        rpath = rel(rt, root)
        for line in text.splitlines():
            code = strip_line_comment(line, "//")
            if re.search(r'\bunsafe\s+extern\s+"C"', code) or re.search(r'\bextern\s+"C"', code):
                key = f"{rpath}: extern-c-ffi"
                findings[key] = findings.get(key, 0) + 1
    return findings


def scan_rattle_holes(root: Path) -> dict[str, int]:
    findings: dict[str, int] = {}
    mr = root / "math-rattle"
    if not mr.exists():
        return findings
    hole_words = re.compile(r"\b(admit|sorry|TODO|FIXME)\b")
    for path in sorted(list(mr.rglob("*.antt")) + list(mr.rglob("*.rt"))):
        text = path.read_text(encoding="utf-8")
        rpath = rel(path, root)
        is_antt = path.suffix == ".antt"
        comment_prefix = "--" if is_antt else "//"
        lines = text.splitlines()
        for idx, line in enumerate(lines):
            code = strip_line_comment(line, comment_prefix)
            if hole_words.search(line):
                key = f"{rpath}: proof-hole-marker"
                findings[key] = findings.get(key, 0) + 1
            if is_antt and re.search(r"(^|[\s(=:{])\?([\s),;}\]]|$)", code):
                key = f"{rpath}: antt-hole-question"
                findings[key] = findings.get(key, 0) + 1
        if path.suffix == ".rt":
            for idx, line in enumerate(lines):
                code = strip_line_comment(line, "//").strip()
                m = re.match(r"^pub\s+(?:async\s+|const\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)\b", code)
                if not m:
                    continue
                fn_name = m.group(1)
                sig_chunk = " ".join(lines[idx : min(idx + 12, len(lines))])
                header = sig_chunk.split("{", 1)[0]
                if "ensures" not in header and "requires" not in header:
                    # Also allow `ensures {` right after `)` across lines.
                    if not re.search(r"\bensures\s*\{", sig_chunk[:400]):
                        key = f"{rpath}: {fn_name}: missing-ensures"
                        findings[key] = findings.get(key, 0) + 1
    return findings


def scan_layer_violations(root: Path) -> dict[str, int]:
    findings: dict[str, int] = {}

    # 1. math-rattle crate DAG order
    mr_crates = root / "math-rattle" / "crates"
    if mr_crates.exists():
        for bazel in sorted(mr_crates.glob("*/BUILD.bazel")):
            crate = bazel.parent.name
            rank = MATH_DAG_ORDER.get(crate)
            if rank is None:
                continue
            text = bazel.read_text(encoding="utf-8")
            for dep in re.findall(r"//crates/([A-Za-z0-9_-]+)", text):
                if dep == crate:
                    continue
                dep_rank = MATH_DAG_ORDER.get(dep)
                if dep_rank is None:
                    continue
                if dep_rank >= rank:
                    key = f"math-rattle/crates/{crate}/BUILD.bazel: bad-dep->{dep}"
                    findings[key] = findings.get(key, 0) + 1

    # 2. crates/presenter must never touch gpui, rusqlite, ureq, or std::net
    presenter = root / "crates" / "presenter"
    if presenter.exists():
        forbidden = (
            "gpui",
            "rusqlite",
            "ureq",
            "std::net",
            "TcpStream",
            "UdpSocket",
            "SystemTime",
        )
        cargo = presenter / "Cargo.toml"
        if cargo.exists():
            ctext = cargo.read_text(encoding="utf-8")
            for pkg in ("gpui", "rusqlite", "ureq"):
                if re.search(rf"^\s*{pkg}\s*=", ctext, re.MULTILINE):
                    key = f"crates/presenter/Cargo.toml: forbidden-dep:{pkg}"
                    findings[key] = findings.get(key, 0) + 1
        for rs in sorted(presenter.rglob("*.rs")):
            if "tests" in rs.relative_to(presenter).parts:
                continue
            rpath = rel(rs, root)
            for line in rs.read_text(encoding="utf-8").splitlines():
                code = strip_line_comment(line, "//")
                for token in forbidden:
                    if token in code:
                        key = f"{rpath}: forbidden:{token}"
                        findings[key] = findings.get(key, 0) + 1

    # 3. ui/ must never import rusqlite or math crates directly
    ui_dir = root / "ui"
    if ui_dir.exists():
        ui_cargo = ui_dir / "Cargo.toml"
        forbidden_pkgs = (
            "rusqlite",
            "ureq",
            "landsurvey-geodesy",
            "landsurvey-observations",
            "landsurvey-adjust",
            "landsurvey-cogo",
            "landsurvey-gnss",
            "landsurvey-imaging",
            "landsurvey-formats",
            "landsurvey-fetch",
        )
        if ui_cargo.exists():
            utext = ui_cargo.read_text(encoding="utf-8")
            for pkg in forbidden_pkgs:
                if re.search(rf"^\s*{re.escape(pkg)}\s*=", utext, re.MULTILINE):
                    key = f"ui/Cargo.toml: forbidden-dep:{pkg}"
                    findings[key] = findings.get(key, 0) + 1
        for rs in sorted((ui_dir / "src").rglob("*.rs")) if (ui_dir / "src").exists() else []:
            rpath = rel(rs, root)
            for line in rs.read_text(encoding="utf-8").splitlines():
                code = strip_line_comment(line, "//")
                for tok in ("rusqlite::", "landsurvey_data::sqlite", "landsurvey_adjust::", "landsurvey_geodesy::", "landsurvey_gnss::", "landsurvey_cogo::", "landsurvey_observations::"):
                    if tok in code:
                        key = f"{rpath}: forbidden:{tok}"
                        findings[key] = findings.get(key, 0) + 1

    # 4. Ensure root Cargo.toml excludes ui/
    root_cargo = root / "Cargo.toml"
    if ui_dir.exists() and root_cargo.exists():
        rc = root_cargo.read_text(encoding="utf-8")
        if not re.search(r'exclude\s*=\s*\[[^\]]*"ui"[^\]]*\]', rc):
            findings["Cargo.toml: ui-not-excluded"] = 1

    return findings


def scan_file_limits(root: Path) -> dict[str, int]:
    findings: dict[str, int] = {}
    targets: list[Path] = []
    for base in NEW_RUST_CRATES:
        src = root / base / "src"
        if src.exists():
            targets.extend(sorted(src.rglob("*.rs")))
    mr_crates = root / "math-rattle" / "crates"
    if mr_crates.exists():
        targets.extend(sorted(mr_crates.glob("*/src/*.rt")))
    for path in targets:
        rpath = rel(path, root)
        lines = path.read_text(encoding="utf-8").splitlines()
        if len(lines) > FILE_LINE_LIMIT:
            findings[f"{rpath}: over-{FILE_LINE_LIMIT}-lines"] = 1
    return findings


def scan_silent_errors(root: Path) -> dict[str, int]:
    findings: dict[str, int] = {}
    for base in NEW_RUST_CRATES:
        src = root / base / "src"
        if not src.exists():
            continue
        for rs in sorted(src.rglob("*.rs")):
            rpath = rel(rs, root)
            lines = rs.read_text(encoding="utf-8").splitlines()
            for idx, line in enumerate(lines):
                if "silent:" in line:
                    continue
                code = strip_line_comment(line, "//")
                if re.search(r"\blet\s+_\s*=", code):
                    prev = lines[idx - 1] if idx > 0 else ""
                    if "silent:" not in prev:
                        key = f"{rpath}: let-underscore-discard"
                        findings[key] = findings.get(key, 0) + 1
                if re.search(r"\.unwrap_or_default\(\)|\.ok\(\)\s*;", code):
                    prev = lines[idx - 1] if idx > 0 else ""
                    if "silent:" not in prev:
                        key = f"{rpath}: swallowed-error"
                        findings[key] = findings.get(key, 0) + 1
    return findings


SCANNERS = {
    "rattle-unproved.json": scan_rattle_unproved,
    "rattle-axioms.json": scan_rattle_axioms,
    "rattle-holes.json": scan_rattle_holes,
    "layer-violations.json": scan_layer_violations,
    "file-limits.json": scan_file_limits,
    "silent-errors.json": scan_silent_errors,
}


def compare_ratchet(
    name: str,
    current: dict[str, int],
    held: dict[str, int],
) -> tuple[list[str], list[str]]:
    faults: list[str] = []
    improvements: list[str] = []
    for key, count in sorted(current.items()):
        allowed = held.get(key, 0)
        if name == "rattle-axioms.json" and ": unapproved-axiom:" in key and count > 0:
            faults.append(f"[{name}] unapproved axiom ({count}): {key}")
            continue
        if count > allowed:
            faults.append(f"[{name}] {key}: {allowed} held -> {count} now")
    for key, allowed in sorted(held.items()):
        count = current.get(key, 0)
        if count < allowed:
            improvements.append(f"[{name}] {key}: {allowed} held -> {count} now")
    return faults, improvements


def check_commit_range(root: Path, spec: str) -> list[str]:
    if ".." not in spec:
        return [f"invalid commit range: {spec}"]
    base, head = spec.split("..", 1)
    faults: list[str] = []
    for name in HELD_FILES:
        b = subprocess.run(
            ["git", "-C", str(root), "show", f"{base}:sensors/held/{name}"],
            capture_output=True,
            text=True,
        )
        h = subprocess.run(
            ["git", "-C", str(root), "show", f"{head}:sensors/held/{name}"],
            capture_output=True,
            text=True,
        )
        if b.returncode != 0:
            continue
        if h.returncode != 0:
            faults.append(f"[{name}] held ratchet file was deleted between {base} and {head}")
            continue
        b_data = json.loads(b.stdout)
        h_data = json.loads(h.stdout)
        for key, after in sorted(h_data.items()):
            before = int(b_data.get(key, 0))
            if int(after) > before:
                faults.append(f"[{name}] ratchet grew for {key}: {before} -> {after}")
    return faults


def run_all(root: Path = REPO_ROOT) -> dict[str, Any]:
    report: dict[str, Any] = {"sensors": {}, "faults": [], "improvements": []}
    for name, scanner in SCANNERS.items():
        current = scanner(root)
        held = load_held(root, name)
        faults, improvements = compare_ratchet(name, current, held)
        report["sensors"][name] = {
            "current": dict(sorted(current.items())),
            "held": dict(sorted(held.items())),
            "current_total": sum(current.values()),
            "held_total": sum(held.values()),
        }
        report["faults"].extend(faults)
        report["improvements"].extend(improvements)
    return report


def lower_all(root: Path = REPO_ROOT) -> dict[str, dict[str, int]]:
    updated: dict[str, dict[str, int]] = {}
    for name, scanner in SCANNERS.items():
        current = scanner(root)
        held = load_held(root, name)
        new_held: dict[str, int] = {}
        for key, allowed in held.items():
            val = min(allowed, current.get(key, 0))
            if val > 0:
                new_held[key] = val
        save_held(root, name, new_held)
        updated[name] = new_held
    return updated


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Run land-survey ratchet sensors.")
    parser.add_argument("--json", action="store_true", help="Output JSON report")
    parser.add_argument("--lower", action="store_true", help="Lower held ratchet files")
    parser.add_argument("--commit-range", help="Verify held files did not grow across base..head")
    parser.add_argument("--root", type=Path, default=REPO_ROOT, help="Repository root")
    args = parser.parse_args(argv)

    if args.commit_range:
        range_faults = check_commit_range(args.root, args.commit_range)
        if args.json:
            print(json.dumps({"faults": range_faults}, indent=2))
        else:
            for f in range_faults:
                print(f"FAULT: {f}")
            print(f"commit-range {args.commit_range}: {len(range_faults)} fault(s)")
        return 1 if range_faults else 0

    if args.lower:
        lower_all(args.root)

    report = run_all(args.root)
    if args.json:
        print(json.dumps(report, indent=2))
    else:
        for name, info in report["sensors"].items():
            print(f"{name}: {info['current_total']} found, {info['held_total']} held")
        for imp in report["improvements"]:
            print(f"IMPROVED: {imp} (run: python sensors/check.py --lower)")
        for fault in report["faults"]:
            print(f"FAULT: {fault}")
        print(f"total faults: {len(report['faults'])}")
    return 1 if report["faults"] else 0


if __name__ == "__main__":
    sys.exit(main())
