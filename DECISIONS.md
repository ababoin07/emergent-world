# DECISIONS.md — Technical decisions log

Dated technical decisions, alternatives considered, consequences and reversal conditions.

## 2025-01-15 — Project initialization

**Decision:** Initialize repository with split documentation structure from ROADMAP_OPEN_ENDED_V15.

**Context:** The roadmap was provided as a single 259KB markdown file (1423 lines). It was split into 27 focused files under `docs/` for navigability by development agents, while preserving the agent working records (AGENTS.md, TASKS.md, etc.) at the repository root as required by the execution protocol (Section 3.2).

**Alternatives considered:**
- Keep as a single monolithic file — rejected due to poor navigability for agents
- Split by milestone only — rejected in favor of topical grouping (vision, technical, execution, discipline)

**Consequences:** Specification is now distributed across `docs/vision/`, `docs/execution/`, `docs/discipline/`, plus `docs/technical-contract.md`. ROADMAP.md serves as the master index.

**Reversal conditions:** If the single-file format proves easier for agent consumption, the split can be reverted.
