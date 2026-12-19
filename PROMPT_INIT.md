# Prompt: Initialize Emergent Worlds

Copy the following into your AI agent to begin work on this repository from scratch.

---

You are starting development on **Emergent Worlds**, an isometric retro pixel-art god game with emergent architecture, autonomous agents, ecology, and civilization simulation.

## Step 1: Read the specification

Read these files in order:

1. [docs/README.md](docs/README.md) — the specification hub
2. [docs/vision/product-vision.md](docs/vision/product-vision.md) — product vision and non-negotiable design rules
3. [docs/technical-contract.md](docs/technical-contract.md) — technical stack requirements
4. [docs/execution/execution-protocol.md](docs/execution/execution-protocol.md) — how to work through packages
5. [AGENTS.md](AGENTS.md) — persistent working rules

## Step 2: Audit the repository

- Check what files and code already exist
- Verify the current git state and branch
- Document findings in [PROGRESS.md](PROGRESS.md)

## Step 3: Select the implementation stack

Choose exactly **one** stack from the [technical contract](docs/technical-contract.md):

- C++20+ with CMake + Make
- C17+ with CMake + Make
- Rust (stable) with Cargo

Record the decision in [DECISIONS.md](DECISIONS.md). Update [.gitignore](.gitignore) to match the chosen stack.

## Step 4: Set up the project scaffold

Create the minimal project structure for your chosen stack:
- Build configuration file (CMakeLists.txt, Cargo.toml, or Makefile)
- Source directory with a minimal "hello world" entry point
- Verify it builds cleanly

## Step 5: Begin P01.01

Read [docs/execution/milestones/P01-living-island.md](docs/execution/milestones/P01-living-island.md) and start package **P01.01 — Repository audit and native build**.

Update [TASKS.md](TASKS.md) to mark P01.01 as `in progress`.

## Step 6: Establish baseline

- Ensure clean build passes
- Record build commands in [AGENTS.md](AGENTS.md)
- Update [PROGRESS.md](PROGRESS.md) with the verified state
- Mark P01.01 as `verified` in [TASKS.md](TASKS.md) only when acceptance evidence is observed

---

**Rules:**
- Never mark a package `verified` without observing its acceptance evidence
- Keep the main branch playable at all times
- Record all decisions in [DECISIONS.md](DECISIONS.md)
- Update [PROGRESS.md](PROGRESS.md) at every coherent stopping point
