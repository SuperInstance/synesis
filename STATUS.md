# Status: Slice-of-Life Archive Snapshot — synesis workspace

This repository is the **synesis workspace** archived from the SuperInstance `claudeSuperInstance` local archive.

**Archived:** 2026-09-21
**License:** MIT OR Apache-2.0

## What's here

The `synesis` workspace contains 6 subcrates that form a multi-agent LLM orchestration platform:

- `synesis-cli` — command-line interface (the `synesis` binary)
- `synesis-core` — council / consensus engine with Pathos, Logos, Ethos agents
- `synesis-privacy` — PII/PHI redaction and vault (now published separately as `privox`)
- `synesis-models` — model registry and hardware tier calculation
- `synesis-knowledge` — vector database / RAG (now published separately as `knowledge-vault`)
- `synesis-cloud` — Cloudflare Workers backend for billing, collaboration, escalation, telemetry

## Sibling crates (pushed separately)

The following sibling crates that once lived alongside `crates/` in the workspace are now
published as their own standalone repos:

- `privox` → `SuperInstance/privox` (older standalone version of synesis-privacy)
- `tripartite-rs` → `SuperInstance/tripartite-rs-archive`
- `usemeter` → `SuperInstance/usemeter-archive`
- `model-registry` → `SuperInstance/model-registry-archive`
- `knowledge-vault` → `SuperInstance/knowledge-vault` and `SuperInstance/knowledge-vault-rs`
- `hwscan` → `SuperInstance/hwscan`
- `quicunnel` → `SuperInstance/quicunnel` and `SuperInstance/quicunnel-archive`

## Why it's here

This is a slice of the SuperInstance era — a partial attempt at a multi-agent LLM platform
with weighted consensus, hardware-aware model selection, privacy-first pipelines, and a
cloud tier for multi-user collaboration. Most pieces are research/prototype quality. The
`tripartite` council pattern (Pathos/Logos/Ethos) is the most novel abstraction; it could
find new life in different orchestration frameworks.

## How to use it

This is a Cargo workspace. From the repo root:

`
cargo build --release
cargo test
cargo run -p synesis-cli
`

Note: the workspace was archived without having been fully wired up. Some subcrate
dependencies may need to be inlined or moved to a shared `synesis-deps` crate.

## License

MIT OR Apache-2.0.

Take it, fork it, evolve it. No attribution required.

---

Archived by Archive Curator on 2026-09-21 from `C:\reseachlocal\claudeSuperInstance`.
