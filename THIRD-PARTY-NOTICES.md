# Third-Party Notices

Flash's own code is MIT-licensed (see `LICENSE`). The engine also ships
third-party data and one vendored tool, each under its own terms. Those terms
are reproduced where they must be, and summarised here so a reader knows what is
in the tree before opening a data file.

## Bundled datasets

| Path | Work | Terms | Notice in this tree |
| --- | --- | --- | --- |
| `crates/flash-core/data/wordnet-3.1/` | Princeton WordNet 3.1 | Princeton University license | `crates/flash-core/data/wordnet-3.1/LICENSE` (verbatim) and `README` |
| `crates/flash-core/data/conceptnet-5.7-4rel.tsv` | ConceptNet 5.7, `{AtLocation, UsedFor, CapableOf, HasA}` subset | CC BY-SA 4.0 (see the note below) | this file |
| `crates/flash-core/data/geonames/` | GeoNames (`cities15000.txt`, `admin1CodesASCII.txt`, `countryInfo.txt`) | CC BY 4.0 | this file |
| `crates/flash-core/data/wikidata-cc0-4rel.tsv` | Wikidata, four-relation subset | CC0 1.0 | public-domain dedication, nothing to reproduce |
| `crates/flash-core/data/roget/10681-body.txt` | Roget's Thesaurus, 1911 edition, as Project Gutenberg eBook #10681 | public domain in the United States; the Project Gutenberg License applies to the distribution | the header of the file itself |

Attribution for the Creative Commons items, as those licences require:

> **ConceptNet** — data from conceptnet.io (ConceptNet 5.7 assertions), used
> under CC BY-SA 4.0, as recorded by the module that loads it
> (`crates/flash-core/src/conceptnet.rs`, which names the upstream
> `conceptnet-assertions-5.7.0.csv.gz` and its licence). The bundled file is a
> filtered subset: only the `AtLocation`, `UsedFor`, `CapableOf` and `HasA`
> relations, lowercased, with the original weights retained.
>
> **GeoNames** — data from geonames.org, used under the CC BY 4.0 terms that
> geonames.org declares for its downloads. This is the only bundled third-party
> dataset with no upstream notice file in the tree, so this entry is the
> attribution; keep it when redistributing.

**The share-alike term is a real boundary on the MIT licence.** MIT covers
Flash's code. It does not absorb a CC BY-SA dataset: the ConceptNet subset and
any derivative of it stay under CC BY-SA 4.0 with attribution, and GeoNames and
its derivatives stay under CC BY 4.0 with attribution. Distributing the bundled
data means distributing it on its own terms; the three CC0/public-domain files
have no such condition. If a distribution cannot carry share-alike data, drop
`conceptnet-5.7-4rel.tsv` — `conceptnet.rs` fails its checksum test rather than
silently serving the wrong graph, so the omission is loud.

All five bundled datasets are checked against pinned SHA-256 constants by unit
tests, so a substituted file fails the suite rather than silently changing
retrieval: `cargo test -p flash-lexicons --lib -- sha256` runs
`conceptnet_table_matches_pinned_sha256`, `geonames_files_match_pinned_sha256`,
`roget_file_matches_pinned_sha256`, `wikidata_table_matches_pinned_sha256` and
`bundled_file_matches_recorded_sha256`. The constants sit beside each loader in
`crates/flash-lexicons/src/{conceptnet,geonames,roget,wikidata,wordnet}.rs`
(`DATA_SHA256`, `COUNTRY_INFO_SHA256`, and so on).

## Vendored tool

`vendor/pymodel/` carries PyModel 1.0, a model-based testing tool, ported to
Python 3 for this tree. It is a build- and test-time dependency only; nothing in
`crates/`, `apps/` or `packages/` imports it. Its BSD-style licence is kept
verbatim at `vendor/pymodel/LICENSE`, together with `VENDORED.md` (what was
taken, from where, and the exact source-archive checksum) and `PORT_LOG.txt`
(every change the port made).

## Everything else

Rust and Node dependencies stay under the licences their registries declare;
`Cargo.lock` and the pnpm lockfile are the authoritative list, and
`cargo deny check` (configuration in `deny.toml`) enforces the allowed licence
set.
