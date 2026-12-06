//! Storage Module — backend-agnostic memory store contracts and types.

mod contracts;
mod memory_store;
pub mod receipt_attestation;
mod signing_seed;
pub mod types;
pub mod v3_guard;

pub use contracts::{
    BLAST_LINK_TYPES, BLAST_MAX_DEPTH, BLAST_SCAN_NODE_CAP, PORTABLE_ARCHIVE_FORMAT,
    REPLAY_ALGORITHM_VERSION, REPLAY_CLAIM_BOUNDARY, REPLAY_SCHEMA_VERSION,
    REPLAY_SELECTION_BOUNDARY, SYNAPTIC_CAPTURE_ALGORITHM_V1, SYNAPTIC_CAPTURE_ALGORITHM_V2,
    SYNAPTIC_CAPTURE_CLAIM_BOUNDARY, SYNAPTIC_CAPTURE_SCHEMA_V1, SYNAPTIC_CAPTURE_SCHEMA_V2,
    SYNAPTIC_CONTEXT_ALGORITHM_V1, SYNAPTIC_CONTEXT_THRESHOLD_V1, canonical_walk_json,
    commit_sha_of, private_evidence_digest, replay_evidence_slot, replay_idempotency_key,
    replay_policy_digest,
};
pub use signing_seed::load_receipt_signing_seed;
pub use types::{
    ActorMutationOutcome, AgentRunSummary, BlastAffected, BlastReport, ClosedIssueNode,
    CompositionEventRecord, CompositionMemberRecord, CompositionNeighborRecord,
    CompositionOutcomeRecord, ConnectionRecord, ConnectorCursor, ConsolidationHistoryRecord,
    CounterfactualReplayResult, CoverageSnapshot, DreamHistoryRecord, DurableCounterfactualReplay,
    DurableRetrievalReplayCapsule, DurableSignedReceipt, DurableSignedRetrievalReceipt,
    DurableSynapticCapture, DurableSynapticPairReceipt, EndorsementEventRecord, FailedToolCall,
    FailureFeedbackReport, GitCommitNode, HANDLE_REQUIRED_DETAIL, HandleKind, HandleResolution,
    HygieneNodeSummary, HygieneSnapshot, InsightRecord, IntentionRecord, MAX_CANDIDATES,
    NeverComposedCandidate, OpenFailureTouching, PendingMemoryMutationDecision,
    PendingMemoryMutationEffect, PortableArchive, PortableImportMode, PortableImportReport,
    PortableSyncReport, PortableTable, PortableValue, PurgeReport, ReceiptAttestationStatus,
    ReconcileReport, ReplayDecayRisk, ReplayEvidenceItemSummary, ReplayEvidenceSetSummary,
    ReplayInfluence, ReplayPrivacyState, Result, RetireOutcome, RetrievalReplayCapsuleDraft,
    RetrievalReplayCapsuleSummary, RetrievalReplayItemDraft, SignedReceiptWrite, SmartIngestResult,
    SourceUpsertOutcome, SourceUpsertResult, StateTransitionRecord, StorageError,
    StoredCounterfactualReplay, StoredReceiptAttestationVerification, StoredWalkReceipt,
    SynapticCapturePolicy, SynapticCaptureRequest, SynapticImportanceEvent, SynapticIngestOutcome,
    SynapticIngestRequest, SynapticSignalSnapshot, TagVocabulary, WalCheckpointMode,
    WalCheckpointStatus, WalkReceiptHandle,
};

pub use memory_store::{
    ClassificationResult, Domain, HealthStatus, LocalMemoryStore, MemoryEdge, MemoryRecord,
    MemoryStore, MemoryStoreError, MemoryStoreResult, MemoryStoreSend, ModelSignature,
    SchedulingState, SearchQuery, SearchResult, StoreStats,
};

pub type Storage = dyn MemoryStore;

pub const DEFAULT_MEMORY_SCOPE: &str = "user";
pub const ACCESS_LOG_RETENTION_DAYS: i64 = 90;
