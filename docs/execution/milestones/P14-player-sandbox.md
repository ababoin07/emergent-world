# P14 — Complete player sandbox and causal exploration

**Playable outcome:** Play the full sandbox with clear inspection, history, ecological and industrial tools.

**Prerequisite:** P13 signed off.

**Work package order:** P14.01 → P14.02 → P14.03 → P14.04 → P14.05 → P14.06.

## P14.01 — God interface, controls and first-session polish

**Player experience:** start an understandable world in minutes, create experiments, follow surprising stories for as long as desired and share a reproducible seed or scenario.

Refine the god interface throughout the sandbox: brush size and strength, selection, placement and removal, undo for supported world-editing commands (not arbitrary reversal of autonomous history), person/settlement follow modes, optional close observation or possession if the core loop supports it, time controls, world rules, overlays, scenario presets, bookmarks and experiment comparison. Make player interventions causal and inspectable. Provide a creative construction mode using the same component model as autonomous architecture. Include optional challenges such as observing two isolated settlements or comparing construction under different material constraints, without mandatory objectives.

Improve retro pixel-art clarity, procedural visual variety, UI hierarchy, accessibility, tooltips, onboarding and lightweight audio feedback. Use clear silhouettes and adjustable UI scale, color-independent overlay cues and sensible defaults. Add a seed browser or local scenario sharing, versioned saves, useful error messages and exportable summaries of world history. No network service, multiplayer, mod marketplace or runtime AI is required for release.

**Package acceptance evidence:** An external tester starts, navigates, intervenes and understands feedback without developer help.

## P14.02 — Biographies, relationships and causal archive

Extend the player-facing story browser with kinship and chosen-family views, mentors and apprentices, biographies, lineage of significant objects, links from important personal events to family and institutional consequences, and separate views for confirmed history and reported beliefs. Add aggregate charts for sector investments, education/access to learning, distribution of acquired skills, wealth/resource access, and knowledge concentration, without ranking people or cultures by inherent worth. Show why a project was funded or deferred. Let players compare institutional priorities and educational opportunities by changing world conditions, rather than providing breeding, harm-optimization, or targeted violence tools. Include a peaceful-world option and simple controls to reduce or disable abstract conflict while preserving the other simulation systems.

**Historical discovery, causal archives and player experience.** Preserve stable identities, significant event dependencies, invention and belief lineage, genealogy, rights, commitments, geographic changes and institutional revisions. Use compact event deltas, snapshots, shared references and tiered retention. Keep provenance for live dependencies and important historical anchors; retain a documented deterministic replay path when practical. Clearly distinguish recorded fact, reconstructed state, incomplete archives and uncertain attribution. Never manufacture a missing causal link. Provide bookmarks, historical map layers, sortable story threads, person and institution timelines, and notifications based on observable novelty, persistence and cross-system effects rather than scripted events. Let players compare branches from a common save and inspect which differences are attributable to an intervention. Avoid flooding the player with trivial events.

**Acceptance evidence:** a player can follow an unexpected causal chain across generations, distinguish observations from facts, compare two branches, and understand a historical gap; benchmark results expose the cost of the new systems with all earlier systems enabled. Confirm that reduced-frequency or aggregated regions preserve tested causal outcomes within documented tolerances.

Expose a local event's broad state, participating identities, ordinary affiliation, location and actual recorded outcomes using the existing inspector and historical atlas. Allow the observer to follow a participant before and after the event, inspect relevant relationships and later changes in households, commitments and settlement history, and revisit the location as a historical place. Keep factual events separate from incomplete oral accounts and historical interpretation. Use optional, legible zoom-dependent summaries when individual sprites cannot be resolved, without substituting summaries for individual animation at normal close observation. No tactical replay, graphic depiction, harm ranking or operational conflict guidance is required. Peaceful and nonlethal resolutions must remain observable too.

Extend the inspectors and atlas to expose civilian signal delivery and uncertainty, light-dependent ordinary behavior, rare-material origins, name histories, oral accounts versus fact, exile and refugee journeys, and localized fictional battle event summaries and aftermath.

**Package acceptance evidence:** Trace a multi-generation causal chain and compare alternative branches without fabricated history; inspect an animated fictional battle location and the actual participants and aftermath.

## P14.03 — Cognitive inspection

**Cognitive inspection and performance budgets.** Expose selected goals, accessible evidence, uncertainty, relevant memories, known alternatives, why an agent selected or abandoned a plan, learned procedures and their origins. Clearly label incomplete or uncertain explanations; do not invent internal narratives. The user-facing view should summarize, with optional deeper inspection. Profile reactive, deliberative and creative workloads separately and as part of the complete game. Use event-driven updates, bounded node/candidate expansions, shared immutable procedure definitions with individual mastery, local retrieval indices and resumable search jobs. Schedule work fairly independent of camera position; wall-clock profiling must not silently change deterministic world outcomes. Defer expensive thought across simulation ticks rather than freezing gameplay or giving agents instant discoveries. At 2048×2048, 5000 humans plus 15000 animals remains an experimental workload, not a required unmeasured guarantee. Document average and tail cognitive costs, outstanding job latency, memory, success/failure rates and full-world throughput on declared hardware. Choose release budgets from measurement. As an illustrative budget only, 5000 agents deliberating once per five real seconds at 200 microseconds of CPU work each consume 0.2 core-seconds per second before all other work; never treat this assumption as observed performance.

**Package acceptance evidence:** Inspect goals, evidence, uncertainty, plan changes and measured decision costs.

## P14.04 — Plant and animal observation

**Ecological and multirate observability.** Provide plant/lineage or population inspection showing expressed traits, age/stage, resource pressures, seasonal state, origin where known and actual material outputs. Add canopy, moisture, soil stability, vegetation succession and seed/lineage distribution overlays; distinguish individual history from cohort estimates. Enable player comparisons across landscape histories and plant populations using existing sandbox experiments. Benchmark independent terrain and population sweeps with vegetation density and trait diversity reported; count active cells, individuals/cohorts, seed banks, scheduler jobs, latency, throughput, memory and frame times. Measure both sparse and dense vegetation, quiet and disturbed regions, simultaneous due events, and speed changes. Compare finer and coarser cadences against explicit tolerances; do not optimize by deleting off-screen ecology or making hungry agents ignore thresholds. No numeric throughput or visual target is certified until measured on a real build.

**Animal history and inspection (P14–P15 release requirements).** Offer a compact animal/lineage inspector, trait and phenotype comparisons, population and habitat overlays, observed social traditions, food-web and migration summaries, and an ancestry view that represents aggregate uncertainty honestly. Allow following a significant animal across its life, and tracing biological heritage after a society disappears. Show actual causal links from animals to vegetation, soils, human activities and material culture. Add cumulative animal performance benchmarks, including concentrated populations, long-distance migration, reproduction bursts, changing ecological access and full-world interactions. Report individual counts separately from represented aggregate population estimates; measure scheduler latency, memory, throughput and fidelity. Avoid allocating detailed geometry or expensive deliberation to every creature continuously.

**Package acceptance evidence:** Inspect traits, lineages, ecology and independently scheduled processes using actual world records.

## P14.05 — Archaeological inspection

**Archaeological player experience and performance.** Extend the Historical Atlas with site and layer views, discovery/excavation histories, a timeline of actual structural changes, artifact and manuscript provenance, side-by-side encoded fragments and available interpretations, convention family trees, inferred date intervals, research institutions and evidence graphs. Explicitly distinguish world facts, missing data, scholarly claims and confidence. Let the player follow a research project across generations, inspect the evidence available to a selected scholar, compare competing reconstructions, and see whether a recovered plan changes actual civilian architecture or production. Use reusable procedural glyphs, material weathering and section overlays consistent with retro isometric pixel art. Do not fabricate missing history or provide false certainty; archived gaps remain visible. Player inspection must not grant an agent knowledge or change its beliefs unless an explicit supported world intervention occurs.

**Acceptance evidence:** an external tester can trace a genuine abandoned site from original use through deposition, rediscovery, conflicting interpretations and a subsequent learned or tested practice, while distinguishing agent beliefs from authoritative history. Demonstrate stable save/replay, off-screen progress, comprehensible rendering and bounded research costs. A paired run with a key manuscript destroyed or a bilingual reference absent must not silently recover the same unavailable information through an omniscient shortcut.

**Package acceptance evidence:** Trace actual stratigraphy, artifact provenance and competing interpretations in the player interface.

## P14.06 — Civilian machine and transport inspection

**Player tools and scalable industrial observation.** Provide inspectors and overlays for civilian mobile assembly occupancy, routes, operating state, input/output accounting, dependencies, maintenance, design ancestry and learned operating procedures. Let the player pause and compare a civilian process design or experiment with supported world conditions; the inspection UI distinguishes actual engine state from what an agent knows. Expose why a process stopped, a vehicle cannot depart or a project was abandoned. Keep compositional sprites, sparse local coordinate spaces, shared immutable graph definitions and incremental connectivity caches. Benchmark active functional graphs, moving assemblies, transfers and pending work together with the full ecological and social simulation. Keep independent frequency controls and record measured latency and approximation tolerances. Experimental capabilities are separately labeled and must not be required for a normal playable world.

**Acceptance evidence:** an external tester can trace a civilian production or transport innovation from its cause and design to real effects on inventories, work, settlements and knowledge; compare a counterfactual and inspect an interruption and recovery. Validate active machine and vehicle workloads at documented map/population tiers, with persistence, varying playback speed and off-screen behavior. Record actual performance rather than promising a fixed number of machines or agents.

**Package acceptance evidence:** Inspect operating states, resources, routes, dependencies and historical consequences of an actual innovation.

**Milestone-specific feature and whole-world demonstration:** An external player uses the full sandbox to trace genuine biological, architectural, economic and archaeological histories; inspect explanations, test an intervention and save/reload. All delivered systems remain enabled.

Apply the [universal exit gate](../universal-exit-gate.md) and the full [whole-world sign-off](../../discipline/whole-world-signoff.md) protocol before sign-off.

