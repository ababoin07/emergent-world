# P08 — Hydrology, erosion and environmental infrastructure

**Playable outcome:** Change waterways and observe real geographic, architectural and economic consequences.

**Prerequisite:** P07 signed off.

**Work package order:** P08.01 → P08.02 → P08.03 → P08.04 → P08.05 → P08.06 → P08.07.

## P08.01 — Hydrology, climate and baseline ecological fields

**Player experience:** alter water, climate or terrain and observe the resulting ecological, economic and architectural adaptation.

Expand the terrain model to finite or conservatively approximated surface water, springs, rivers, seas, rainfall, temperature, seasons, soil fertility, erosion/deposition with topology-changing consequences, plant succession, seed dispersal, wild and domesticated animals, wildfire and recovery. Use coarse-grained fields and simple species traits where detailed individual simulation has low player value. Include environmental shocks as optional sandbox events, with clear consequences; do not build separate complex volcano, seismic or atmospheric simulators before the core loop is proven.

**Package acceptance evidence:** Track seasonal water and soil changes and document conservation tolerances; retain existing ecological loops.

## P08.02 — Erosion, deposition and topology

**Geological and geographic contingency (mandatory, not cosmetic).** Model erosion, deposition, soil movement, changing banks, sediment accumulation and occasional terrain shifts as coarse but persistent changes to the authoritative heightfield and surface-water network. Maintain conservation or explicitly documented boundary sources/sinks; preserve directional flow and thresholds for connectivity. Use slower environmental ticks, active regions and aggregated changes, not a particle-scale geology solver. Changes must be able to reshape a crossing, alter a shoreline, interrupt a path, isolate an inhabited region or reconnect previously separated land. Require believable time scales configurable for sandbox experiments. Do not trigger a technology bonus or a special isolation event: loss of contact must follow from actual changes in connectivity, travel and information.

**Package acceptance evidence:** Change actual authoritative terrain and sediment state, not just visuals.

## P08.03 — Connectivity, isolation and reconnection

**Isolation, fragmentation and reconnection.** Treat accessible land/water/vertical routes as a dynamic graph with versioned connectivity; an invalidated crossing must affect planned journeys, deliveries, migration and contact. Account for all available communication modes: a blocked land connection alone is not total isolation if another route is usable. Isolated populations continue to learn, build, exchange locally and adapt using their actual resources and knowledge. Distinct trajectories may emerge from local selection, drift, scarcity and retained traditions, but isolation may also cause stagnation, abandonment or convergence. Reconnection enables delayed diffusion, hybridization, trade and conflicting interpretations of the past. Local maps become stale and are corrected through observation and communication. Show the player old and new maps, connectivity components and the history of contact.

**Package acceptance evidence:** A changing crossing invalidates routes and delays access; recovery uses actual viable links.

## P08.04 — Environmental infrastructure and adaptation

Integrate environmental infrastructure into the component model: channels, irrigation, ditches, embankments, dams, dikes, bridges, crossings, water storage, terraces, paths and mills. Their placement and condition influence accessibility, resource production or water behavior. Settlements may propose infrastructure as collective projects when an environmental bottleneck persists, with feasibility checks, cost sharing and ongoing maintenance. Keep engineering abstract and game-scale.

Deepen architectural adaptation: buildings and streets respond to topography, changing water levels, seasonal needs, material deterioration and fire risk. Communities can renovate, change construction preferences, shift activities, relocate or reuse abandoned structures. Add a water/soil overlay, seasonal timeline and a before/after comparison. Make environmental systems update at suitable frequencies without changing the player-visible cause and effect.

**Package acceptance evidence:** A supported civilian infrastructure changes a real flow or route; buildings and residents adapt.

## P08.05 — Burial and sparse stratigraphic state

**Geological burial, stratigraphy and exposure.** Couple sediment deposition, erosion, soil accumulation, vegetation succession, abandoned construction and redevelopment to the persistence and accessibility of remains. Record sparse stratigraphic units only where meaningful, with actual depositional and disturbance relationships, not a complete geological simulation. Burial may protect or damage objects depending on context; erosion may reveal, move or destroy them; rebuilding may cut or mix older deposits. Track the location and condition of retained evidence as it changes. Preserve relative ordering when supported, allow uncertainty and mixed deposits, and do not infer that deeper always means older. Agents may encounter surface clues or expose remains during ordinary digging, construction or environmental changes. Support limited, abstract investigation and removal of deposit material under existing work/resource rules, with provenance of finds and changes to context. Extensive underground navigation, detailed taphonomy and real-world excavation instruction are unnecessary.

**Acceptance evidence:** let actual landscape change bury a surviving structure or artifact and subsequently expose it, or reveal it through a supported excavation action. Verify that deposits, material budgets, access, condition and context remain consistent. Compare a paired run with different erosion or sediment conditions; preservation and accessibility should differ for explainable reasons, without forcing a discovery.

**Package acceptance evidence:** Real deposition buries a surviving object or structure and later exposes it or permits supported excavation.

## P08.06 — Environmental work and civilian machines

**Environmental work and civilian infrastructure.** Couple abstract renewable environmental work availability to actual local conditions such as water flow or wind exposure, with capacities, variability and finite transfer budgets. Allow civilian installations to use such availability for supported production and infrastructure functions. Integrate with hydrology, terrain changes, vegetation, property, accessibility and maintenance; an altered river or obsolete installation can change the feasibility of an existing industrial district. Civilian resource networks must have real spatial connectivity, storage where appropriate, losses or costs consistent with their abstraction, and visible dependencies. A resource interruption must propagate to affected civilian work without requiring an unrelated global reset. No detailed physics or fixed energy technology tree is required.

**Acceptance evidence:** compare otherwise equivalent worlds with a controlled change to environmental availability or access. Verify changes in civilian machine operation, production, labor or resource allocation, and subsequent adaptation where feasible. Test low and high availability, a disconnected dependency, an abandoned installation, a finer scheduling reference and save/reload during an interruption. Do not require industrialization in every seed.

**Package acceptance evidence:** Compare controlled environmental changes and resulting machine availability, production and maintenance.

## P08.07 — Localized climate and geological shocks

Introduce optional-in-occurrence but mandatory-to-support localized drought, freeze, ground disturbance and fictional meteorite deposition events as seeded environmental processes, not scripted punishment or guaranteed historical milestones. Use bounded footprints, durations, recurrence distributions and actual changes to relevant fields: moisture, temperature, terrain, water access, vegetation, building condition, sediment or available material deposits, as supported. A geological event can expose or introduce a finite atypical material resource using P05.10. Record material sources and sinks explicitly; do not generate resources through unexplained accounting. No detailed impact or destructive physics is necessary. Ordinary agents learn consequences through observation and communication, revise civilian plans and may adapt or migrate. P10 and P12 extend these consequences to displacement and receiving institutions. Validate quiet worlds as well as controlled seeded shocks, compare affected and unaffected regions, check long-term recovery or persistent changes, and preserve events across save/load.

**Package acceptance evidence:** A seeded local shock changes actual fields or deposits; resulting resources and disruptions remain traceable.

**Milestone-specific feature and whole-world demonstration:** Show a changing river or landscape affecting routes, occupancy and production; inspect the actual sediment and buried evidence. Test slow erosion and fast movement in the same world, with finer-reference comparisons.

Apply the [universal exit gate](../universal-exit-gate.md) and the full [whole-world sign-off](../../discipline/whole-world-signoff.md) protocol before sign-off.

