# P07 — Dynamic civilian machines and automation

**Playable outcome:** Watch persistent machines change production, labor and maintenance needs.

**Prerequisite:** P06 signed off.

**Work package order:** P07.01 → P07.02 → P07.03 → P07.04 → P07.05 → P07.07 → P07.06.

## P07.01 — Typed dynamic functional graph

**Dynamic civilian invention and functional assemblies (mandatory).** Expand the invention grammar beyond one-shot transformations. A functional component declares typed inputs and outputs, internal state, capacity, operating conditions, duration, resource costs, and abstract failure states. A compatible assembly connects these interfaces; its published capability is derived from validated behavior, not assigned by its name. Support reusable subassemblies, sequential and concurrent stages, buffers, conditional operating states and delayed feedback. Use explicit bounded execution, normalized definitions and shared references; do not make a larger graph inherently more valuable than a small one. A component graph may become a documented technique or a reusable component of another civilian invention. Preserve the difference between a design, a physical instance, operating knowledge and actual output.

**Package acceptance evidence:** Execute a civilian stateful assembly over time using bounded typed interfaces.

## P07.02 — Production flow and maintenance

**Production and maintenance.** Allow civilian assemblies to accept available materials and abstract work/energy, transform supported inputs over time, reserve or release capacity, buffer outputs, stop on a missing dependency and resume when conditions permit. Connect the result to ordinary inventories, labor, material transport and accounting. Machines occupy real space, require installation, have condition and upkeep costs, and may be repaired, repurposed or abandoned. An operating machine is not a permanent free production bonus. Abstract manual work and other available energy sources share a documented accounting model; do not assume energy or matter appears because a plan requests it. Simulate maintenance interruptions, changing demand, shortages and partial completion without losing goods or duplicating outputs.

**Package acceptance evidence:** Conserve inputs and outputs, stop on a missing dependency and recover; persist in-flight work.

## P07.03 — Automation discovery and adoption

**Discovery and adoption of automation.** Agents may form a goal to reduce repetitive work, improve consistency, increase throughput or improve comfort. Reuse their known civilian techniques and functional subassemblies to propose candidates; evaluate candidates with bounded, imperfect mental models, then observe actual prototypes and revise beliefs. Compare capital, material, labor, upkeep, access and opportunity costs. An invention can be rejected or rediscovered later. A learned procedure may operate or maintain a machine; a manual technique can remain preferable. Permit institutions to coordinate multiple civilian workshops with shared resources and learned procedures. Emergent industrial specialization means changing actual production and labor allocation, not increasing an industrial-era score.

**Package acceptance evidence:** Compare a learned process with manual alternatives using actual labor, cost and output.

## P07.04 — Civilian measurement and control

**Civilian instruments and control.** Support abstract observation and measurement interfaces that report actual simulated quantities with finite precision, delay and uncertainty. Agents may create reusable comparison, recording and scheduling procedures; a civilian production assembly can change its operating state according to a locally measured condition, such as a full storage buffer or an unavailable input. Instruments can improve an experiment only through actual evidence. Keep control and computation bounded and declarative. General-purpose mechanical computation and fully autonomous machines designing further civilian machines are experimental extensions; basic self-monitoring, reusable production processes and the use of machine-produced civilian components in later inventions are mandatory. Do not claim general computation from a mere timer or counter.

**Package acceptance evidence:** A finite-precision observation informs an actual civilian process or scientific decision.

## P07.05 — Separation of fictional equipment

**Fictional equipment boundary.** Retain all requirements for abstract fictional weapons, armor, ownership, durability, cultural appearance, resource allocation, provenance and non-graphic conflict outcomes. Do not extend the civilian functional graphs into realistic weapon designs, mechanisms, performance calculations or automated targeting. Equipment diversity and specialization remain meaningful through the existing game-level economic, cultural and protection abstractions.

**Package acceptance evidence:** Verify the abstract fictional equipment model is not connected to the civilian functional graph.

## P07.07 — Persistent civilian illumination assemblies

Extend civilian functional assemblies with a light-output affordance, operating state, finite abstract resource inputs, wear and supported civilian controls. Combine stationary or mobile light-bearing components with inhabited buildings, workplaces, public streets and civilian vessels as those systems become available. Evaluate actual illumination contributions, overlaps and changes when resources or dependencies fail; avoid a global brightness flag and double-counted resource use. Support multiple update cadences for illumination, agent perception, sleep, resource consumption and rendering; refresh affected areas when relevant state changes. Test an independently discovered or adapted light-bearing assembly against an unlit reference, and save/reload during operation. Light sources are abstract game assets, not realistic combustion or weapon mechanisms.

**Package acceptance evidence:** A civilian light assembly operates, consumes resources, changes local light, stops and survives save/load.

## P07.06 — Machine and economy integrated acceptance

**Acceptance evidence:** show distinct civilian assemblies providing a related useful production capability, with observable differences in cost, throughput, resource use or maintenance. Demonstrate a genuinely persistent process, a missing input causing a stop, a valid restart, a reusable component appearing in a later invention and an agent learning from a failed prototype. Trace actual labor and inventory effects and require a case where manual work remains preferable. Demonstrate a measurement improving a civilian inquiry through recorded evidence. A scripted unlock, label-based bonus or manufactured output without inputs is not evidence.

**Gate:** independent settlements must produce viable but potentially different economic/architectural responses to different local conditions. Show a technique being discovered or learned, transmitted, applied to a real structure or process and retained or lost as people change. A shortage must produce an observable delay, substitution, change of use or adaptation rather than silently spawning materials. The player can follow the causal chain through the interface. Demonstrate at least two generations of genuinely functional composite inventions, one of which reuses a discovered composite, not just a renamed recipe. Test construction and production techniques that use the same operation vocabulary, independent discovery, material substitution, failed experimentation, and learning without omniscience. Use a generated composition deeper than the initial seed vocabulary to verify that no technology-tree ceiling exists. Demonstrate distinct development among agents with similar predispositions but different learning opportunities; an organization commissions work and a scarce expert’s departure affects a real task. Demonstrate competing budget priorities across otherwise comparable settlements, including abstract fictional equipment versus housing/education, and a later priority reversal. Verify equipment uses ordinary inventory and economy rules without real-world fabrication or tactical detail.

**Whole-world integration gate (mandatory):** Run an autonomous settlement with architecture, production, education, recursive civilian invention and economic commitments active together. Verify that shortages, acquired skills and new techniques change actual production and built space, and that the resulting spatial changes feed back into access, work and social learning. Recheck all P01–P04 behavior. Apply the full [whole-world sign-off](../../discipline/whole-world-signoff.md) protocol.

**Package acceptance evidence:** Pass applicable integrated requirements and gates with distinct persistent civilian assemblies, tradeoffs, knowledge transfer and normal settlement activity.

**Milestone-specific feature and whole-world demonstration:** Operate two meaningfully different civilian production systems, interrupt a dependency, restore from save and observe economic adaptation. Pass all milestone requirements and gates.

Apply the [universal exit gate](../universal-exit-gate.md) and the full [whole-world sign-off](../../discipline/whole-world-signoff.md) protocol before sign-off.

