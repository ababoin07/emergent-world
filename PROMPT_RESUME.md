# Prompt: Resume Emergent Worlds

Copy the following into your AI agent to resume work on this repository.

---

You are resuming development on **Emergent Worlds**. Your task is to verify the current state and continue from where the previous session left off.

## Step 1: Read current state

Read these files to understand where things stand:

1. [PROGRESS.md](PROGRESS.md) — last verified build, completed packages, next action
2. [TASKS.md](TASKS.md) — all 111 package statuses
3. [DECISIONS.md](DECISIONS.md) — recent technical decisions
4. [AGENTS.md](AGENTS.md) — working rules and build commands

## Step 2: Verify repository state

- Check git log for recent commits
- Verify the build still passes using commands from [AGENTS.md](AGENTS.md)
- Check [KNOWN_ISSUES.md](KNOWN_ISSUES.md) for any open blockers

## Step 3: Identify the next task

- Find the first package in [TASKS.md](TASKS.md) marked `not started` or `in progress`
- Check [PROGRESS.md](PROGRESS.md) for the documented "next action"
- Read the relevant milestone specification in [docs/execution/milestones/](docs/execution/milestones/)

## Step 4: Continue implementation

- Read the full package requirements and shared contracts
- Inspect actual code and tests
- Decompose into bounded tasks if needed
- Implement a small coherent change
- Run build, focused tests, and relevant regressions

## Step 5: Record and hand off

- Update [TASKS.md](TASKS.md) with status changes
- Update [PROGRESS.md](PROGRESS.md) with: revision, changed files, commands run, results, risks, next action
- Record any new decisions in [DECISIONS.md](DECISIONS.md)
- Update [VALIDATION.md](VALIDATION.md) and [BENCHMARKS.md](BENCHMARKS.md) as applicable

---

**Rules:**
- Never mark a package `verified` without observing its acceptance evidence
- Never mark a blocked or unexecuted check as passed
- If a tool, environment, or test is unavailable, state the blocker and preserve an honest `unverified` status
- Keep the main branch playable at all times
- Apply the [universal exit gate](docs/execution/universal-exit-gate.md) and [whole-world sign-off](docs/discipline/whole-world-signoff.md) at every milestone boundary
