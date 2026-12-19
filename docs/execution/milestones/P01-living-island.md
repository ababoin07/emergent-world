# P01 — Living island and deterministic foundation

**Playable outcome:** Create and edit an island, observe a small self-sustaining community and save it.

**Prerequisite:** existing repository audit starts here.

**Work package order:** P01.01 → P01.02 → P01.03 → P01.04 → P01.05 → P01.06 → P01.07 → P01.08.

## P01.01 — Repository audit and native build

Apply the native implementation contract in the [technical contract](../../technical-contract.md), the execution protocol in the [execution protocol](../execution-protocol.md), and the engineering discipline in the [implementation discipline](../../discipline/README.md)

**Package acceptance evidence:** Inventory existing code and saves; document the selected permitted stack; clean build and launch reproducibly.

## P01.02 — Clock, multirate scheduler and command boundary

**Ecological and scheduling foundation.** Introduce a compact plant record or cohort with lineage ID, inherited trait reference, biomass, age/development stage, location, resource requirements and next due event. Begin with a few viable founding populations, limited food/wood renewal, growth, seed establishment and a simple procedural silhouette tied to traits. No static forest-only flag. Expose a plant/patch inspector and basic resource/vegetation overlay. Implement the multirate scheduler from the [technical contract](../../technical-contract.md) now: separate rendering, movement, needs, decisions, vegetation growth and life events; retain fixed authoritative clock semantics, elapsed-time integration and deterministic saves. Include an early test of a changed food supply waking an agent before its ordinary decision deadline, and plant growth continuing outside the camera. P08–P09 extends this same model rather than replacing it.

**Package acceptance evidence:** Run movement, needs, plants and life events on independent deadlines; wake on changed food; replay and restore queued work.

## P01.03 — Terrain, coordinates and isometric presentation

Implement seeded terrain generation with editable height, soil, water bodies, resources and initial climate. Supply simple vegetation growth, food regeneration and a minimal animal population. Make people autonomous: hunger, thirst, rest, shelter, movement, gathering, basic inventories, relationships, reproduction and aging. Use simple household formation and resource sharing. Agents must respond to changed terrain and resource scarcity rather than execute scripted settlements.

Include provisional shelters built from a handful of the same spatial components intended for P03–P04 (not disposable prefab houses). Introduce stable entities, a basic stockpile, walkable terrain and spatial queries. Establish the coordinate model, projected geometry, camera and layer-aware picking early to avoid a later architecture-driven rewrite.

**Package acceptance evidence:** Generate and edit a seeded island; pick cells and provisional shelter components correctly; observe basic resource and life loops.

## P01.04 — Action registry and local planning

Introduce the first affordance/action registry, bounded goal planning, heterogeneous preferences, local observations and remembered locations, interruption/replanning and real labor/time costs. Provide simple social contacts, shared household claims and teaching by observation. Represent scarce resources explicitly and distinguish what exists from what an agent knows. Even a small isolated community must be able to develop a different pattern of activity without a scripted identity. Introduce spatial connectivity versioning so later landscape changes can invalidate routes and update local knowledge independently.

**Package acceptance evidence:** An autonomous person uses a newly registered valid affordance; stale observations do not reveal remote facts.

## P01.05 — Life events, households and claims

**Life, loss and commitments.** Introduce explicit life-state transitions, stable identity after death, family and care relationships, resource claims, named contacts, ownership and current task commitments. Natural death and non-graphic fictional adverse interpersonal outcomes must use a shared life-event interface. A deceased person no longer acts, owns no active task reservation and remains a historical referent. Dependents, collaborators and households respond to their actual missing support or responsibilities through existing planning and sharing rules. Do not prescribe grief stages or automatic retaliation. The initial implementation can use minimal relationship changes and inheritance; P05–P13 expand the consequences. Add assistance, gifts, apologies and mutual help as ordinary social interactions from the beginning.

**Package acceptance evidence:** Observe ordinary care and resource sharing; a life-state transition releases tasks and preserves identity.

## P01.06 — Founding animals and inherited ecology

**Animal foundation (mandatory).** Establish a shared organism interface and compact animal records: stable identity where individual simulation applies, lineage and genome reference, expressed phenotype, life stage, location, energy and other abstract physiological needs, learned behaviors, and next scheduled events. Start with a small number of viable founding body plans (at least terrestrial and aquatic, with additional locomotion modes introduced as supported). Implement movement, resource acquisition, resting, reproduction, development, mortality and local habitat selection through actual constraints. Animal reproduction uses seeded recombination or another documented lineage-appropriate inheritance mechanism, bounded mutation and viability checks. Include individual memory of recently encountered resources and a simple learned preference updated by experience. Do not assign a fixed behavior script to each named species. Initial animals must coexist with vegetation and people in the first playable sandbox. Keep ecological interactions stylized and non-graphic.

**Early acceptance evidence:** show inherited differences among offspring; phenotype-dependent resource needs or movement; an animal revising a familiar route after an environmental change; finite biomass transfer between organisms and environment; and persistence of an individual or cohort through save/load. Distinguish a missing feature in a founding model from a biological incapacity of all possible lineages. Test independently scheduled movement, energy expenditure and life events without camera-dependent outcomes.

**Package acceptance evidence:** Observe viable animal populations, offspring variation, learned route revision and conserved biomass.

## P01.07 — Historical identity and persistence

**Historical identity foundation.** Give persistent people, settlements, significant artifacts, structures and records stable identifiers, creation times, relevant ownership and location histories, and explicit destruction/loss states. Record the provenance of meaningful changes as they happen, including destruction by environmental processes and movement between holders. The authoritative event ledger is distinct from observations available to agents. Do not retain every trivial object action indefinitely; preserve dependencies and referential integrity under the existing archival and scheduling contract. Add inexpensive timestamped observation records as the substrate for later historical inference.

**Acceptance evidence:** save/reload a world in which an object changes hands and a shelter is abandoned; its identity, surviving material state and relevant historical provenance remain consistent. An agent who never observed the change does not acquire the information automatically.

**Package acceptance evidence:** Transfer an object and abandon a shelter; save and restore provenance without leaking knowledge.

## P01.08 — First playable tools and session

**Player experience:** sculpt a small island, introduce life, watch a community settle, inspect its decisions and alter its circumstances.

Ship god tools for terrain, water and life placement, resource changes and harmless observation experiments; a pause/step/speed system; person and tile inspectors; a concise event feed; seed entry and save/load. Expose useful overlays for food, occupancy and movement. Begin procedural pixel-art rendering, UI feedback and simple audio cues.

**Package acceptance evidence:** Start a world, pause, edit resources, inspect a person and save/reload without developer tools.

**Milestone-specific feature and whole-world demonstration:** In a normal seeded island, change a food source and terrain, observe autonomous movement, shelter and household adjustment, then save/reload. Check actual independent cadences and off-camera plant/animal continuity. Basic inheritance and local decision-making are present; their full depth is P02.

Apply the [universal exit gate](../universal-exit-gate.md) and the full [whole-world sign-off](../../discipline/whole-world-signoff.md) protocol before sign-off.

