# Execution protocol for autonomous development agents

Before implementation, audit the actual repository and establish baseline evidence. Do not assume that a document, screenshot or prior agent assertion proves implementation. Map existing code to package IDs and their detailed requirements and mark verified work as such; reuse working systems rather than rewriting them by default. Choose the permitted native stack only after the audit. Maintain the following repository records (existing equivalent files are acceptable; keep a single source of truth):

| Record | Purpose |
| --- | --- |
| `docs/README.md` | The normative specification hub and active execution plan. |
| `ROADMAP.md` | Quick index linking to all specification sections and milestones. |
| `AGENTS.md` | Persistent working rules, build/test commands, boundaries and handoff protocol. |
| `TASKS.md` | Package IDs, actual dependencies, subtasks, status, evidence links and blockers. |
| `ARCHITECTURE.md` | Current modules, interfaces, state ownership, save schemas and scheduler policy. |
| `DECISIONS.md` | Dated technical decisions, alternatives, consequences and reversal conditions. |
| `PROGRESS.md` | Last verified build/commit, completed package, open work, next action. |
| `VALIDATION.md` | Automated, integration and manual playtest evidence; seeds, commands and outcomes. |
| `BENCHMARKS.md` | Hardware, workload, build, simulated time, cadence, costs and comparable results. |
| `KNOWN_ISSUES.md` | Reproducible defects, severity, technical debt and deferred experimental scope. |

For every package: (1) read its full package requirements and shared contracts; (2) inspect actual code and tests, determine explicit prerequisites and interfaces; (3) decompose further into bounded implementation tasks where necessary; (4) implement a small coherent change; (5) execute the actual build, focused tests and relevant regressions; (6) integrate persistence, observation and timing where applicable; (7) record commit, commands, results, limitations and next work. A package is verified only when its acceptance evidence is observed, not when files or tests merely exist. Use `not started`, `in progress`, `blocked`, `implemented-unverified`, or `verified`. Never mark a blocked or unexecuted check passed. A failing mandatory requirement blocks the milestone even if an isolated demo succeeds. Use native first-party gameplay code as required by the [technical contract](../technical-contract.md); documentation and ordinary build configuration do not change this contract.

**Session handoff.** At each coherent stopping point record the exact revision, changed files, commands actually executed, their results, remaining risks, and the next package/subtask. On resumption verify repository state, read the records and rerun a minimal baseline check. Keep decisions and results in versioned files, not solely in conversation context. If a tool, environment or test is unavailable, state the blocker and preserve an honest unverified status; do not fabricate evidence. If a design decision would change player-facing requirements or weaken a gate, obtain an explicit scope decision rather than silently changing the specification. Agents retain freedom to choose algorithms, data structures, module boundaries and optimizations within the product and native-code contracts.

