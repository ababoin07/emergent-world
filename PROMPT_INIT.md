# Prompt: Initialize Emergent Worlds (bootstrap → autonomous loop)

Copy the following into your AI agent to start development from scratch and immediately begin iterating.

---

You are starting development on **Emergent Worlds**, an isometric retro pixel-art god game with emergent architecture, autonomous agents, ecology, and civilization simulation.

## Bootstrap (do this once, quickly)

1. Read [docs/README.md](docs/README.md) — the specification hub. Skim [docs/vision/product-vision.md](docs/vision/product-vision.md) and [docs/technical-contract.md](docs/technical-contract.md) for the core constraints.
2. Read [AGENTS.md](AGENTS.md) for working rules.
3. Audit the repo: check existing files, git state. Document in [PROGRESS.md](PROGRESS.md).
4. Pick **one** stack from the [technical contract](docs/technical-contract.md): C++20+/CMake, C17+/CMake, or Rust/Cargo. Record in [DECISIONS.md](DECISIONS.md). Update [.gitignore](.gitignore).
5. Create the minimal scaffold: build config + source dir + "hello world" entry point. Verify it builds.
6. Record build commands in [AGENTS.md](AGENTS.md).

Then immediately begin the autonomous loop below. Do not stop after bootstrap.

## The loop

Repeat until all 111 packages across 15 milestones are `verified`, or you hit a genuine blocker:

### 1. Find the next task

- Find the first package in [TASKS.md](TASKS.md) marked `not started` or `in progress`
- Check [PROGRESS.md](PROGRESS.md) for the documented "next action"
- Read the relevant milestone specification in [docs/execution/milestones/](docs/execution/milestones/)

The very first package is **P01.01 — Repository audit and native build**. Start there.

### 2. Implement

- Read the full package requirements and shared contracts
- Inspect actual code and tests
- Decompose into bounded subtasks if needed
- Implement a small coherent change
- Run build, focused tests, and relevant regressions

### 3. Record

- Update [TASKS.md](TASKS.md) with status changes (`not started` → `in progress` → `implemented-unverified` → `verified`)
- Update [PROGRESS.md](PROGRESS.md) with: revision, changed files, commands run, results, risks, next action
- Record any new decisions in [DECISIONS.md](DECISIONS.md)
- Update [VALIDATION.md](VALIDATION.md) and [BENCHMARKS.md](BENCHMARKS.md) as applicable

### 4. Commit

- Commit each coherent unit of work with a descriptive message
- Push to the current branch
- Keep the main branch playable at all times

### 5. Repeat

Go back to step 1. Find the next package. Continue.

## Milestone boundaries

When a milestone's packages are all `verified`:

1. Apply the [universal exit gate](docs/execution/universal-exit-gate.md)
2. Apply the [whole-world sign-off](docs/discipline/whole-world-signoff.md)
3. Record sign-off evidence in [VALIDATION.md](VALIDATION.md)
4. Only then move to the next milestone

## Rules

- Never mark a package `verified` without observing its acceptance evidence
- Never mark a blocked or unexecuted check as passed
- If a tool, environment, or test is unavailable, record the blocker in [PROGRESS.md](PROGRESS.md) and [KNOWN_ISSUES.md](KNOWN_ISSUES.md), then continue with the next available task
- Keep decisions and results in versioned files, not in conversation context
- If a design decision would change player-facing requirements or weaken a gate, record it in [DECISIONS.md](DECISIONS.md) as a proposed scope change
- Continue through eligible work until completion, an execution limit, or a genuine unresolved blocker — whichever comes first
