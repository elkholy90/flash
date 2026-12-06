"""Model of `flash_runtime` client-side packet retention.

This is the model half of a PyModel model-based test. Run it with the
implementation as the stepper:

    pmt -i PacketRetentionStepper -n 12 -r 5 -s 11 PacketRetention

The contract under test, from `integrations/python/README.md`:

    A repeated lookup acknowledges a complete packet only while its full
    evidence remains in this session's transcript. After compaction, checkpoint
    restoration, or uncertain retention, call `reset_context(summary=...)` and
    recall again. Incomplete packets cannot be acknowledged.

Why the model is pure. PyModel explores by *executing* every enabled action to
compute successor states, then rolls the declared `state` variables back
(`ModelProgram.GetNext`) and re-executes only the chosen one. Anything an
action mutates outside `state` therefore survives the rollback and diverges
from the model. So this module holds only model facts, and the real
`DeveloperSession` lives in the stepper, which runs once per chosen step.

The model also carries the environment it is tested against -- whether the
server would acknowledge the packet the client still holds, and whether the
server's evidence is currently cacheable. Those are the two ways a lookup can
come back, so the model has to hold them to predict an outcome. The stepper
mirrors them on the server side and any drift between the two shows up as a
wrong prediction, which is the failure the test is looking for.

Every action returns what the implementation must do next, so the trace PyModel
prints is a list of predictions and the stepper's job is to contradict them.
"""

from collections import namedtuple

# Actions return this so PyModel can put it in a set: the tester hashes
# (action, args, result) triples, so a prediction has to be hashable.
Prediction = namedtuple(
    "Prediction",
    ["known_packet_id_expected", "outcome", "cached", "in_transcript",
     "ack_will_hit", "incomplete"],
)

### Model

# State

cached = False  # the client holds a complete packet for the lookup key
in_transcript = False  # that packet's evidence is still in the transcript
ack_will_hit = False  # the server holds the packet id the client holds
incomplete = False  # the server's current evidence is not cacheable


def expected(outcome=None, known_packet_id_expected=None):
    """What the implementation must do next, as a hashable prediction."""
    return Prediction(
        known_packet_id_expected,
        outcome,
        cached,
        in_transcript,
        ack_will_hit,
        incomplete,
    )


# Actions


def Lookup():
    """Repeat the same lookup. Predicts the request and which answer comes back."""
    global cached, in_transcript, ack_will_hit
    known_packet_id_expected = cached and in_transcript
    if known_packet_id_expected and ack_will_hit and not incomplete:
        outcome = "ack"
    elif incomplete:
        outcome = "incomplete"
        cached = False
    else:
        outcome = "fresh"
        cached = True
        in_transcript = True
        ack_will_hit = True
    return expected(outcome, known_packet_id_expected)


def ServerRewritesPacket():
    """Memory changed server-side, so the next ack attempt must miss."""
    global ack_will_hit
    ack_will_hit = False
    return expected()


def EvidenceBecomesIncomplete():
    """The evidence behind this query degraded, so it cannot be cached."""
    global incomplete
    incomplete = True
    return expected()


def EvidenceBecomesComplete():
    global incomplete
    incomplete = False
    return expected()


def ResetContext():
    """Compaction or checkpoint restore: transcript and cache both go."""
    global cached, in_transcript, ack_will_hit
    cached = False
    in_transcript = False
    ack_will_hit = False
    return expected()


def ResetContextWithSummary():
    """Same, but the host seeds the new transcript with a summary."""
    global cached, in_transcript, ack_will_hit
    cached = False
    in_transcript = False
    ack_will_hit = False
    return expected()


def AppendUserTurn():
    """Ordinary conversation must not evict evidence."""
    return expected()


# Enablers


def EvidenceBecomesIncompleteEnabled():
    return not incomplete


def EvidenceBecomesCompleteEnabled():
    return incomplete


def ServerRewritesPacketEnabled():
    return ack_will_hit


### Metadata

state = ("cached", "in_transcript", "ack_will_hit", "incomplete")

actions = (
    Lookup,
    ServerRewritesPacket,
    EvidenceBecomesIncomplete,
    EvidenceBecomesComplete,
    ResetContext,
    ResetContextWithSummary,
    AppendUserTurn,
)

enablers = {
    EvidenceBecomesIncomplete: (EvidenceBecomesIncompleteEnabled,),
    EvidenceBecomesComplete: (EvidenceBecomesCompleteEnabled,),
    ServerRewritesPacket: (ServerRewritesPacketEnabled,),
}


def Reset():
    """Called between test runs."""
    global cached, in_transcript, ack_will_hit, incomplete
    cached = False
    in_transcript = False
    ack_will_hit = False
    incomplete = False
