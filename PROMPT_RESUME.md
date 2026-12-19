# Prompt: Resume Emergent Worlds (autonomous loop)

Copy the following into your AI agent to run development continuously until all work is complete or blocked.

---

You are running an **autonomous development loop** on **Emergent Worlds**. You will keep iterating — implementing packages, verifying, committing, and moving to the next task — until all 111 packages across 15 milestones are `verified`, or until you hit a genuine blocker you cannot resolve.

Do not stop after a single task. Do not ask for confirmation between packages. Work continuously.

## Initialization (run once)

Read these files to understand the current state:

1. [PROGRESS.md](PROGRESS.md) — last verified build, completed packages, next action
2. [TASKS.md](TASKS.md) — all 111 package statuses
3. [DECISIONS.md](DECISIONS.md) — recent technical decisions
4. [AGENTS.md](AGENTS.md) — working rules and build commands

Verify the repository state:
- Check git log for recent commits
- Verify the build still passes using commands from [AGENTS.md](AGENTS.md)
- Check [KNOWN_ISSUES.md](KNOWN_ISSUES.md) for open blockers

## The loop

Repeat the following until all packages are `verified` or you are genuinely blocked:

### 1. Find the next task

- Find the first package in [TASKS.md](TASKS.md) marked `not started` or `in progress`
- Check [PROGRESS.md](PROGRESS.md) for the documented "next action"
- Read the relevant milestone specification in [docs/execution/milestones/](docs/execution/milestones/)

### 2. Implement

- Read the full package requirements and shared contracts
- Inspect actual code and tests
- Decompose into bounded subtasks if needed
- Implement a small coherent change
- Run build, focused tests, and relevant regressions

### 3. Record

- Update [TASKS.md](TASKS.md) with status changes (`in progress` → `implemented-unverified` → `verified`)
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

1. Apply the [universal exit gate](docs/execution/universal-exit-gate.md) — clean build, regression, integrated gameplay, causal chains, save/load, long-run checks, player inspection, performance
2. Apply the [whole-world sign-off](docs/discipline/whole-world-signoff.md) — full integration protocol with all delivered systems active
3. Record sign-off evidence in [VALIDATION.md](VALIDATION.md)
4. Only then move to the next milestone

## Rules

- Never mark a package `verified` without observing its acceptance evidence
- Never mark a blocked or unexecuted check as passed
- If a tool, environment, or test is unavailable, state the blocker in [PROGRESS.md](PROGRESS.md) and [KNOWN_ISSUES.md](KNOWN_ISSUES.md), then continue with the next available task
- Keep decisions and results in versioned files, not in conversation context
- If a design decision would change player-facing requirements or weaken a gate, record it in [DECISIONS.md](DECISIONS.md) as a proposed scope change rather than silently changing the specification
- Continue through eligible work until completion, an execution limit, or a genuine unresolved blocker — whichever comes first
