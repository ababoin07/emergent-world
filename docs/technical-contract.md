# 2. Technical and visual contract

### Implementation

Choose exactly **one** of the following stacks for all first-party engine, simulation, rendering, UI, executable tools and gameplay code:

| Language | Build system |
| --- | --- |
| C++ (prefer C++20 or later) | CMake configured with a Makefile generator, built with Make (or a maintained native Makefile) |
| C (prefer C17 or later) | CMake configured with a Makefile generator, built with Make (or a maintained native Makefile) |
| Rust (stable toolchain) | Cargo |

Do not implement gameplay in Python, JavaScript, Lua, C# or another secondary language. Declarative data, standard build configuration, documentation and art files are not gameplay code. Avoid an external game engine, embedded scripting runtime or runtime generative-AI dependency. Small native libraries or Rust crates for windowing, input, graphics, audio, serialization and testing are allowed; keep their selection minimal and document their licenses. Prefer a rendering path that does not require maintaining a separate custom shader language. The existing project's stack may be retained if it meets this contract; otherwise choose one stack before implementation, not three parallel ports.

Maintain a separation between authoritative simulation, presentation and player commands. The renderer must never determine game state. Use stable IDs, seeded random streams, ordered updates, an authoritative integer simulation clock with independently scheduled subsystem updates, and versioned saves. Reproducibility is required within a supported build and execution configuration; cross-platform bitwise determinism is not assumed. Make a headless simulation runner and deterministic replay available early. Keep tests and tools in the chosen language.

### Multirate simulation and causal scheduling (mandatory from P01)

**A single authoritative simulation time does not imply a single update frequency.** Schedule systems, entities and individual processes according to their characteristic timescale, current state, urgency, dependencies and measured cost. Separate rendering and animation from simulation time. Never use rendered frame counts, camera distance alone, or host wall-clock speed to determine biological or social outcomes. Pause stops authoritative progression; a step advances documented simulation time; speed controls the amount of simulated time requested per real second. A slower computer may achieve lower throughput, not silently change the rules.

**Implementation reminder — tick rates are independently selectable at every level.** For example, an NPC may update movement frequently, integrate hunger and thirst from elapsed simulated time at slower intervals or due thresholds, and reconsider a long-term project only when necessary. Erosion may normally run at a much lower cadence than movement, with local finer updates during significant environmental changes. Machine state transitions, plant growth, animal behavior, and historical research likewise need not use the same cadence. Rates may differ between instances of the same process, provided the approximation preserves relevant causal effects within documented tolerances. These examples are not fixed numerical requirements. Use profiling and reference tests to choose and revise cadences throughout development, rather than adopting a universal tick rate by convenience.

Use a deterministic event queue, staggered jobs, integer tick deadlines or equivalent scheduling. Continuous quantities may be integrated over elapsed simulation time, with analytically computed threshold events where feasible; discontinuities such as eating, birth, terrain edits, a blocked route or a change in water supply invalidate affected estimates immediately or within a documented bounded latency. An agent's hunger, movement, memory consolidation and creative search need not share a cadence. Integrate hunger against actual elapsed time and activity, update upon consuming food, and schedule a decision before a relevant need threshold; do not make a person eat merely because a global tick arrived. Slow processes must accumulate change rather than disappear between updates.

| Process | Scheduling principle (illustrative, tune against simulated time and tests) |
| --- | --- |
| Rendering / animation | Per displayed frame, interpolate committed simulation states without changing them. |
| Movement and local occupancy | Relatively frequent fixed steps or due movement events; react to topology changes. |
| Hunger, thirst, fatigue | Integrate elapsed time; stagger evaluation and wake on relevant thresholds or changes. |
| Familiar tasks and deliberation | On task completion, meaningful interruption or periodic deadline; distinct budgets. |
| Creative search and scientific projects | Resumable, bounded jobs spanning multiple simulation steps; charge time and resources. |
| Social contacts, commerce and institutions | Contact, delivery, commitment and decision events plus periodic reconciliation. |
| Surface water | Local active-region updates, stability-controlled substeps where required by the solver. |
| Plant growth and soil exchange | Slower accumulated intervals, sensitive to water, season and disturbance events. |
| Seed dispersal, reproduction and phenology | Due events, seasonal windows and batched viable cohorts. |
| Erosion, sediment and terrain evolution | Longer accumulated intervals, with local acceleration during significant flow or disturbance; commit topology changes and invalidate dependents. |
| Aging, demographic turnover and archives | Due life events, slower maintenance and compaction jobs. |

Document units, cadence, maximum staleness, wake-up triggers, numerical tolerances and dependencies per subsystem. Avoid tying rates to arbitrary real seconds; calibrate in game minutes/days/seasons or other explicit simulation units. Use stable ordering and tie-breaking at simultaneous events, reproducible random streams, transactional or phase-consistent state updates and conservative cross-rate exchanges. Where coupled systems require tighter integration, substep together or exchange accumulated fluxes at safe synchronization boundaries; never double count a resource or skip a crossing threshold. Bound catch-up work and report backlog/achieved simulation speed rather than dropping consequential updates. Persist timestamps, fractional accumulators, due events, random state, and resumable jobs in saves. Profile update counts, costs, maximum latency and numerical error. Camera position may alter sprite detail but cannot suspend an off-screen ecosystem or society. A lower-frequency approximation must pass causal and quantitative comparisons against a finer reference; use adaptive resolution only when the error is acceptable and record its limits.

**Dynamic system scheduling.** Use explicit elapsed simulation time, typed state transitions and due events for civilian machines, vehicles, inventories, resource flow and maintenance. Recompute connectivity when a component or access link changes; integrate slow consumption and wear at suitable intervals, and wake affected jobs when a dependency changes. Schedule bounded work per subsystem independently of render frames and camera position. For tightly coupled flows, use a documented consistent ordering or a bounded local solver; detect unresolved cycles and report failure rather than creating resources or silently skipping effects. Keep event queues, reservations and in-flight work serializable. Compare coarse schedules with finer reference schedules, including interruption, restart and speed changes.

### Spatial model and presentation

- Render a **retro pixel-art isometric** world with crisp nearest-neighbor sampling, pixel-aligned drawing, restrained palettes, readable silhouettes, consistent lighting and a coherent visual scale. Use minimal, legible animation. Avoid photorealism, modern high-resolution painted sprites and visual noise.
- Isometric projection is a view, not a limitation of the world model. Use integer grid coordinates `(x, y, z)` with logical vertical layers. Terrain is a heightfield with sparse occupancy above and, where supported, below its surface. Do not allocate a dense 3D world or require a general voxel physics engine.
- Represent walls and openings on cell edges; floors, roofs and ceilings on horizontal faces; supports, stairs, ramps and furniture as compatible components. Each occupied space may have multiple distinct levels. Use geometry-aware picking and depth ordering for multi-cell and multi-storey objects, not a simple global screen-y sort.
- Provide floor selection, roof fading or removal, transparent foreground walls, section/cutaway views and interior selection. Support camera pan, zoom and map inspection; additional view rotations are optional and must not compromise sprite readability or picking.

**Architectural resolution and scale.** Keep coarse terrain cells and the logical vertical model. Where useful, permit integer subcell positions for thin walls, columns, openings, furniture and facade details; expose a consistent conversion between navigation, occupancy, construction and rendering. Fine detail is allocated only where present. Start with a single consistent orthogonal spatial vocabulary. Curved forms, non-orthogonal orientations and extensive underground construction are stretch goals, not reasons to compromise the core spatial system. Validate selection and navigation at every supported scale.

**Sparse archaeological space.** Add a sparse record of meaningful subsurface deposits and buried structures at affected coordinates. A deposit has a vertical interval or ordering, material and formation history, links to contained or intersecting evidence, and accessibility. Extend the existing heightfield, local occupancy and section-view systems; do not allocate a dense underground volume. Distinguish an optional extensive navigable underground building system from the required limited representation of buried remains and their exposure or excavation. Where strata are disturbed or mixed, preserve that uncertainty rather than inventing a clean chronological sequence.

### Art and asset policy

**Prefer no external assets, no handcrafted whole-building sprites and no asset pack dependency.** Generate architecture and terrain procedurally from small reusable primitives: material palettes, edge and corner rules, facade modules, roof surfaces, textures, shading masks and simple pixel motifs. Generate people, equipment and vegetation through compatible layers and parameterized silhouettes. Cache generated sprites or geometry where useful. A visual variant must be reproducible from its parameters, not stored as a separate bespoke object.

Assets are permitted when they materially improve readability or aesthetics: a font, small interface icons, sound samples, tiny texture tiles, sprite parts, masks or palette references are reasonable. Keep them licensed, optional or replaceable where practical. They must participate in the same combinatorial system: for example, a window module should fit multiple materials, wall arrangements and building styles. Do not implement architectural diversity by importing hundreds of complete houses, castles or monuments. Do not require runtime AI generation for art or world simulation. Document any third-party asset and its license.



