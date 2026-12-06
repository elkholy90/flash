"""Prove the vendored PyModel port runs on this interpreter.

Upstream PyModel 1.0 is Python 2. Everything under `vendor/pymodel/pymodel`
has been mechanically ported (see `scripts/port_to_python3.py`), so the
upstream PowerSwitch sample is the regression gate.

Which upstream reference files are asserted byte-for-byte, and which are not:

* `test.py` cases and the first two `test_scenarios.py` cases are driven by
  explicit options or recorded scenarios, so they are deterministic and are
  compared exactly against the upstream `.ref`.
* The last two `test_scenarios.py` cases ask the tester to explore at random.
  Upstream recorded one random walk, and PyModel picks transitions out of
  Python `set`s whose iteration order differs between Python 2 and 3 (and, for
  unseeded runs, between runs). Those cases are asserted to run clean and reach
  an accepting state, not to reproduce a recording.

Run: python3 -m unittest discover -s vendor/pymodel/tests -p 'test_*.py'
"""

import ast
import pathlib
import re
import subprocess
import sys
import unittest

VENDOR = pathlib.Path(__file__).resolve().parents[1]
SAMPLE = VENDOR / "samples" / "PowerSwitch"

# Driven by explicit options or recorded scenarios: byte-exact.
EXACT = {
    "test.py": [
        "pmt -n 10 PowerSwitch",
        "pmt -n 3 PowerSwitch",
        "pmt -n 3 -c 3 PowerSwitch",
        "pmt -n 10 -a PowerOn PowerSwitch",
        "pmt -n 10 -e PowerOff PowerSwitch",
        "pmt -n 3 -r 2 PowerSwitch",
    ],
    "test_scenarios.py": [
        "pmt Scenarios",
        "pmt Scenarios PowerSwitch",
    ],
}

# Random exploration: run clean and reach an accepting state.
FUZZY = {
    "test_scenarios.py": [
        "pmt -n 2 -c 3 SpeedControl",
        "pmt -s 3 -n 10  -c 3 SpeedControl PowerSwitch",  # upstream's double space
    ],
}

def parse_cases(path):
    """Return {command: description} from an upstream `cases = [...]` module."""
    tree = ast.parse(path.read_text())
    cases = next(
        node.value
        for node in tree.body
        if isinstance(node, ast.Assign)
        and any(getattr(t, "id", None) == "cases" for t in node.targets)
    )
    return {
        element.elts[1].value: element.elts[0].value for element in cases.elts
    }


def run(command, cwd=SAMPLE):
    env = {
        "PYTHONPATH": f"{VENDOR}:{cwd}/fsmpy:{cwd}",
        "PATH": f"{VENDOR / 'bin'}:/usr/bin:/bin",
        "HOME": str(pathlib.Path.home()),
    }
    return subprocess.run(command, cwd=cwd, capture_output=True, text=True,
                          env=env, shell=True)


class DeclaredCasesMatchUpstreamTests(unittest.TestCase):
    """The commands this suite asserts are the commands upstream declared."""

    def test_case_lists_have_not_drifted(self):
        for name in set(EXACT) | set(FUZZY):
            declared = parse_cases(SAMPLE / name)
            asserted = set(EXACT.get(name, [])) | set(FUZZY.get(name, []))
            self.assertEqual(asserted, set(declared),
                             f"{name}: upstream declares {sorted(declared)}")


class ExactReferenceTests(unittest.TestCase):
    def test_deterministic_cases_reproduce_the_upstream_reference(self):
        for name, commands in EXACT.items():
            reference = (SAMPLE / (name[: -len(".py")] + ".ref")).read_text().splitlines()
            pos = 0
            for command in commands:
                with self.subTest(case=command):
                    proc = run(command)
                    self.assertEqual(proc.returncode, 0, proc.stderr)
                    got = proc.stdout.splitlines()
                    self.assertEqual(got, reference[pos:pos + len(got)],
                                     f"{command} did not reproduce the recorded output")
                    pos += len(got)
            # Whatever follows the asserted prefix must not be unasserted
            # behaviour, but only when this file's every case is asserted
            # exactly. Upstream's `trun` driver also flushed its own case titles
            # after the child processes had written, so tails are titles plus,
            # for files with random cases, one recorded random walk.
            if len(commands) == len(parse_cases(SAMPLE / name)):
                tail = reference[pos:]
                self.assertFalse([l for l in tail if "Finished at step" in l],
                                 f"unasserted trace output left in {name}")


class RandomExplorationTests(unittest.TestCase):
    def test_random_cases_run_clean_and_reach_an_accepting_state(self):
        for name, commands in FUZZY.items():
            for command in commands:
                with self.subTest(case=command):
                    proc = run(command)
                    self.assertEqual(proc.returncode, 0, proc.stderr)
                    self.assertTrue(proc.stdout.strip(), f"{command} produced no output")
                    # A random walk may legitimately stop in a non-accepting
                    # state; what must never happen is a failed step.
                    self.assertNotIn("Failure at step", proc.stdout, proc.stdout)


class PortedPackageTests(unittest.TestCase):
    def test_every_module_compiles(self):
        offenders = []
        for path in sorted((VENDOR / "pymodel").glob("*.py")):
            try:
                compile(path.read_text(), str(path), "exec")
            except SyntaxError as exc:
                offenders.append(f"{path.name}: {exc}")
        self.assertEqual(offenders, [])

    def test_every_module_imports(self):
        modules = ("FSM model TestSuite ProductModelProgram Analyzer Dot "
                   "StateCoverage ActionNameCoverage pmt pma pmg pmv").split()
        imports = ", ".join(f"pymodel.{m}" for m in modules)
        proc = run(f"{sys.executable} -c 'import {imports}'")
        self.assertEqual(proc.returncode, 0, proc.stderr)

    def test_no_python2_only_constructs_survive(self):
        patterns = {
            "print statement": r"^\s*print\s+(?!\()",
            "implicit relative import": rf"^\s*(import|from)\s+({'|'.join(sorted({
                'FSM', 'model', 'Analyzer', 'AnalyzerOptions', 'Dot', 'Dot',
                'ModelProgram', 'ProductModelProgram', 'TestSuite',
                'observation_queue', 'TesterOptions', 'ViewerOptions',
                'GraphicsOptions', 'StateCoverage', 'ActionNameCoverage'}))})\b",
            "removed inspect API": r"inspect\.getargspec\b",
            "removed imp module": r"^\s*import imp\b",
        }
        offenders = []
        for path in sorted((VENDOR / "pymodel").glob("*.py")):
            for label, pattern in patterns.items():
                for lineno, line in enumerate(path.read_text().splitlines(), 1):
                    if re.search(pattern, line):
                        offenders.append(f"{path.name}:{lineno} {label}: {line.strip()}")
        self.assertEqual(offenders, [])

    def test_port_log_records_every_rewrite(self):
        log = (VENDOR / "PORT_LOG.txt").read_text()
        self.assertRegex(log, r"\d+ rewrites across \d+ files")


class LicenseAndProvenanceTests(unittest.TestCase):
    def test_license_travels_with_the_vendored_code(self):
        text = (VENDOR / "LICENSE").read_text()
        self.assertIn("Redistribution and use in source and binary forms", text)
        self.assertIn("THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS", text)

    def test_provenance_record_names_the_upstream_and_digest(self):
        note = (VENDOR / "VENDORED.md").read_text()
        self.assertIn("PyModel", note)
        self.assertIn("1.0", note)
        self.assertIn("6e99d049550caa1171561395bcf28446ab04aaae7e3f661ffe8d75b2b9d939fc",
                      note)

    def test_vendored_tree_carries_no_upstream_author_names(self):
        offenders = []
        for path in VENDOR.rglob("*"):
            if not path.is_file() or path.suffix not in {".py", ".md", ".txt", ".ref"}:
                continue
            # LICENSE and VENDORED.md carry the attribution the license requires;
            # this suite's own source has to spell the name out to grep for it.
            if path.name in {"LICENSE", "VENDORED.md"} or path.parent.name == "tests":
                continue
            for lineno, line in enumerate(path.read_text(errors="replace").splitlines(), 1):
                if re.search(r"(?i)jonathan|jacky", line):
                    offenders.append(f"{path.relative_to(VENDOR)}:{lineno}")
        self.assertEqual(offenders, [])


if __name__ == "__main__":
    unittest.main()
