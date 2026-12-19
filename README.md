# Emergent Worlds

An isometric, retro pixel-art god game in which living landscapes, autonomous people, architecture, technology and societies generate their own history.

> **Working title only.**

## For development agents

This repository contains the complete normative specification and execution plan for Emergent Worlds: **15 playable milestones, 111 work packages**.

Start here:

1. **New session:** Copy [PROMPT_INIT.md](PROMPT_INIT.md) into your AI agent to initialize the project.
2. **Autonomous loop:** Copy [PROMPT_RESUME.md](PROMPT_RESUME.md) into your AI agent — it runs continuously until all packages are done or blocked.
3. Read [AGENTS.md](AGENTS.md) for persistent working rules.
4. Read [docs/README.md](docs/README.md) — the specification hub.
5. Check [TASKS.md](TASKS.md) for current work items and [PROGRESS.md](PROGRESS.md) for the latest verified state.

## Specification layout

See [docs/README.md](docs/README.md) for the full navigation. In brief:

| Path | Contents |
| --- | --- |
| [`docs/vision/`](docs/vision/) | Product vision and shared design foundations |
| [`docs/technical-contract.md`](docs/technical-contract.md) | Technical stack, multirate simulation, spatial and art contracts |
| [`docs/execution/`](docs/execution/) | Delivery order, agent execution protocol, exit gates, and all 15 milestone specifications |
| [`docs/discipline/`](docs/discipline/) | Cross-milestone discipline and whole-world sign-off protocol |
| [`docs/validation/`](docs/validation/) | Domain-specific validation matrices |

## Agent working records

These files are maintained by development agents throughout the project (see [execution protocol](docs/execution/execution-protocol.md)):

- [AGENTS.md](AGENTS.md) — Persistent working rules, build/test commands, boundaries
- [TASKS.md](TASKS.md) — Package IDs, dependencies, subtasks, status, evidence
- [ARCHITECTURE.md](ARCHITECTURE.md) — Modules, interfaces, state ownership, save schemas
- [DECISIONS.md](DECISIONS.md) — Dated technical decisions and rationale
- [PROGRESS.md](PROGRESS.md) — Last verified build, completed packages, next actions
- [VALIDATION.md](VALIDATION.md) — Test, integration and playtest evidence
- [BENCHMARKS.md](BENCHMARKS.md) — Performance measurements
- [KNOWN_ISSUES.md](KNOWN_ISSUES.md) — Defects and technical debt

## Status

**Pre-implementation.** No code has been written yet. The first milestone (P01) begins with a repository audit and native build setup.
