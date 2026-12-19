# AGENTS.md — Persistent working rules for Emergent Worlds

## Quick start

- **Fresh start:** Copy [PROMPT_INIT.md](PROMPT_INIT.md) — bootstraps, then loops autonomously.
- **Resume:** Copy [PROMPT_RESUME.md](PROMPT_RESUME.md) — verifies state, then loops autonomously.
- Both run until all packages are `verified` or blocked.

## Project overview

Emergent Worlds is an isometric, retro pixel-art god game with emergent architecture, autonomous agents, ecology, and civilization simulation. This document contains persistent working rules for development agents.

## Normative specification

The complete product specification lives in [`docs/`](docs/). Start with [docs/README.md](docs/README.md) for the specification hub. The specification defines 15 playable milestones (P01–P15) and 111 work packages. All requirements are mandatory unless explicitly marked experimental or optional.

## Build and test commands

<!-- To be filled in after P01.01 repository audit and stack selection -->

## Boundaries

- Use exactly **one** native stack (C++20+/CMake, C17+/CMake, or Rust/Cargo) for all first-party gameplay code. See [technical contract](docs/technical-contract.md).
- No Python, JavaScript, Lua, C# or other secondary languages for gameplay.
- No external game engine, embedded scripting runtime, or runtime generative-AI dependency.
- Declarative data, build configuration, documentation and art files are not gameplay code.

## Execution protocol

Follow [docs/execution/execution-protocol.md](docs/execution/execution-protocol.md) for the full agent protocol. Key points:

1. Audit the actual repository before implementation. Do not assume documents or prior assertions prove implementation.
2. Map existing code to package IDs and mark verified work.
3. Decompose packages into bounded tasks.
4. Implement small coherent changes with tests.
5. Record changes, commands, results, limitations and next work.
6. A package is verified only when its acceptance evidence is observed.

## Status legend

Use these statuses in TASKS.md: `not started`, `in progress`, `blocked`, `implemented-unverified`, `verified`.

Never mark a blocked or unexecuted check as passed. A failing mandatory requirement blocks the milestone even if an isolated demo succeeds.

## Session handoff

At each coherent stopping point, record in [PROGRESS.md](PROGRESS.md): the exact revision, changed files, commands executed and their results, remaining risks, and the next package/subtask. On resumption, verify repository state, read the records, and rerun a minimal baseline check.
