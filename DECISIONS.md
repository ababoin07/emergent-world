# DECISIONS.md — Technical decisions log

## 2025-01-15 — Initial stack selection

**Decision:** Use Rust with Cargo as the implementation stack.

**Alternatives considered:**
- C++20 with CMake: Rejected due to longer development cycles and memory safety concerns
- C17 with CMake: Rejected due to lack of modern tooling and safety features

**Consequences:**
- Strong type system and memory safety without garbage collection
- Excellent tooling (cargo, clippy, rustfmt)
- Good performance for simulation workloads
- Active ecosystem for needed libraries

**Reversal conditions:** If Rust toolchain issues arise or performance targets cannot be met, reconsider C++20.

## 2025-01-15 — Project structure

**Decision:** Separate simulation, presentation, and IO into distinct modules.

**Rationale:** Maintains clean separation between authoritative state and rendering, as required by the technical contract.

## 2025-01-15 — Multirate scheduler design

**Decision:** Use an event queue with integer tick deadlines rather than a universal tick loop.

**Rationale:** Allows different subsystems to update at different cadences while maintaining a single authoritative clock, as required by Section 2 of the roadmap.
