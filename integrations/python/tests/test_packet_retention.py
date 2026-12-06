"""Contract tests for client-side packet retention, modelled in PyModel.

Two halves, both driven through the same model and stepper as the randomized
run:

* deterministic traces for each clause of the retention contract, so a
  regression in a specific sequence fails with that sequence in the output;
* one randomized model-based run that explores sequences nobody wrote down.

Run: python3 -m unittest discover -s integrations/python/tests -p 'test_*.py'
"""

import os
import pathlib
import re
import subprocess
import sys
import unittest
from unittest import mock

HERE = pathlib.Path(__file__).resolve().parent
PACKAGE_ROOT = HERE.parent
REPO_ROOT = PACKAGE_ROOT.parents[1]
PYMODEL = REPO_ROOT / "vendor" / "pymodel"

sys.path.insert(0, str(PACKAGE_ROOT))
sys.path.insert(0, str(HERE))

import PacketRetention as model  # noqa: E402
import PacketRetentionStepper as stepper  # noqa: E402
from flash_runtime import packets, session as session_mod  # noqa: E402

COVERAGE = re.compile(
    r"(\d+) lookups, (\d+) carried known_packet_id, (\d+) did not; "
    r"outcomes exercised: \[(.*?)\]"
)


class Trace(unittest.TestCase):
    """Runs actions through the model and its stepper, in a fixed order."""

    def setUp(self):
        model.Reset()
        stepper.Reset()
        self.prediction = None

    def apply(self, action):
        """Run one action through model then stepper. Returns the failure, if any."""
        self.prediction = getattr(model, action)()
        return stepper.TestAction(action, (), self.prediction)

    def step(self, action):
        failure = self.apply(action)
        self.assertIsNone(failure, f"{action}: {failure}")
        return self.prediction


class RetentionContractTests(Trace):
    def test_first_lookup_fetches_and_repeats_are_acknowledged(self):
        first = self.step("Lookup")
        self.assertFalse(first.known_packet_id_expected)
        self.assertEqual("fresh", first.outcome)

        again = self.step("Lookup")
        self.assertTrue(again.known_packet_id_expected)
        self.assertEqual("ack", again.outcome)

    def test_reset_context_forces_a_full_refetch(self):
        self.step("Lookup")
        self.step("Lookup")
        self.step("ResetContext")

        after = self.step("Lookup")
        self.assertFalse(
            after.known_packet_id_expected,
            "a compacted transcript must not be acknowledged against",
        )
        self.assertEqual("fresh", after.outcome)

    def test_summary_reset_also_forces_a_full_refetch(self):
        self.step("Lookup")
        self.step("ResetContextWithSummary")
        self.assertFalse(self.step("Lookup").known_packet_id_expected)

    def test_incomplete_answer_is_never_acknowledged(self):
        """The clause a naive cache gets wrong.

        A complete packet, then the evidence behind the same query degrades.
        The client may still ack the stale packet, so that answer comes back
        incomplete and cannot be reused; the following lookup must fetch again
        rather than acknowledge the packet it has been holding.
        """
        self.assertEqual("fresh", self.step("Lookup").outcome)
        self.step("EvidenceBecomesIncomplete")
        degraded = self.step("Lookup")
        self.assertTrue(degraded.known_packet_id_expected)
        self.assertEqual("incomplete", degraded.outcome)

        refetch = self.step("Lookup")
        self.assertFalse(
            refetch.known_packet_id_expected,
            "an incomplete answer left a packet the client treated as reusable",
        )
        self.assertEqual("incomplete", refetch.outcome)

    def test_incomplete_evidence_is_fetched_without_an_ack_attempt(self):
        self.step("EvidenceBecomesIncomplete")
        first = self.step("Lookup")
        self.assertFalse(first.known_packet_id_expected)
        self.assertEqual("incomplete", first.outcome)

    def test_evidence_can_recover_and_become_acknowledgeable(self):
        self.step("EvidenceBecomesIncomplete")
        self.step("Lookup")
        self.step("EvidenceBecomesComplete")
        self.assertEqual("fresh", self.step("Lookup").outcome)
        self.assertEqual("ack", self.step("Lookup").outcome)

    def test_server_rewriting_the_packet_breaks_the_ack(self):
        self.step("Lookup")
        self.step("Lookup")
        self.step("ServerRewritesPacket")
        missed = self.step("Lookup")
        self.assertTrue(missed.known_packet_id_expected)
        self.assertEqual("fresh", missed.outcome)
        self.assertEqual("ack", self.step("Lookup").outcome)

    def test_ordinary_turns_do_not_evict_evidence(self):
        self.step("Lookup")
        for _ in range(3):
            self.step("AppendUserTurn")
        self.assertEqual("ack", self.step("Lookup").outcome)

    def test_client_state_never_disagrees_with_the_implementation(self):
        """The white-box oracle, exercised directly on the real session."""
        self.step("Lookup")
        self.assertTrue(bool(stepper.session.cache._packets))
        self.assertTrue(bool(stepper.session.retained_packets()))
        self.step("ResetContext")
        self.assertFalse(bool(stepper.session.cache._packets))
        self.assertFalse(bool(stepper.session.retained_packets()))


class RandomizedModelBasedRunTests(unittest.TestCase):
    """`pmt` explores sequences; the model's predictions must keep holding."""

    def test_model_based_exploration_runs_clean_and_covers_both_branches(self):
        env = dict(os.environ, PYTHONPATH=os.pathsep.join(
            [str(PYMODEL), str(PACKAGE_ROOT), str(HERE)]))
        proc = subprocess.run(
            [sys.executable, "-m", "pymodel.pmt",
             "-i", "PacketRetentionStepper",
             "-n", "40", "-r", "12", "-s", "4242", "PacketRetention"],
            cwd=str(HERE), env=env, capture_output=True, text=True)

        self.assertEqual(proc.returncode, 0, proc.stderr)
        self.assertNotIn("Failure at step", proc.stdout, proc.stdout[-4000:])
        self.assertIn("Test finished, completed 12 runs", proc.stdout)

        match = COVERAGE.search(proc.stderr)
        self.assertIsNotNone(match, proc.stderr)
        total, with_known, without, outcomes = match.groups()
        self.assertEqual(int(total), int(with_known) + int(without))
        self.assertGreater(int(with_known), 0,
                           "never acknowledged a packet, so the ack path is untested")
        self.assertGreater(int(without), 0,
                           "never fetched a packet, so the fetch path is untested")
        for outcome in ("ack", "fresh", "incomplete"):
            self.assertIn(outcome, outcomes,
                          f"the {outcome} answer was never exercised")


class MutationSensitivityTests(Trace):
    """The traces above must fail on the mistakes they were written to catch."""

    def test_check_fails_when_an_incomplete_answer_leaves_a_reusable_packet(self):
        original = packets.PacketCache.accept

        def never_drop_an_entry(self, request, response):
            before = dict(self._packets)
            update = original(self, request, response)
            for key, entry in before.items():
                self._packets.setdefault(key, entry)
            return update

        with mock.patch.object(packets.PacketCache, "accept", never_drop_an_entry):
            self.apply("Lookup")
            self.apply("EvidenceBecomesIncomplete")
            self.apply("Lookup")
            failure = self.apply("Lookup")
        self.assertIsNotNone(failure, "the mutated cache passed an unmutated check")
        self.assertIn("known_packet_id", failure)

    def test_check_fails_when_reset_context_keeps_the_cache(self):
        original = session_mod.DeveloperSession.reset_context

        def keep_cache(self, *, summary=None):
            before = dict(self.cache._packets)
            original(self, summary=summary)
            self.cache._packets.update(before)

        with mock.patch.object(
            session_mod.DeveloperSession, "reset_context", keep_cache
        ):
            self.apply("Lookup")
            failure = self.apply("ResetContext")
        self.assertIsNotNone(
            failure,
            "a cache that survives compaction went unnoticed at the very step "
            "that is supposed to empty it",
        )
        self.assertIn("cached", failure)

    # Not mutation-tested, on purpose: `PacketCache.prepare` also drops the
    # `known_packet_id` when the packet is not in the transcript. Nothing in the
    # public API can leave the client holding a packet whose evidence is gone --
    # `reset_context` clears the cache and the transcript together -- so that
    # filter is unreachable on its own and no trace can distinguish it. It is
    # defence for a caller that grows one.


if __name__ == "__main__":
    unittest.main()
