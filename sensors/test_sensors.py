#!/usr/bin/env python3
"""Unit tests for sensors/check.py ratchet logic and detectors."""

from __future__ import annotations

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check  # noqa: E402


class SensorTests(unittest.TestCase):
    def _make_root(self) -> tuple[tempfile.TemporaryDirectory[str], Path]:
        td = tempfile.TemporaryDirectory()
        root = Path(td.name)
        held = root / "sensors" / "held"
        held.mkdir(parents=True)
        for name in check.HELD_FILES:
            (held / name).write_text("{}\n", encoding="utf-8")
        return td, root

    def test_clean_repo_passes(self) -> None:
        td, root = self._make_root()
        with td:
            rep = check.run_all(root)
            self.assertEqual(rep["faults"], [])

    def test_detects_unproved_and_axioms_and_holes(self) -> None:
        td, root = self._make_root()
        with td:
            core = root / "math-rattle" / "crates" / "core"
            (core / "src").mkdir(parents=True)
            (core / "proofs").mkdir(parents=True)
            (core / "BUILD.bazel").write_text(
                'rattle_library(name="core", proved = False, axioms = ["Prim.Axiom.lem", "Bad.Axiom"])\n',
                encoding="utf-8",
            )
            (core / "src" / "lib.rt").write_text(
                'unsafe extern "C" fn nope() {}\npub fn bare(x: f64) -> f64 { x }\n',
                encoding="utf-8",
            )
            (core / "proofs" / "Lib.antt").write_text("thm : ? \n", encoding="utf-8")
            rep = check.run_all(root)
            joined = "\n".join(rep["faults"])
            self.assertIn("proved=False", joined)
            self.assertIn("unapproved-axiom:Bad.Axiom", joined)
            self.assertIn("extern-c-ffi", joined)
            self.assertIn("antt-hole-question", joined)
            self.assertIn("missing-ensures", joined)

    def test_detects_layer_violations(self) -> None:
        td, root = self._make_root()
        with td:
            geo = root / "math-rattle" / "crates" / "geodesy"
            geo.mkdir(parents=True)
            (geo / "BUILD.bazel").write_text('deps = ["//crates/adjust"]\n', encoding="utf-8")
            pres = root / "crates" / "presenter" / "src"
            pres.mkdir(parents=True)
            (root / "crates" / "presenter" / "Cargo.toml").write_text(
                '[dependencies]\ngpui = "0.3.0"\n', encoding="utf-8"
            )
            (pres / "lib.rs").write_text("use rusqlite::Connection;\n", encoding="utf-8")
            rep = check.run_all(root)
            joined = "\n".join(rep["faults"])
            self.assertIn("bad-dep->adjust", joined)
            self.assertIn("forbidden-dep:gpui", joined)
            self.assertIn("forbidden:rusqlite", joined)

    def test_detects_file_limits_and_silent_errors(self) -> None:
        td, root = self._make_root()
        with td:
            src = root / "crates" / "presenter" / "src"
            src.mkdir(parents=True)
            (src / "big.rs").write_text("fn a() {}\n" * 305, encoding="utf-8")
            (src / "quiet.rs").write_text(
                "fn f() {\n  let _ = do_work();\n  let _ = ok_work(); // silent: benign drop\n}\n",
                encoding="utf-8",
            )
            rep = check.run_all(root)
            joined = "\n".join(rep["faults"])
            self.assertIn("over-300-lines", joined)
            self.assertIn("quiet.rs: let-underscore-discard", joined)
            # Only the unjustified one should count.
            self.assertEqual(
                rep["sensors"]["silent-errors.json"]["current"]["crates/presenter/src/quiet.rs: let-underscore-discard"],
                1,
            )

    def test_ratchet_lower_shrinks_only(self) -> None:
        td, root = self._make_root()
        with td:
            held_path = root / "sensors" / "held" / "rattle-holes.json"
            held_path.write_text(json.dumps({"a.antt: proof-hole-marker": 3}), encoding="utf-8")
            rep = check.run_all(root)
            self.assertTrue(rep["improvements"])
            check.lower_all(root)
            self.assertEqual(json.loads(held_path.read_text(encoding="utf-8")), {})


if __name__ == "__main__":
    unittest.main()
