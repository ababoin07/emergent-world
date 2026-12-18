# ARCHITECTURE.md — Architecture decisions for Emergent Worlds

## Overview

Emergent Worlds separates three concerns:
1. **Authoritative simulation** — the ground truth of the world state
2. **Presentation** — rendering and UI (never modifies simulation state)
3. **Player commands** — user interventions that become simulation commands

## Module structure

```
src/
├── core/           # Fundamental types: IDs, clock, random, geometry
├── sim/            # Simulation systems and scheduler
├── world/          # World state, terrain, spatial queries
├── entities/       # Entity definitions: Person, Animal, Plant, Structure
└── io/             # Save/load, serialization
```

## Core types

### Entity ID
All entities have a stable, unique `EntityId` (u64) that persists across saves.

### Simulation clock
- Authoritative integer tick counter (u64)
- One tick = one unit of simulated time (configurable, e.g., 1 tick = 1 game minute)
- Systems schedule events at future tick deadlines

### Multirate scheduler
- Event queue ordered by due tick
- Systems register update functions with independent cadences
- Elapsed-time integration for continuous quantities
- Deterministic ordering at simultaneous events

## State ownership

| Component | Owner | Notes |
|-----------|-------|-------|
| World state | `World` struct | Single source of truth |
| Terrain | `Terrain` in World | Heightfield with (x, y) grid |
| Entities | `EntityManager` in World | People, animals, plants, structures |
| Event ledger | `EventLog` in World | Append-only history |
| Scheduler | `Scheduler` in Sim | Manages update cadences |

## Save schema

Versioned saves with:
- World seed and generation parameters
- Full entity state
- Scheduler state (pending events)
- Event ledger
- RNG state for deterministic replay

## Scheduler policy

- Rendering: per frame (presentation only, never affects simulation)
- Movement: frequent fixed steps or due events
- Needs (hunger, thirst): elapsed-time integration with threshold events
- Decisions: on task completion or periodic deadline
- Vegetation growth: slower accumulated intervals
- Life events: due events
- Erosion: long intervals with local acceleration
