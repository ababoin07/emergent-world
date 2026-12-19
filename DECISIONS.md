# DECISIONS.md — Technical decisions log

Dated technical decisions, alternatives considered, consequences and reversal conditions.

## 2025-01-15 — Project initialization

**Decision:** Initialize repository with split documentation structure from ROADMAP_OPEN_ENDED_V15.

**Context:** The roadmap was provided as a single 259KB markdown file (1423 lines). It was split into a structured documentation tree under `docs/` for navigability by development agents, while preserving the agent working records (AGENTS.md, TASKS.md, etc.) at the repository root as required by the [execution protocol](docs/execution/execution-protocol.md).

**Alternatives considered:**
- Keep as a single monolithic file — rejected due to poor navigability for agents
- Split by milestone only — rejected in favor of topical grouping (vision, technical, execution, discipline, validation)

**Consequences:** Specification is now distributed across `docs/vision/`, `docs/execution/`, `docs/discipline/`, `docs/validation/`, plus `docs/technical-contract.md`. ROADMAP.md and docs/README.md serve as navigation indexes.

**Reversal conditions:** If a different structure proves easier for agent consumption, the split can be adjusted.
