# P02 — Individual intelligence, development and social life

**Playable outcome:** Follow distinct individuals, learned habits and family histories across generations.

**Prerequisite:** P01 signed off.

**Work package order:** P02.01 → P02.02 → P02.03 → P02.04 → P02.05 → P02.06 → P02.07.

## P02.01 — Heritable predispositions and genome expression

**Individual development, heritable variation and social identity (mandatory from P01).** Give each fictional agent a small vector of partially heritable predispositions, such as memory, spatial reasoning, learning rate, curiosity, attentional flexibility, social aptitude, manual coordination and temperament. Use bounded variation and parent-to-child recombination in the abstract simulation, with no biological sequence model. Keep traits distinct from learned skills, current health/rest, age, available tools, teaching, experience and confidence. Traits alter the quality or breadth of bounded decision processes, learning and creative candidate search, not access to privileged global state. No scalar IQ, ancestry-based cultural trait, guaranteed superiority or player-directed selective breeding. All agents remain computationally bounded. Permit development, compensating strengths, individual overlap, and diverse successful strategies. Record a person's genealogy separately from household membership, adoptive/care relationships, teachers, citizenship and voluntary affiliations. Provide a clear person inspector with both predispositions and actual skills, including their provenance and uncertainty.

**Abstract genome, expression and life-course development.** Replace direct trait averaging as the sole inheritance model with a compact fictional diploid or equivalently recombinable genome: multiple bounded loci contribute to each predisposition, and some loci may affect more than one trait. Use documented seeded recombination and rare bounded mutations. Support additive effects and a small set of explicit nonlinear interactions; dominance is an optional representation, not a requirement for every locus. Genotype, expressed predispositions, changing physical/developmental state, learned skills and actual behavior are distinct data. A trait need not map one-to-one to a gene. Keep the existing prohibition on a scalar intelligence rank or ancestry-based cultural/cognitive assignment; use overlapping distributions, compensating strengths and individual variation. No real human genetic claims or directed breeding mechanics. Rare trait combinations can arise naturally without special hero classes or guaranteed success. Cosmetic appearance may inherit independent procedural parameters, never serve as a proxy for aptitude. Record parentage, mutation provenance where useful and deterministic random streams. Do not maintain a full molecular genome.

**Package acceptance evidence:** Seeded recombination yields bounded sibling variation; distinguish genotype, development, experience and acquired skills.

## P02.02 — Beliefs, perception and personal world model

**Cognitive loop, personal world model and memory.** Implement perception → belief update → goal selection → retrieval and deliberation → execution → observation and learning. Observations identify source, time, context and uncertainty. Store uncertain or stale beliefs separately from authoritative world state, including spatial maps, social information and observed object properties. Conflicting reports may coexist; update confidence when evidence arrives. The agent may only use beliefs, remembered information, locally perceived affordances and legitimately acquired knowledge. The execution layer validates actual preconditions without revealing remote facts; explain a failure through information the agent could obtain. Shared definitions do not imply shared knowledge. In particular, pathfinding and candidate scoring must not leak unexplored routes, unknown materials, unlearned techniques or private information.

**Package acceptance evidence:** Two agents hold different beliefs; local evidence corrects a stale belief without privileged lookup.

## P02.03 — Five memory functions and consolidation

Distinguish bounded episodic memory (events), semantic memory (facts and generalizations), procedural memory (skills and plans), spatial memory (locations and connectivity), and social memory (relationships and observed conduct). They may share compact records and indices. Retrieve by relevance, context, recency and salience. Consolidate recurring observations into revisable abstractions; decay or forget low-value entries while preserving live commitments and essential references. An agent's memory and the player's historical archive are separate. Generalizations remain hypotheses when evidence is weak; forgetting must not erase the actual world event or break another agent's references.

**Package acceptance evidence:** Retrieve and consolidate observations; forgetting cannot delete history or active obligations.

## P02.04 — Habits and three levels of deliberation

**Cognition, habits and bounded behavioral learning.** Combine goals, local uncertain beliefs, action affordances, planning and a compact memory of outcomes. Save successful action sequences as reusable, context-qualified habits or procedural knowledge; permit interruption, revision, transfer to related contexts and abandonment when circumstances change. An individual may improve choices through experience without receiving a new hard-coded action. Bound candidate search, memory, deliberation and learning rates. Provide fallbacks that remain responsive rather than trapping agents in repetitive failed plans. Reuse shared plan definitions with individual mastery and confidence; agents cannot access knowledge merely because a definition exists. Model attention and uncertainty so different individuals can notice different events without changing authoritative reality.

**Three deliberation levels and cognitive differences.** Use cheap reactive/habit execution for routine activity, bounded goal-oriented search for unfamiliar problems, and scheduled creative/model-based work for difficult problems. A failed habit or changed context can trigger replanning; allow interruption, resumption and graceful failure. Utility scoring, GOAP-like planning and hierarchical reusable procedures are suitable, but no particular algorithm is mandatory. Individual predispositions and acquired skill may affect retrieval accuracy, candidate diversity, inference quality, planning horizon, learning from evidence and collaboration, not merely a success roll. Bound computational work for every agent; no scalar intelligence score or biological rank. Different strategies can succeed at the same task and compensate for different limitations. Allow basic consultation and help-seeking through local social information rather than a global expert lookup.

**Package acceptance evidence:** Learn, interrupt and revise a routine; bound search effort and compare viable strategies.

## P02.05 — Acquired aspirations and attention

**Acquired aspirations and attention.** Begin with a small set of basic needs and motivational drives. Permit repeated experiences, attachment, perceived competence, mentorship, cultural values and successful projects to form persistent interests and new context-qualified goals over time. A goal is a supported desired state with an origin, priority, estimated cost and completion or abandonment conditions. It can be decomposed into subgoals, revised, deferred or replaced. Permit a person to develop an interest in design, preservation, teaching or inquiry without selecting a predefined life career. Avoid endless arbitrary goal generation; learned aspirations compete for time and resources with ordinary responsibilities. Record why a goal was formed and why it was chosen now.

**Acceptance evidence:** demonstrate an agent using stale information and correcting it through observation, two agents retaining different beliefs, a learned routine interrupted by a changed affordance, and a repeated experience producing an acquired goal that changes real time allocation. Compare agents with different experience and predispositions in matched tasks; verify multiple viable strategies and bounded compute without omniscience.

**Package acceptance evidence:** Experience forms a supported goal and changes actual allocation of time; record its origin.

## P02.06 — Psychology, relationships and demography

**Psychology and relationships.** Add a small set of non-graphic abstract affective states and long-term preferences: attachment, trust, curiosity, satisfaction, frustration, belonging and continuity. Actual experiences change these states; individual history and temperament modulate the response. Effects decay or persist on documented time scales. No automatic behavior follows a single emotional value. Include reciprocal friendship, caregiving, mentorship, shared residence, household formation and voluntary separation; biological genealogy is separate from all these links. Family and social needs compete with work and exploration. Assistance, shared meals, care and cooperation have actual time and resource costs and observable effects. Do not claim these abstractions constitute consciousness.

**Demographic and ecological starting conditions.** Track age cohorts, fertility and dependent care at an abstract non-explicit level, births, aging, health, mortality, migration readiness and household capacity. Let resource constraints affect population through ordinary mechanisms, not a hidden forced growth target. Seed animals with simple heritable fictional traits affecting habitat preference, resource needs and adaptation; extend in P08–P09. Ensure small settlements can remain viable, decline or recover without silently spawning replacements.

**Acceptance evidence:** demonstrate deterministic genotype inheritance and mutation fixtures; siblings with different expressed traits; comparable agents whose skills diverge through opportunities; a learned habit that changes action selection and is revised after failure; a relationship event that changes a real decision without forcing it; and a household adapting to a change in care or available labor. Verify that every result is traceable without giving agents privileged global knowledge.

**Package acceptance evidence:** Show care, friendship, age transitions and opportunity-dependent skills with separate social and biological links.

## P02.07 — Living island integrated acceptance

**Gate:** a new player can start a world, form or observe a household, follow why it moved or built shelter, change the environment and see a response. A save restores world state and future simulation under the same seed and commands. At least one meaningful session works without developer tools. No fixed sequence of settlement events is required. A deliberately introduced new valid affordance must be usable by an existing agent planner without a dedicated agent behavior. Test stale knowledge, failed plans, changed priorities, resource conservation and deterministic interruption/recovery. Also verify deterministic inheritance, variation among siblings, learned-skill divergence with different opportunities, independent social and biological links, and complete task/claim cleanup after a life-state transition. A person’s lineage remains inspectable after death.

**Whole-world integration gate (mandatory):** Run an ordinary living world with terrain, ecology, individual development, households, shelter, movement, planning and player interventions active together. Verify that environmental changes propagate through actual resource availability, knowledge, decisions and household outcomes, and that recovery, save/load and replay remain coherent. Apply the full [whole-world sign-off](../../discipline/whole-world-signoff.md) protocol.

**Package acceptance evidence:** Pass the complete applicable integrated requirements and gates and whole-world gate.

**Milestone-specific feature and whole-world demonstration:** Observe multiple generations with ecology and planning enabled, distinguish acquired skills from inheritance, interrupt a learned routine, and inspect resulting decisions and care changes. Pass all milestone requirements and gates.

Apply the [universal exit gate](../universal-exit-gate.md) and the full [whole-world sign-off](../../discipline/whole-world-signoff.md) protocol before sign-off.

