# P15 — Performance, regression and release

**Playable outcome:** Ship a reproducible native build that remains coherent in long-running play.

**Prerequisite:** P14 signed off.

**Work package order:** P15.01 → P15.02 → P15.03 → P15.04.

## P15.01 — Profile and optimize measured bottlenecks

Profile realistic worlds. Introduce spatial indexing, dirty-region rendering, cached building topology and sprites, event-driven or staggered agent decisions, bounded design search, batched work and compact historical storage. Keep essential causes represented when simulating distant or inactive regions at coarser fidelity. Prioritize deterministic correctness before parallelizing. Publish benchmark hardware, world sizes, population, update rates, memory, frame-time and save/load timings, and set explicit measured release budgets after early prototypes. Offer smaller world presets rather than pretending unlimited simulation is free.

**Performance and scale validation.** Introduce representative headless and rendered workloads from P01 onward; keep benchmarks cumulative. Use sparse vertical occupancy, spatial indices, hierarchical navigation, event-driven scheduling, staggered decision budgets, shared knowledge definitions and bounded memory. Multiresolution simulation must preserve meaningful causality and identity; camera position may change rendering detail but not whether a region has history. Report hardware, build, seed, map dimensions, live human/animal counts, structures, retained history, memory, simulation ticks per real second and frame-time percentiles. Use 256×256, 512×512 and 1024×1024 as progressive workload tiers; evaluate 2048×2048 independently from population, and treat larger worlds as experimental. Example planning targets, not promises: 100/400, 500/1500, 2000/5000 and 5000/15000 human/animal counts respectively. Run population and terrain-size sweeps independently; do not require a fixed population cap merely because a map is large. Choose supported defaults from measurements; do not claim a target has passed without evidence. Prioritize individual continuity and functioning feedback loops over a headline population count.

**Package acceptance evidence:** Record comparable headless/rendered workloads and demonstrate improvements without removing mandatory semantics.

## P15.02 — Archive and scheduling scale

Schedule slow preservation/deposition, historical reasoning and excavation progress independently of movement and rendering. Keep sparse site indexes, shared document/grammar definitions, compact fragments, evidence links and bounded hypothesis queues; record meaningful events even off-screen. Preserve pending research, uncertainties and object identities across save/load, multirate updates and supported coarse simulations. The player can explore history without needing to direct archaeological work. Benchmark archive growth, site density, active research and decoding costs with the full world enabled.

**Package acceptance evidence:** Verify bounded storage, sparse indexes and independent historical, ecological and movement cadence with evidence fidelity.

## P15.03 — Regression, long-run and save migration

Run automated regression tests and headless long-run simulations; include component/room/support consistency, pathfinding, construction tasks, stocks, transport, knowledge, history and save migration. Playtest fresh worlds with people unfamiliar with the code. Observe time to first meaningful event, whether players can explain causes, whether they voluntarily run experiments and whether they want to follow a story or revisit a world. If a feature adds complexity but fails to enrich that experience, simplify or remove it. Ship a reproducible build, release binary, concise manual, license notices and known limitations.

At P12, demonstrate a small synthetic fictional event in an ordinary integrated world at a supported normal observation speed: individual sprites and identities are visible; generic animation cues match actual abstract events; one supported symbolic fatal outcome changes the correct participant's life-state exactly once; surviving agents and unrelated civilians retain valid identities; ordinary household, ownership, work and history changes reconcile. Demonstrate a separate peaceful or nonlethal outcome. Use a short visual capture or recorded interactive playtest, plus authoritative state assertions, rather than a screenshot of a fabricated scene. At P14 check selection, atlas evidence and zoom transitions; at P15 repeat cumulative checks under measured representative workloads, supported speeds, save/reload and headless/rendered execution. Compare identical seed and simulation inputs with animation enabled/disabled and camera present/absent: authoritative state and factual records must match within existing determinism guarantees. Document any missing visual evidence, unsupported platform or fidelity limitation; do not declare parity with WorldBox based on a specification alone. No mandatory gate may pass if the only implementation is an aggregate counter or unanimated placeholder.

Profile all delivered systems, check bounded event queues and storage, and verify all cumulative gates, including the environmental, signal, illumination, migration, oral-history and animation requirements.

**Package acceptance evidence:** Run accumulated test suites, contrasting seeds, long-run checks and supported save migration; verify animated fictional event presentation and headless/rendered consistency.

## P15.04 — Release evidence and final whole-world gate

**Gate:** the game launches from a documented clean build, provides a coherent first session and supports extended sandbox sessions with no known progression-blocking defects. An external tester can create a world, use the god tools, inspect inhabitants and structures, follow a historical event, save and resume without developer help. All previous milestone gates still pass. Benchmark targets are documented and met on declared reference hardware. Fun is evaluated by actual playtests, not asserted from test coverage alone. All mandatory open-ended emergence gates in the [validation matrix](../../validation/README.md) must pass before this revision is described as complete.

**Whole-world integration gate (mandatory):** Run the complete release build with all mandatory systems enabled in ordinary player sessions, extended unattended simulations and paired counterfactual experiments. Revalidate every earlier integration gate, save migration, causal explanations, performance and playability on the declared hardware. No release sign-off based solely on individual subsystem tests or a curated demonstration. Apply the full [whole-world sign-off](../../discipline/whole-world-signoff.md) protocol.

**Package acceptance evidence:** Meet documented hardware targets, clean build, external playtest and every release requirement.

**Milestone-specific feature and whole-world demonstration:** Pass the full release gate and all cumulative requirements. Publish measured performance, limitations, supported scales, build instructions and test evidence; unresolved mandatory failures prevent release.

Apply the [universal exit gate](../universal-exit-gate.md) and the full [whole-world sign-off](../../discipline/whole-world-signoff.md) protocol before sign-off.

