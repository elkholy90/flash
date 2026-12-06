"""Implementation half of the packet-retention model-based test.

PyModel calls `TestAction(action, args, modelResult)` once per chosen step, with
the prediction the model just made. This module drives the real
`flash_runtime.DeveloperSession` against a fake `recall` tool and returns
`None` when the implementation matched the prediction, or a message describing
the mismatch. A returned message is reported by `pmt` as a failed step.

Run:
    pmt -i PacketRetentionStepper -n 12 -r 5 -s 11 PacketRetention
"""

import atexit
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from flash_runtime import DeveloperSession

CATALOG = [
    {
        "name": "memory_status",
        "description": "memory_status",
        "inputSchema": {"type": "object", "properties": {}},
    },
    {
        "name": "recall",
        "description": "recall",
        "inputSchema": {"type": "object", "properties": {}},
    },
]

PACKETS = ["a" * 64, "c" * 64, "d" * 64, "e" * 64, "f" * 64]
INCOMPLETE_PACKET = "b" * 64

session = None
server_packet = None
server_incomplete = False
rotation = 0
call_seq = 0
requests = []

# Reached-only counters, so the runner can assert both sides of the
# acknowledgement decision were exercised. Not model state; never rolled back.
lookups_total = 0
lookups_with_known = 0
outcomes_seen = set()


def Reset():
    """Called by pmt before each test run."""
    global session, server_packet, server_incomplete, rotation, call_seq
    global requests
    session = DeveloperSession(CATALOG, recall)
    session.discover(["recall"])
    server_packet = None
    server_incomplete = False
    rotation = 0
    call_seq = 0
    requests = []


def next_packet():
    global rotation
    value = PACKETS[rotation % len(PACKETS)]
    rotation += 1
    return value


def recall(name, arguments):
    """The `recall` tool, with the acknowledgement contract the client expects."""
    global server_packet
    requests[-1] = arguments
    acked = arguments.get("known_packet_id")
    if acked is not None and acked == server_packet and not server_incomplete:
        return {"notModified": True, "packetId": acked, "results": []}
    if server_incomplete:
        return {
            "notModified": False,
            "evidenceIncomplete": True,
            "packetId": INCOMPLETE_PACKET,
            "results": [{"id": "source", "content": "partial"}],
        }
    server_packet = next_packet()
    return {
        "notModified": False,
        "evidenceIncomplete": False,
        "packetId": server_packet,
        "results": [{"id": "source", "content": "use timeout=25"}],
    }


def _state():
    return {
        "cached": bool(session.cache._packets),
        "in_transcript": bool(session.retained_packets()),
        "ack_will_hit": server_packet is not None
        and server_packet in session.retained_packets(),
        "incomplete": server_incomplete,
    }


def _lookup(prediction):
    global call_seq
    call_seq += 1
    requests.append(None)
    try:
        result = session.execute_tool(
            "call-%d" % call_seq, "recall", {"query": "timeout"}
        )
    except Exception as exc:  # a raised error is a mismatch, not a crash
        return "lookup raised %s: %s" % (type(exc).__name__, exc)
    request = requests[-1]
    sent = "known_packet_id" in request
    if sent != prediction.known_packet_id_expected:
        return (
            "sent known_packet_id=%s, model predicted %s (model state %s, "
            "implementation state %s)"
            % (
                sent,
                prediction.known_packet_id_expected,
                tuple(prediction[1:]),
                _state(),
            )
        )
    if result.get("notModified") is True:
        outcome = "ack"
    elif result.get("evidenceIncomplete"):
        outcome = "incomplete"
    else:
        outcome = "fresh"
    if outcome != prediction.outcome:
        return "answer was %s, model predicted %s" % (outcome, prediction.outcome)
    if prediction.outcome == "ack":
        if set(result) != {"packetId", "notModified"}:
            return "ack must be the small update, got %s" % (sorted(result),)
    if prediction.outcome == "incomplete":
        # The session must not hand back a packet id the host could later
        # acknowledge, because an incomplete packet is not reusable evidence.
        if result.get("packetId") is not None:
            return "an incomplete answer was reported with a usable packet id"
        if result.get("evidenceIncomplete") is not True:
            return "an incomplete answer did not say it was incomplete"
    return None


def TestAction(aname, args, modelResult):
    global server_packet, server_incomplete
    if aname == "Lookup":
        return _step(aname, _lookup(modelResult), modelResult)
    if aname == "ServerRewritesPacket":
        server_packet = None
    elif aname == "EvidenceBecomesIncomplete":
        server_incomplete = True
    elif aname == "EvidenceBecomesComplete":
        server_incomplete = False
    elif aname == "ResetContext":
        session.reset_context()
    elif aname == "ResetContextWithSummary":
        session.reset_context(summary="compacted: the timeout decision is 25s")
    elif aname == "AppendUserTurn":
        session.add_user("and what about the retry budget?")
    else:
        return "no implementation for action %s" % aname
    return _step(aname, None, modelResult)


def _step(aname, failure, modelResult):
    if failure:
        return failure
    if aname == "Lookup":
        outcomes_seen.add(modelResult.outcome)
        lookups_total_add("known_packet_id" in (requests[-1] or {}))
    actual = _state()
    predicted = dict(zip(("cached", "in_transcript", "ack_will_hit", "incomplete"),
                         modelResult[2:]))
    if actual != predicted:
        return "after %s the model says %s and the implementation says %s" % (
            aname,
            predicted,
            actual,
        )
    return None


def lookups_total_add(sent_known):
    global lookups_total, lookups_with_known
    lookups_total += 1
    lookups_with_known += int(sent_known)


def report_coverage():
    print(
        "coverage: %d lookups, %d carried known_packet_id, %d did not; "
        "outcomes exercised: %s"
        % (
            lookups_total,
            lookups_with_known,
            lookups_total - lookups_with_known,
            sorted(outcomes_seen) or "none",
        ),
        file=sys.stderr,
    )


atexit.register(report_coverage)


Reset()
