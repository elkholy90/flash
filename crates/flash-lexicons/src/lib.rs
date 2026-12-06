//! Bundled, SHA-256-pinned static lexical knowledge graphs isolated into a leaf
//! crate so incremental rebuilds of `flash-core` and `flash-mcp` avoid
//! recompiling and re-embedding static dictionary tables.

/// Packed ConceptNet 5.7.0 2-hop commonsense bridge.
pub mod conceptnet;
/// GeoNames geographical gazetteer (CC BY 4.0).
pub mod geonames;
/// Roget's 1911 Thesaurus of English Words and Phrases (Project Gutenberg #10681).
pub mod roget;
/// Packed Wikidata CC0 1.0 topological containment and composition graph.
pub mod wikidata;
/// Princeton WordNet 3.1 lexical relations across all four parts of speech.
pub mod wordnet;
