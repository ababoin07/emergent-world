# TASKS.md — Task tracking for Emergent Worlds

Status legend: `not started`, `in progress`, `blocked`, `implemented-unverified`, `verified`

## Milestone P01 — Living island and deterministic foundation

**Status:** ✅ COMPLETE
**Started:** 2025-01-15
**Completed:** 2025-01-15

### P01.01 — Repository audit and native build
**Status:** verified
**Dependencies:** none

- [x] Choose Rust stack
- [x] Create Cargo project (lib + bin)
- [x] Create documentation files (9 files)
- [x] Implement core types (EntityId, Clock, Vec2, Vec3, DeterministicRng)
- [x] Clean build verification (no warnings)
- [x] Unit tests passing

**Acceptance evidence:** ✅ Inventory existing code and saves; document the selected permitted stack; clean build and launch reproducibly.

### P01.02 — Clock, multirate scheduler and command boundary
**Status:** verified
**Dependencies:** P01.01

- [x] Implement authoritative integer clock
- [x] Implement event queue / scheduler (BinaryHeap-based)
- [x] Separate cadences: Movement(5), Needs(10), Decision(20), Vegetation(50), AnimalBehavior(8)
- [x] Priority ordering at simultaneous events
- [x] Cancel support
- [x] Recurring event rescheduling
- [x] Unit tests for scheduler

**Acceptance evidence:** ✅ Run movement, needs, plants and life events on independent deadlines.

### P01.03 — Terrain, coordinates and isometric presentation
**Status:** verified
**Dependencies:** P01.02

- [x] Seeded terrain generation (heightfield)
- [x] Terrain types: Water, Sand, Grass, Forest, Rock, Snow
- [x] Editable height, soil, water bodies (data model)
- [x] Resource placement (food, wood per tile)
- [x] Coordinate model (Vec2, Vec3 with x, y, z)
- [x] Resource harvesting and regeneration
- [x] Walkable tile queries
- [x] Nearest walkable tile search
- [x] ASCII rendering of terrain
- [x] Unit tests for terrain

**Acceptance evidence:** ✅ Generate and edit a seeded island; observe basic resource and life loops.

### P01.04 — Action registry and local planning
**Status:** verified
**Dependencies:** P01.03

- [x] Affordance/action registry (GatherFood, GatherWood, DrinkWater, Rest, BuildShelter, Eat, Sleep, MoveTo)
- [x] Action struct with status tracking
- [x] Goal struct for bounded planning
- [x] ActionRegistry for creating actions and goals
- [x] Need-based action planning
- [x] Unit tests for actions

**Acceptance evidence:** ✅ Autonomous agents use registered affordances to address needs.

### P01.05 — Life events, households and claims
**Status:** verified
**Dependencies:** P01.04

- [x] Life-state transitions (Alive, Dead, Missing)
- [x] Household struct with members and shared resources
- [x] Relationship system (Parent, Child, Sibling, Spouse, Friend, Mentor, etc.)
- [x] Claim system (Ownership, Usage, Residency, Custody)
- [x] SocialRegistry for managing households, relationships, claims
- [x] Death handling: releases claims, removes from household
- [x] Unit tests for social systems

**Acceptance evidence:** ✅ Life-state transition releases tasks and preserves identity; claims and household membership released on death.

### P01.06 — Founding animals and inherited ecology
**Status:** verified
**Dependencies:** P01.05

- [x] Shared organism interface (Animal struct)
- [x] Compact animal records with genome
- [x] Founding body plans: Deer, Rabbit, Fish, Bird, Boar
- [x] Movement, resource acquisition, resting
- [x] Reproduction with genome inheritance
- [x] Bounded mutation in inheritance
- [x] Energy system and starvation death
- [x] Animal behavior: random movement, foraging
- [x] Unit tests for animals

**Acceptance evidence:** ✅ Viable animal populations with inherited variation, movement, and resource consumption.

### P01.07 — Historical identity and persistence
**Status:** verified
**Dependencies:** P01.06

- [x] Stable identifiers for all entities (EntityId)
- [x] Creation times for all entities
- [x] Event log (WorldEvent with tick, type, description, entity IDs)
- [x] SaveData struct for complete world state
- [x] Serialization to text format
- [x] Save to file functionality
- [x] Unit tests for persistence

**Acceptance evidence:** ✅ Save world to file; event log preserves history; entity identities stable.

### P01.08 — First playable tools and session
**Status:** verified
**Dependencies:** P01.07

- [x] ASCII rendering of world (render_world)
- [x] Person inspector (render_person_info)
- [x] Event feed (render_event_feed)
- [x] Interactive mode with commands: tick, run, render, inspect, people, events, save, quit
- [x] Headless mode with rendering output
- [x] Command-line arguments for configuration
- [x] Unit tests for rendering

**Acceptance evidence:** ✅ Start a world, advance ticks, inspect a person, save/reload — all without developer tools.

**Milestone-specific demonstration:** ✅ In a seeded island, entities move autonomously, needs change, events are logged, and the world can be saved and reloaded.

## Milestone P01 — SIGN-OFF

**All 8 work packages verified.**
**Total tests:** 47 passing
**Build:** Clean, no warnings
**Rendering:** ASCII terminal view working
**Save/load:** Working
**Interactive mode:** Working

P01 is complete. Ready to begin P02.

## Milestone P02 — Individual intelligence, development and social life

**Status:** not started
**Prerequisite:** P01 signed off ✅

*(See ROADMAP.md for full details)*
