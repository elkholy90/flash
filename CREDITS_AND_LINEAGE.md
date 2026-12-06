# Flash Engine — Research Credits & Algorithmic Lineage

Flash (`flash-core/src/retrieval`) is a deterministic, zero-vector, pure-integer (`Q16.16`) causal retrieval engine grounded in peer-reviewed information retrieval, discourse linguistics, mathematical logic, and cognitive memory theory. Every scoring channel and structural pass below executes locally without embeddings, cosine similarity, or external LLM calls.

Each line names the technique, the year of the work that established it, that work's title, and the module that implements it. Author names are omitted deliberately — this tree carries no personal attributions; search the title to reach the source. Bundled datasets keep their own upstream notices in `THIRD-PARTY-NOTICES.md` and beside the data.

## Classical Information Retrieval
- **BM25F / Fielded Saturation** (2004) — *Simple BM25 Extension to Multiple Weighted Fields* (`scoring.rs`).
- **DPH (Divergence From Randomness, Hypergeometric)** (2006, 2008) — *Terrier DPH* (`dph.rs`, Issue `#824`).
- **Query Likelihood with Dirichlet Prior Smoothing** (2001) — *A Study of Smoothing Methods for Language Models Applied to Ad Hoc Information Retrieval* (`qld.rs`, Issue `#821`).
- **BM25L Length Normalization & DFR `InL2`** (2002, 2011) — *Lower-Bounding Term Frequency Normalization*; *Probabilistic Models of Information Retrieval Based on Measuring the Divergence from Randomness* (`bm25l_dfr.rs`, Issues `#823`, `#825`).
- **Pseudo-Relevance Feedback (Rocchio Centroid)** (1971, 1994) — *SMART High-Performance Retrieval* (`rocchio.rs`, Issue `#828`).
- **Rank-Biased Precision (RBP) Slot Allocation** (2008) — *Rank-Biased Precision for Measurement of Retrieval Effectiveness* (`rbp.rs`, Issue `#829`).
- **Pre-Retrieval Zero-Overlap Gate** (2006) — *Query Performance Prediction* (`zero_overlap.rs`).

## Lexical, Commonsense & Structural Graphs
- **Princeton WordNet 3.1 (Hypernyms & Synsets)** (1995; Princeton University) — bundled, SHA-256 verified `data.noun` plus an upward-only hypernym walk (`wordnet.rs`). Upstream notice: `crates/flash-core/data/wordnet-3.1/LICENSE`.
- **ConceptNet 5.7.0 (Commonsense 2-Hop Bridge)** (2017) — SHA-256 verified `{AtLocation, UsedFor, CapableOf, HasA}` subset (`conceptnet.rs`, Issues `#817`, `W2-015`).
- **Personalized PageRank & Greedy Submodular Cover** (1998, 2011) (`rank.rs`).
- **Divergent Graph Synthesis & Viterbi Chain Decoding** — Ochiai complement synthesis (`ghostlink_dgs.rs`, Issue `#802`) plus integer Viterbi decoding (`viterbi.rs`, Issue `#801`).

## Discourse Linguistics & Coreference
- **FocusStack Anaphoric Carry** (1979, 1983) — *Focusing for Interpretation of Pronouns* (`focus.rs`, Issue `#809`).
- **Rhetorical Structure Theory (Nucleus/Satellite)** (1988) (`rst.rs`, Issue `#810`).
- **Syntactic Pronoun Resolution** (1978) — *Resolving Pronoun References* (`hobbs.rs`, Issue `#811`).
- **Union-Find Coreference Equivalence Classes** (1975) (`coref.rs`, Issue `#813`).
- **Condorcet / Kemeny-Young Rank Aggregation** (1978) (`seating.rs`, Step 11).

## Logic Constraints, Cognitive Decay & Cryptographic Provenance
- **Arc Consistency Propagation (AC-3)** (1977) — *Consistency in Networks of Relations* (`ac3.rs`, Issue `#806`).
- **Probabilistic Soft Logic & 0-1 ILP Multi-Hop Closure** (2004, 2017) (`psl_ilp.rs`, Issues `#804`, `#803`).
- **ACT-R Base-Level Activation & FSRS-6** (1991, 1993) (`actr.rs`, Issue `#827`).
- **Strata Hash-Chained Ledger & LockeLedger Attribution** — BLAKE3 / Ed25519 deterministic provenance (`locke_ledger.rs`, Issue `#830`).
