# AGENTS.md — Persistent working rules for Emergent Worlds

## Project overview

Emergent Worlds is an isometric, retro pixel-art god game with emergent architecture, autonomous agents, ecology, and civilization simulation. This document contains persistent working rules for development agents.

## Tech stack

- **Language:** Rust (stable toolchain)
- **Build system:** Cargo
- **Pattern:** Separate authoritative simulation, presentation, and player commands

## Build and test commands

```bash
# Build the project
cargo build

# Run tests
cargo test

# Run the headless simulation
cargo run --bin emergent-worlds -- --headless --seed 12345

# Run with rendering (when implemented)
cargo run --bin emergent-worlds -- --seed 12345

# Check code
cargo clippy
cargo fmt
```

## Project structure

```
emergent-worlds/
├── src/
│   ├── main.rs          # Entry point
│   ├── lib.rs           # Library root
│   ├── core/            # Core types, IDs, clock
│   ├── sim/             # Simulation systems
│   ├── world/           # World state, terrain
│   ├── entities/        # People, animals, plants
│   └── io/              # Save/load, serialization
├── tests/               # Integration tests
├── ROADMAP.md           # Normative specification
├── TASKS.md             # Task tracking
├── ARCHITECTURE.md      # Architecture decisions
├── DECISIONS.md         # Technical decisions log
├── PROGRESS.md          # Current progress
├── VALIDATION.md        # Test evidence
├── BENCHMARKS.md        # Performance data
└── KNOWN_ISSUES.md      # Known defects
```

## Coding standards

1. **Determinism:** All randomness must use seeded random streams. No `rand::thread_rng()` in simulation code.
2. **Stable IDs:** All entities must have stable, unique identifiers that persist across saves.
3. **Separation of concerns:** Simulation state must be independent of rendering. The renderer never determines game state.
4. **Multirate scheduling:** Different subsystems may update at different cadences on one authoritative clock.
5. **No comments in code** unless absolutely necessary for complex logic.
6. **Error handling:** Use `Result<T, E>` for fallible operations. Never panic in simulation code.

## Git workflow

- Main branch must always be playable
- Create feature branches for new packages
- Commit messages should reference package IDs (e.g., "P01.02: Implement multirate scheduler")
- Run `cargo test` before committing

## Boundaries

- No external game engine
- No embedded scripting runtime
- No runtime generative-AI dependency
- Gameplay code must be in Rust
- Procedural art generation preferred over external assets
