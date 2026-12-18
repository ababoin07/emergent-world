# Emergent Worlds — Open-Ended Development Roadmap

Revision 15 · Unified normative specification · 15 playable milestones · 111 work packages

> An isometric, retro pixel-art god game in which living landscapes, autonomous people, architecture, technology and societies generate their own history. Working title only.

## 1. Product vision

The player creates or discovers a world, watches it develop, investigates its inhabitants and intervenes when curiosity strikes. There is no mandatory victory condition. A world should be worth observing even without intervention, and the player's actions should produce consequences worth following.

The central differentiator is **emergent architecture**: settlements are not collections of prefabricated houses selected from a technology tree. People discover construction techniques, design structures from reusable components, build them with available materials, occupy and adapt them, and transmit the resulting architectural knowledge. Cities physically embody their history.

The target experience is a single-player sandbox with a continuous loop: imagine → intervene → observe → understand → experiment again. Optional scenarios provide starting conditions and questions rather than scripted historical outcomes.

### Non-negotiable design rules

- **Independent and adaptive tick rates (mandatory):** one authoritative clock is not one universal update rate. Each subsystem, entity, and process within an entity may use a different fixed, adaptive, or event-driven cadence whenever appropriate.
- **Observable fictional battles (mandatory from P12):** use WorldBox as a minimum reference for the recognizable, animated on-map presentation of fictional confrontations.
- **Playable increments:** each milestone ends in a complete, launchable game with a meaningful observation or intervention loop; no multi-month engine-only phase.
- **Whole-world validation:** a milestone is not complete merely because its individual systems pass their own tests.
- **Combinatorial content:** prefer shared rules, material properties, topology, agent needs and reusable components to lists of special cases.
- **Explainable emergence:** events have causes; the player can inspect decisions, relationships, provenance and changes without reading debug logs.
- **Architecture first:** prioritize spatial construction, autonomous design, functional buildings, urban development and visible architectural history.
- **Bounded simulation, not bounded creativity:** approximate processes at the appropriate scale, preserving their causal consequences.
- **No mandatory grind:** provide pause, speed control, meaningful tools, readable notifications and flexible observation.

## 2. Technical and visual contract

### Implementation

Choose exactly **one** of the following stacks for all first-party engine, simulation, rendering, UI, executable tools and gameplay code:

| Language | Build system |
| --- | --- |
| C++ (prefer C++20 or later) | CMake configured with a Makefile generator, built with Make |
| C (prefer C17 or later) | CMake configured with a Makefile generator, built with Make |
| Rust (stable toolchain) | Cargo |

**Selected stack: Rust (stable toolchain) with Cargo.**

Do not implement gameplay in Python, JavaScript, Lua, C# or another secondary language. Avoid an external game engine, embedded scripting runtime or runtime generative-AI dependency. Small native libraries or Rust crates for windowing, input, graphics, audio, serialization and testing are allowed; keep their selection minimal and document their licenses.

Maintain a separation between authoritative simulation, presentation and player commands. The renderer must never determine game state. Use stable IDs, seeded random streams, ordered updates, an authoritative integer simulation clock with independently scheduled subsystem updates, and versioned saves. Reproducibility is required within a supported build and execution configuration.

### Multirate simulation and causal scheduling (mandatory from P01)

A single authoritative simulation time does not imply a single update frequency. Schedule systems, entities and individual processes according to their characteristic timescale, current state, urgency, dependencies and measured cost. Separate rendering and animation from simulation time. Never use rendered frame counts, camera distance alone, or host wall-clock speed to determine biological or social outcomes.

Use a deterministic event queue, staggered jobs, integer tick deadlines or equivalent scheduling. Continuous quantities may be integrated over elapsed simulation time, with analytically computed threshold events where feasible; discontinuities such as eating, birth, terrain edits, a blocked route or a change in water supply invalidate affected estimates immediately or within a documented bounded latency.

### Spatial model and presentation

- Render a **retro pixel-art isometric** world with crisp nearest-neighbor sampling, pixel-aligned drawing, restrained palettes, readable silhouettes, consistent lighting and a coherent visual scale.
- Isometric projection is a view, not a limitation of the world model. Use integer grid coordinates `(x, y, z)` with logical vertical layers. Terrain is a heightfield with sparse occupancy above and, where supported, below its surface.
- Represent walls and openings on cell edges; floors, roofs and ceilings on horizontal faces; supports, stairs, ramps and furniture as compatible components.

### Art and asset policy

Prefer no external assets, no handcrafted whole-building sprites and no asset pack dependency. Generate architecture and terrain procedurally from small reusable primitives. Assets are permitted when they materially improve readability or aesthetics: a font, small interface icons, sound samples, tiny texture tiles, sprite parts, masks or palette references are reasonable.

## 3. Development plan — fifteen playable milestones

This document is the single authoritative product specification and execution plan. The only milestones are P01–P15. All requirements are mandatory unless explicitly identified as experimental or optional.

### 3.1 Delivery order and dependencies

The plan defines 111 work packages across 15 successive playable milestones. Each milestone depends on the signed-off preceding milestone; P01 starts with the repository audit. Within a milestone the listed package order is the default dependency order. After audit, agents may document explicit interface dependencies and parallelize independent tasks, provided no prerequisite or gate is skipped. Do not start a later milestone until the preceding milestone has passed. Keep the main branch playable.

### 3.2 Execution protocol for autonomous development agents

Before implementation, audit the actual repository and establish baseline evidence. Maintain the following repository records:

| Record | Purpose |
| --- | --- |
| `ROADMAP.md` | This normative specification and active execution plan. |
| `AGENTS.md` | Persistent working rules, build/test commands, boundaries and handoff protocol. |
| `TASKS.md` | Package IDs, actual dependencies, subtasks, status, evidence links and blockers. |
| `ARCHITECTURE.md` | Current modules, interfaces, state ownership, save schemas and scheduler policy. |
| `DECISIONS.md` | Dated technical decisions, alternatives, consequences and reversal conditions. |
| `PROGRESS.md` | Last verified build/commit, completed package, open work, next action. |
| `VALIDATION.md` | Automated, integration and manual playtest evidence; seeds, commands and outcomes. |
| `BENCHMARKS.md` | Hardware, workload, build, simulated time, cadence, costs and comparable results. |
| `KNOWN_ISSUES.md` | Reproducible defects, severity, technical debt and deferred experimental scope. |

For every package: (1) read its full package requirements and shared contracts; (2) inspect actual code and tests, determine explicit prerequisites and interfaces; (3) decompose further into bounded implementation tasks where necessary; (4) implement a small coherent change; (5) execute the actual build, focused tests and relevant regressions; (6) integrate persistence, observation and timing where applicable; (7) record commit, commands, results, limitations and next work. A package is verified only when its acceptance evidence is observed, not when files or tests merely exist. Use `not started`, `in progress`, `blocked`, `implemented-unverified`, or `verified`. Never mark a blocked or unexecuted check passed.

### 3.3 Universal exit gate — required at P01 through P15

Every milestone ends in a launchable, playable vertical slice, even if its contribution is primarily internal. Run Section 4C in full for every milestone. At minimum: clean build; focused tests and cumulative regression; normal integrated gameplay with every delivered mandatory feature enabled; an actual cross-system causal chain; a controlled comparison and failure/recovery test; save/load and replay under supported conditions; appropriate long-run checks; player-facing inspection; and measured performance on documented workloads. Record seeds, commands, build/commit and results.

### 3.4 Milestones and work packages

#### P01 — Living island and deterministic foundation

**Playable outcome:** Create and edit an island, observe a small self-sustaining community and save it.

**Prerequisite:** existing repository audit starts here.

**Work package order:** P01.01 → P01.02 → P01.03 → P01.04 → P01.05 → P01.06 → P01.07 → P01.08.

##### P01.01 — Repository audit and native build

Apply the native implementation contract in Section 2, the execution protocol in Section 3.2, and the engineering discipline in Section 4.

**Package acceptance evidence:** Inventory existing code and saves; document the selected permitted stack; clean build and launch reproducibly.

##### P01.02 — Clock, multirate scheduler and command boundary

**Ecological and scheduling foundation.** Introduce a compact plant record or cohort with lineage ID, inherited trait reference, biomass, age/development stage, location, resource requirements and next due event. Begin with a few viable founding populations, limited food/wood renewal, growth, seed establishment and a simple procedural silhouette tied to traits. Implement the multirate scheduler from Section 2 now: separate rendering, movement, needs, decisions, vegetation growth and life events; retain fixed authoritative clock semantics, elapsed-time integration and deterministic saves. Include an early test of a changed food supply waking an agent before its ordinary decision deadline, and plant growth continuing outside the camera.

**Package acceptance evidence:** Run movement, needs, plants and life events on independent deadlines; wake on changed food; replay and restore queued work.

##### P01.03 — Terrain, coordinates and isometric presentation

Implement seeded terrain generation with editable height, soil, water bodies, resources and initial climate. Supply simple vegetation growth, food regeneration and a minimal animal population. Make people autonomous: hunger, thirst, rest, shelter, movement, gathering, basic inventories, relationships, reproduction and aging. Use simple household formation and resource sharing. Agents must respond to changed terrain and resource scarcity rather than execute scripted settlements.

Include provisional shelters built from a handful of the same spatial components intended for P03–P04 (not disposable prefab houses). Introduce stable entities, a basic stockpile, walkable terrain and spatial queries. Establish the coordinate model, projected geometry, camera and layer-aware picking early to avoid a later architecture-driven rewrite.

**Package acceptance evidence:** Generate and edit a seeded island; pick cells and provisional shelter components correctly; observe basic resource and life loops.

##### P01.04 — Action registry and local planning

Introduce the first affordance/action registry, bounded goal planning, heterogeneous preferences, local observations and remembered locations, interruption/replanning and real labor/time costs. Provide simple social contacts, shared household claims and teaching by observation. Represent scarce resources explicitly and distinguish what exists from what an agent knows. Even a small isolated community must be able to develop a different pattern of activity without a scripted identity. Introduce spatial connectivity versioning so later landscape changes can invalidate routes and update local knowledge independently.

**Package acceptance evidence:** An autonomous person uses a newly registered valid affordance; stale observations do not reveal remote facts.

##### P01.05 — Life events, households and claims

**Life, loss and commitments.** Introduce explicit life-state transitions, stable identity after death, family and care relationships, resource claims, named contacts, ownership and current task commitments. Natural death and non-graphic fictional adverse interpersonal outcomes must use a shared life-event interface. A deceased person no longer acts, owns no active task reservation and remains a historical referent. Dependents, collaborators and households respond to their actual missing support or responsibilities through existing planning and sharing rules.

**Package acceptance evidence:** Observe ordinary care and resource sharing; a life-state transition releases tasks and preserves identity.

##### P01.06 — Founding animals and inherited ecology

**Animal foundation (mandatory).** Establish a shared organism interface and compact animal records: stable identity where individual simulation applies, lineage and genome reference, expressed phenotype, life stage, location, energy and other abstract physiological needs, learned behaviors, and next scheduled events. Start with a small number of viable founding body plans (at least terrestrial and aquatic, with additional locomotion modes introduced as supported). Implement movement, resource acquisition, resting, reproduction, development, mortality and local habitat selection through actual constraints. Animal reproduction uses seeded recombination or another documented lineage-appropriate inheritance mechanism, bounded mutation and viability checks. Include individual memory of recently encountered resources and a simple learned preference updated by experience.

**Package acceptance evidence:** Observe viable animal populations, offspring variation, learned route revision and conserved biomass.

##### P01.07 — Historical identity and persistence

**Historical identity foundation.** Give persistent people, settlements, significant artifacts, structures and records stable identifiers, creation times, relevant ownership and location histories, and explicit destruction/loss states. Record the provenance of meaningful changes as they happen, including destruction by environmental processes and movement between holders. The authoritative event ledger is distinct from observations available to agents.

**Package acceptance evidence:** Transfer an object and abandon a shelter; save and restore provenance without leaking knowledge.

##### P01.08 — First playable tools and session

**Player experience:** sculpt a small island, introduce life, watch a community settle, inspect its decisions and alter its circumstances.

Ship god tools for terrain, water and life placement, resource changes and harmless observation experiments; a pause/step/speed system; person and tile inspectors; a concise event feed; seed entry and save/load. Expose useful overlays for food, occupancy and movement. Begin procedural pixel-art rendering, UI feedback and simple audio cues.

**Package acceptance evidence:** Start a world, pause, edit resources, inspect a person and save/reload without developer tools.

**Milestone-specific feature and whole-world demonstration:** In a normal seeded island, change a food source and terrain, observe autonomous movement, shelter and household adjustment, then save/reload. Check actual independent cadences and off-camera plant/animal continuity. Basic inheritance and local decision-making are present; their full depth is P02.

Apply the universal exit gate in Section 3.3 and the full Section 4C protocol before sign-off.

#### P02 — Individual intelligence, development and social life

**Playable outcome:** Follow distinct individuals, learned habits and family histories across generations.

**Prerequisite:** P01 signed off.

**Work package order:** P02.01 → P02.02 → P02.03 → P02.04 → P02.05 → P02.06 → P02.07.

*(Full details for P02–P15 available in the complete ROADMAP_OPEN_ENDED_V15.md specification)*
