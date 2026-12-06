//! # Flash Core
//!
//! Deterministic local memory engine for AI agents:
//!
//! - **FSRS-6**: 21-parameter spaced repetition scheduling
//! - **Dual-Strength Model**: Bjork & Bjork (1992) storage/retrieval strength
//! - **Temporal Memory**: Bi-temporal validity periods
//! - **Exact-Token & Graph Retrieval**: Deterministic BM25F + lexical/causal graph fusion
//!
//! ## Subsystems
//!
//! - **Importance Evolution**: Memory importance updates from recorded usage
//! - **Cross-Project Learning**: Pattern transfer across anchored codebases
//! - **Memory Chains & Dreams**: Recorded-edge consolidation and FSRS replay
//! - **Synaptic Tagging and Capture (STC)**: Retroactive salience backfill (Frey & Morris, 1997)
//! - **Context-Dependent Memory**: Encoding specificity (Tulving & Thomson, 1973)
//!
//! - **Hippocampal Indexing**: Based on Teyler & Rudy (2007) indexing theory.
//!   The hippocampus stores INDICES (pointers), not content. Content is distributed
//!   across neocortex. Enables fast search with compact index while storing full
//!   content separately. Two-phase retrieval: fast index search, then content retrieval.
//!
//! ## Quick Start
//!
//! ```rust,ignore
//! use flash_core::{Storage, IngestInput, Rating};
//!
//! // Create storage (uses default platform-specific location)
//! let storage = open_storage(None)?;
//!
//! // Ingest a memory
//! let input = IngestInput {
//!     content: "The mitochondria is the powerhouse of the cell".to_string(),
//!     node_type: "fact".to_string(),
//!     ..Default::default()
//! };
//! let node = storage.ingest(input)?;
//!
//! // Review the memory
//! let updated = storage.mark_reviewed(&node.id, Rating::Good)?;
//!
//! // Search semantically
//! let results = storage.semantic_search("cellular energy", 10, 0.5)?;
//! ```
//!
//! ## Feature Flags
//!
//! - `bundled-sqlite` (default): Bundle SQLite
//! - `codebase-git` (default): Git history analysis for codebase memory
//! - `encryption`: Encrypted SQLite via SQLCipher
//! - `connectors`: Network-backed external-source connectors
//! - `cloud-sync`: Hosted managed-sync backend

#![cfg_attr(docsrs, feature(doc_cfg))]
// Only warn about missing docs for public items exported from the crate root
// Internal struct fields and enum variants don't need documentation
#![warn(rustdoc::missing_crate_level_docs)]

// ============================================================================
// MODULES
// ============================================================================

/// Actor provenance (#252 Phase A): process did:key identity, the
/// operator-controlled versioned role policy, and neutral resolution.
pub mod actor;
/// Receipt-frame names (`SignedWriterFrame`, `fold_writer_chains`) the mesh
/// fold in `strata-store` does not expose. See `chain_fold` module docs.
pub mod chain_fold;
// GhostLink composition arithmetic shared by every backend (no SQLite).
pub mod composition;

/// Optional `flash.toml` configuration.
pub mod config;
#[cfg(feature = "connectors")]
pub mod connectors;
pub mod consolidation;
/// The platform default data directory (#433).
pub mod data_dir;
/// Durable profile contracts for local embedding vector spaces.
pub mod fsrs;
/// Evidence-aware future intentions with deterministic local evaluation.
pub mod intention_graph;
pub mod memory;
pub mod security;
pub mod storage;

/// Agent Black Box, Memory Receipts & Memory PRs — the cognitive flight
/// recorder, immune system, and reviewable-diff model for agent memory.
pub mod trace;

/// Advanced memory features - bleeding edge 2026 cognitive capabilities
pub mod advanced;

/// Codebase memory - Flash's killer differentiator for AI code understanding
pub mod codebase;
pub mod projection;
/// Seven-field provenance receipts and `prove_causal_chain`.
pub mod provenance;
/// Pluggable public provider boundaries (`SeedGuardProvider`, `RerankProvider`).
pub mod providers;

/// Neuroscience-inspired memory mechanisms
///
/// Implements cutting-edge neuroscience findings including:
/// - Synaptic Tagging and Capture (STC) for retroactive importance
/// - Context-dependent memory retrieval
/// - Spreading activation networks
pub mod neuroscience;
/// Zero-LLM, zero-vector, deterministic lexical retrieval engine (Total-Recall).
pub mod retrieval;
pub(crate) mod zero_overlap;
/// Bundled sha256-pinned lexical graphs re-exported from the isolated `flash-lexicons` leaf crate.
pub use flash_lexicons::{conceptnet, geonames, roget, wikidata, wordnet};

// ============================================================================
// PUBLIC API RE-EXPORTS
// ============================================================================

// Memory types
pub use memory::{
    ConsolidationResult, EdgeType, EmbeddingResult, IngestInput, KnowledgeEdge, KnowledgeNode,
    MatchType, MemoryScope, MemoryStats, MemorySystem, NodeType, RecallInput, SchemaIntrospection,
    SearchMode, SearchResult, SimilarityResult, SourceEnvelope, TableIntrospection,
};

// Local secret-detection primitives used by every memory write boundary.
pub use security::{SecretConfidence, SecretFinding, SecretKind, SecretPolicy, scan_secrets};

// Pluggable public guard & rerank extension traits (open-core deterministic defaults).
pub use providers::{
    CONFIDENCE_Q16_ONE, DeterministicRuleGuardProvider, GuardAuthority, GuardDecision,
    GuardEvalRequest, GuardEvalVerdict, IdentityRerankProvider, RerankCandidate, RerankProvider,
    RerankRequest, RerankResponse, RerankScore, SeedGuardProvider, active_rerank_provider,
    active_seed_guard_provider, enforce_slot0_lock, install_rerank_provider,
    install_seed_guard_provider,
};

// FSRS-6 algorithm
pub use fsrs::{
    FSRSParameters,
    FSRSScheduler,
    FSRSState,
    LearningState,
    PreviewResults,
    Rating,
    ReviewResult,
    initial_difficulty,
    initial_stability,
    next_interval,
    // Core functions for advanced usage
    retrievability,
    retrievability_with_decay,
};

// Configuration (flash.toml output profiles / defaults)
pub use config::{CONFIG_FILE, FlashConfig, OutputConfig, OutputDefaults, OutputProfile};

// Actor provenance (#252 Phase A)
pub use actor::{
    ACTOR_KEY_FILE, ActorIdentityError, ActorPolicySnapshot, ED25519_MULTICODEC_PREFIX,
    FLAT_POLICY_V1, INITIAL_POLICY_VERSION, MAX_AGGREGATE_ENDORSEMENT_WEIGHT, MAX_ROLE_WEIGHT,
    NEUTRAL_WEIGHT, ProcessActor, ResolutionDisposition, RoleResolution, UNATTRIBUTED_ROLE,
    actor_key_path_for_data_dir, base58btc_decode, base58btc_encode, bounded_aggregate,
    did_key_from_ed25519_public_key, ed25519_public_key_from_did_key, endorsement_event_id,
    revision_digest,
};

// Agent Black Box / Receipts / Memory PRs (the cognitive flight recorder)
pub use trace::ActorProvenance;
pub use trace::{
    BACKFILL_RECEIPT_CLAIM_BOUNDARY, BACKFILL_RECEIPT_SCHEMA_V1, BackfillCandidateEvidence,
    DecayRisk, HIGH_TRUST_FLOOR, LOW_CONFIDENCE_FLOOR, MemoryPr, MemoryPrAction, MemoryPrKind,
    MemoryPrStatus, MemoryTraceEvent, Receipt, ReceiptEvidence, ReceiptMutation, ReviewMode,
    RiskClass, RiskSignal, StrengthDelta, SuppressReason, SuppressedReceiptEntry,
    SynapticCaptureCandidate, SynapticCaptureDisposition, SynapticCaptureEvidence,
    SynapticCaptureTrigger, SynapticCaptureWindow, SynapticStrengthChange,
    WALK_RECEIPT_CLAIM_BOUNDARY, WALK_RECEIPT_SCHEMA_V1, WriteContext, WriteSource, classify_write,
};

pub use storage::{
    ACCESS_LOG_RETENTION_DAYS, ClassificationResult, DEFAULT_MEMORY_SCOPE, Domain, HealthStatus,
    LocalMemoryStore, MemoryEdge, MemoryRecord, MemoryStore, MemoryStoreError, MemoryStoreResult,
    MemoryStoreSend, ModelSignature, SchedulingState, SearchQuery, Storage, StorageError,
    StoreStats,
};
// v3 SQLite guard: refuses the legacy engine at every 4.0 entry point
// (ungated — the refusal must fire in Strata-only builds too).
pub use storage::v3_guard::{
    MIGRATION_HINT, SQLITE_MAGIC, V3Info, detect_v3, detect_v3_strict, ensure_not_v3,
    v3_rw_guard_armed,
};

// Storage types live in the ungated `storage::types` module. Names that only
// exist in the legacy engine stay behind `legacy-sqlite` further down.
pub use storage::{
    AgentRunSummary,
    BLAST_LINK_TYPES,
    BLAST_MAX_DEPTH,
    BLAST_SCAN_NODE_CAP,
    BlastAffected,
    BlastReport,
    CompositionEventRecord,
    CompositionMemberRecord,
    CompositionNeighborRecord,
    CompositionOutcomeRecord,
    ConnectionRecord,
    ConnectorCursor,
    ConsolidationHistoryRecord,
    CounterfactualReplayResult,
    DreamHistoryRecord,
    DurableCounterfactualReplay,
    DurableRetrievalReplayCapsule,
    DurableSynapticCapture,
    DurableSynapticPairReceipt,
    HygieneNodeSummary,
    HygieneSnapshot,
    InsightRecord,
    IntentionRecord,
    NeverComposedCandidate,
    PORTABLE_ARCHIVE_FORMAT,
    PendingMemoryMutationDecision,
    PendingMemoryMutationEffect,
    PortableArchive,
    PortableImportMode,
    PortableImportReport,
    PortableSyncReport,
    REPLAY_ALGORITHM_VERSION,
    REPLAY_CLAIM_BOUNDARY,
    REPLAY_SCHEMA_VERSION,
    REPLAY_SELECTION_BOUNDARY,
    ReconcileReport,
    ReplayDecayRisk,
    ReplayEvidenceItemSummary,
    ReplayEvidenceSetSummary,
    ReplayInfluence,
    ReplayPrivacyState,
    Result,
    RetireOutcome,
    RetrievalReplayCapsuleDraft,
    RetrievalReplayCapsuleSummary,
    RetrievalReplayItemDraft,
    SYNAPTIC_CAPTURE_ALGORITHM_V1,
    SYNAPTIC_CAPTURE_ALGORITHM_V2,
    SYNAPTIC_CAPTURE_CLAIM_BOUNDARY,
    SYNAPTIC_CAPTURE_SCHEMA_V1,
    SYNAPTIC_CAPTURE_SCHEMA_V2,
    SYNAPTIC_CONTEXT_ALGORITHM_V1,
    SYNAPTIC_CONTEXT_THRESHOLD_V1,
    // Note: storage::SearchResult is intentionally not re-exported here to avoid
    // collision with memory::SearchResult. Use flash_core::storage::SearchResult directly.
    SmartIngestResult,
    SourceUpsertOutcome,
    SourceUpsertResult,
    StateTransitionRecord,
    StoredCounterfactualReplay,
    SynapticCapturePolicy,
    SynapticCaptureRequest,
    SynapticImportanceEvent,
    SynapticIngestOutcome,
    SynapticIngestRequest,
    SynapticSignalSnapshot,
    TagVocabulary,
    commit_sha_of,
    private_evidence_digest,
    replay_evidence_slot,
    replay_idempotency_key,
    replay_policy_digest,
};

// Consolidation (sleep-inspired memory processing)
pub use consolidation::{
    DreamCompileConfig, DreamCompilePhase, DreamCompilePr, DreamCompileReport,
};

pub use advanced::{
    AccessContext, AccessTrigger, ActivityStats, ActivityTracker, ApplicableKnowledge,
    AppliedModification, ChangeSummary, ConnectionGraph, ConnectionReason, ConnectionStats,
    ConsolidationReport, ConsolidationScheduler, CrossProjectLearner, DiscoveredConnection,
    DiscoveredConnectionType, DreamConfig, DreamMemory, DreamResult, ImportanceDecayConfig,
    ImportanceScore, ImportanceTracker, LabileCandidate, LabileState, MatchClass, MatchSignals,
    MemoryConnection, MemoryDreamer, MemoryReplay, MemorySnapshot, MergeCandidate, MergeOperation,
    MergePlan, MergePolicy, Modification, Pattern, PatternType, PlanKind, ProjectContext,
    ReconsolidatedMemory, ReconsolidationManager, ReconsolidationMeta, ReconsolidationStats,
    RelationshipType, RetrievalRecord, SynthesizedInsight, UniversalPattern, UsageEvent,
};

// Neuroscience-inspired memory mechanisms
pub use neuroscience::{
    AccessPattern, AccessibilityCalculator, ActivatedMemory, ActivationConfig, ActivationNetwork,
    ActivationNode, ArousalExplanation, ArousalSignal, AssociatedMemory, AssociationEdge,
    AttentionExplanation, AttentionSignal, BatchUpdateResult, CaptureResult, CaptureWindow,
    CapturedMemory, CompetitionCandidate, CompetitionConfig, CompetitionEvent, CompetitionManager,
    CompetitionResult, CompositeWeights, ConsolidationPriority, Context as ImportanceContext,
    DecayFunction, EmotionalMarker, ImportanceCluster, ImportanceConsolidationConfig,
    ImportanceEncodingConfig, ImportanceEvent, ImportanceEventType, ImportanceRetrievalConfig,
    ImportanceSignals, LifecycleSummary, LinkType, MarkerType, MemoryLifecycle, MemoryState,
    MemoryStateInfo, NoveltyExplanation, NoveltySignal, Outcome, OutcomeType, RewardExplanation,
    RewardSignal, SentimentAnalyzer, SentimentResult, Session as AttentionSession,
    StateDecayConfig, StatePercentages, StateTimeAccumulator, StateTransition,
    StateTransitionReason, StateUpdateService, SynapticTag, SynapticTaggingConfig,
    SynapticTaggingSystem, TaggingStats,
};

/// Crate version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// FSRS algorithm version (6 = 21 parameters)
pub const FSRS_VERSION: u8 = 6;
