# P03 — Spatial components and inhabited structures

**Playable outcome:** Explore and edit functional multi-level buildings and their actual interior spaces.

**Prerequisite:** P02 signed off.

**Work package order:** P03.01 → P03.02 → P03.03 → P03.04 → P03.05 → P03.06 → P03.07.

## P03.01 — Architecture contract and topology

**Player experience:** design or inspire a structure from parts, watch people independently invent and construct alternatives, inspect occupied interiors and see a village transform over time.

This is the largest milestone and the highest-priority technical investment. Implement architecture as a reusable spatial system, not a catalog of finished buildings.

**A. Structural vocabulary and topology.** Model foundation/ground contact, walls, half-walls, corners, openings, doors, windows, columns, beams, floors, ceilings, stairs, ramps, roof surfaces and railings as connected components. Maintain a space/room graph derived from enclosed and accessible geometry, including vertical connectivity and outdoor spaces. Handle shared walls, irregular footprints, courtyards, row houses, multiple storeys, terraces, covered walkways, boundary walls, gates, towers and elevated crossings with the same representation. Complex curves and unrestricted angles are out of scope initially: rectangular/grid-based composition with expressive variations is sufficient. Walls are barriers and doors are traversable connections; a floor may simultaneously be a ceiling for the level beneath. Multi-level pathfinding, access, ownership and depth ordering must agree with topology.

**Package acceptance evidence:** Build connected walls, openings, floors and stairs; reject invalid geometry and maintain depth/picking.

## P03.02 — Material and support model

**B. Materials and abstract structural constraints.** Define composable material properties such as cost, availability, mass class, support capacity, durability, insulation, permeability, combustibility and visual character. Use a simplified support graph and categorical span/load rules to reject invalid structures and model wear or failure; do not build a full engineering solver. Roofs influence weather protection, walls alter enclosure, windows and openings affect light and ventilation, and floor area constrains occupancy. Include terrain compatibility, flooding exposure, maintenance, repair, dismantling and material recovery. Each component has a construction and functional state, not just a sprite.

**Package acceptance evidence:** Distinguish feasible and infeasible structures using documented abstract constraints and material costs.

## P03.03 — Functional rooms, access and occupation

**C. Functional space, occupation and use.** Buildings acquire functions from their arrangement, access, furnishings, environmental suitability and occupants' activities, rather than only from labels. A space can serve as dwelling, store, workshop, meeting room or shared facility, and can change use. Track usable area, storage, privacy, shelter, work surfaces and access to utilities at an appropriate abstraction. People choose destinations based on actual availability and needs. One structure can contain multiple households, businesses or functions. Empty or blocked rooms must not provide services they cannot physically deliver.

**J. Space as a social and environmental cause.** Derive room exposure, accessibility, travel distance, usable area, capacity, privacy, shelter, comfort and opportunities for encounters from actual geometry at game-scale resolution. Shared spaces can encourage interactions; isolation can reduce them. Repeated visits can influence familiarity, trust, teaching and commerce. The same geometry can acquire new uses without rebuilding. Let agents learn reusable spatial motifs and aesthetic preferences (proportion, symmetry, repetition, colors, ornamentation and layout) through practice, copying and local tradition, with material/space trade-offs. Do not equate identical geometry with identical social function. Distinguish private, shared, public and disputed use through a common claim model.

**Package acceptance evidence:** Actual geometry changes access, privacy, shelter and occupation; no building-type lookup is required.

## P03.04 — Staged construction and adaptation

**E. Construction and adaptation.** Plans become spatial reservations and staged tasks. Households and communities acquire or allocate materials, transport them, assign labor, build in a dependency order and occupy safe finished portions. Incomplete work remains visible and resumable. Scarcity can delay construction or induce a cheaper redesign. Extensions preserve compatible existing structures; relocation, demolition and repair have costs. Model neighboring rights and conflicts through simple parcel/usage claims. Buildings evolve instead of being replaced wholesale whenever demand changes.

**Package acceptance evidence:** Reserve actual resources and labor, complete a staged extension and occupy only usable finished areas.

## P03.05 — Architecture tools and rendering

**G. Architecture as gameplay and art.** Give the player a component/plan sketch tool, a preview of feasibility and occupancy, the ability to suggest a layout or place a structure in creative mode, and an autonomous-only mode. The normal simulation must also be able to work without player designs. Add floor and room overlays, support/access indicators, construction progress, building genealogy and roof/cutaway controls. Derive visual geometry from authoritative components; join textures and edges correctly, expose different floor levels and preserve coherent retro pixel-art silhouettes. Use procedurally combined modules for decorative variety; aesthetics must not conceal entrances or accessible routes.

**Package acceptance evidence:** Sketch, preview and inspect geometry and interiors in playable mode.

## P03.06 — Material continuity and remains

**Architectural remains and material continuity.** A building's abandonment, deterioration, partial dismantling, repair, incorporation into another structure and destruction must be represented by ordinary component and material states. Preserve stable identities or explicit lineage links for retained pieces and assemblies. A ruin is a surviving part of a real earlier construction, not a randomly selected ruin sprite. Reuse or redevelopment can obscure an older layout without rewriting its history. Allow inscriptions and embedded objects to be associated with actual surfaces, rooms and construction phases. The visible appearance of remnants follows their surviving geometry, material and condition. Later burial and excavation must reuse this spatial representation.

**Acceptance evidence:** construct an ordinary building, abandon and partially modify it, then demonstrate that its surviving walls and reused components retain their provenance and can be inspected without fabricating a historical structure.

**Package acceptance evidence:** Abandon and alter a real structure; preserve surviving components and their provenance.

## P03.07 — Local coordinate assemblies

**Portable and mobile spatial assemblies (foundation).** Separate an assembly's local coordinate space, connections and occupancy from its placement in the world. The same civilian structural vocabulary must represent fixed shelters, portable workspaces and mobile platforms. Provide stable IDs, local access points, attachment/containment relationships, abstract load and capacity constraints, and explicit ownership and movement state. Preserve occupants, inventory and structural history when a supported assembly moves. Do not copy its contents into the destination or leave duplicate occupants behind. Nested assemblies require bounded containment checks and consistent parent-child transforms; not every structure is mobile. P03–P04 need only deliver a small, playable demonstration of relocation and inspection; general transport operation follows in P10–P11.

**Acceptance evidence:** create two different civilian assemblies from ordinary parts, relocate a supported assembly with its contents and verify occupancy, identity, claims, access and save/reload. An unsupported move must fail without corrupting either topology or resources. Reuse an existing spatial subassembly in a mobile design without creating a dedicated finished-vehicle prefab.

**Package acceptance evidence:** Relocate a supported civilian assembly and verify occupancy, identity and save/reload; reject invalid moves.

**Milestone-specific feature and whole-world demonstration:** Use the same spatial components for an inhabited multi-level building and an extension. Observe actual household use and construction costs, alter access, and inspect surviving remains. Existing autonomous shelter behavior must still work.

Apply the [universal exit gate](../universal-exit-gate.md) and the full [whole-world sign-off](../../discipline/whole-world-signoff.md) protocol before sign-off.

