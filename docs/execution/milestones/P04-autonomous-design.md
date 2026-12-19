# P04 — Autonomous architectural design and urban form

**Playable outcome:** Watch residents invent, construct, adapt and combine genuinely different designs.

**Prerequisite:** P03 signed off.

**Work package order:** P04.01 → P04.02 → P04.03 → P04.04 → P04.05 → P04.07 → P04.06.

## P04.01 — Need-driven autonomous design

**D. Autonomous architectural design.** Generate candidate plans from needs (capacity, privacy, storage, production, protection, circulation or prestige), local terrain, available labor and materials, construction knowledge and existing structures. Assemble and mutate plans by adding rooms, splitting spaces, inserting openings, extending upward, joining buildings, adding courtyards or changing roof arrangements. Validate support, accessibility, occupancy and budget; score a bounded set of candidates against agent preferences and choose a feasible design. Store a parametric plan or construction graph, not a reference to a handcrafted building. Use modest search budgets, cached evaluations and reusable spatial grammars rather than unconstrained expensive optimization. Seed the system with component rules, not finished city plans.

**Package acceptance evidence:** Generate and evaluate alternative plans from local needs, knowledge and resources.

## P04.02 — Recursive spatial subassemblies

**H. Recursive architecture, compounds and large-scale design.** Treat a room, wing, courtyard, tower, boundary enclosure, terrace, covered passage or group of connected buildings as a reusable spatial subassembly, with named interfaces for access, attachment and available functions. Support nested assemblies, transformations allowed by the grid, dimensional parameters, compatible material substitution, shared walls and editable instances. Repeated modules must remain logically distinct where occupancy, ownership or wear differs. Allow partial reuse, split/merge, additions, demolition, and redesign constrained by existing geometry. A design may be assembled across generations and authored by multiple individuals or organizations.

**Package acceptance evidence:** Reuse a compatible room or wing as a component of a larger design.

## P04.03 — Complex civic compounds

**I. Castles, palaces and complex civic architecture.** A castle-like compound must be representable using the same walls, floors, towers, gates, courtyards, stairs, terraces, roofs, rooms and furnishings as other architecture. Include nested boundaries and multiple independently accessible levels, covered galleries, larger halls and varied room functions. A palace, monastery-like residence, market complex or fortified-looking settlement should emerge from arrangements, purposes, ownership and cultural preferences rather than from a `Castle` or `Palace` class. These are fictional spatial and civic structures; keep the construction model abstract and do not implement real-world engineering or defensive optimization. Support both player-authored and autonomous compounds, with multi-phase construction, collective funding, changing occupancy, wear, reuse and historically layered additions. P03–P04 must support the geometry; P05–P13 provide the economic and institutional reasons for autonomous monumental construction. Permit optional shallow subsurface spaces (cellars, excavated rooms) when topology, terrain and rendering can support them without a full volumetric geology engine; the core castle gate must not depend on them.

**Package acceptance evidence:** Represent varied castle-like and palace-like architecture through ordinary spatial vocabulary.

## P04.04 — Plots, streets and urban identity

**F. Urban morphology and architectural identity.** Generate access paths from destinations and repeated movement. Allow plots, streets, alleys, shared courtyards, workshops and communal spaces to emerge from local constraints and household decisions. Record construction date, designer, plan lineage, material substitutions, ownership and modifications. Develop style as inherited preferences and spatial motifs (roof profiles, layouts, materials, openings, ornament palettes), subject to innovation and environmental pressures. Avoid assigning one fixed style per people or biome.

**Incremental urban form.** Give plots, access rights, common spaces and existing structures persistent identities and change histories. Local construction can create inconvenient circulation or insufficient shared capacity; people may adapt, negotiate shared access or propose collective improvements rather than relying on an omniscient city optimizer. Allow later institutions to coordinate plans through the same mechanisms. Provide a limited set of procedural visual design rules (proportion, rhythm, palette, silhouette, ornament and material joins); optional small reusable art modules remain permitted. Test legibility at typical zoom levels and verify interior picking and subcell occupancy where supported.

**Package acceptance evidence:** Repeated local building and movement alter access and urban form, with persistent plots.

## P04.05 — Mental design and post-occupancy learning

**Post-occupancy evaluation and architectural learning.** A design is a hypothesis about future use, not a final answer. Compare predicted and observed circulation, occupancy, comfort, access, material consumption, maintenance and suitability. Store observations and attributed limitations, propose revisions using existing design operators, and preserve the lineage of alternatives. Reuse successful subassemblies under compatible constraints; keep alternatives that serve different purposes. Measure diversity by meaningful spatial and functional distinctions, not cosmetic permutations. Require ordinary geometry, material and occupancy rules to support a coherent castle-like, palace-like or civic compound; preserve all existing P03–P04 gates. These are fictional spatial structures, not real-world defensive engineering guides.

**Mental design, analogy and plural solutions.** Architects manipulate compact hypothetical spatial assemblies before construction, using learned subassemblies, substitutions, dimensions, transformations and recombinations. Separate the candidate's actual feasibility from the designer's estimated feasibility: a perceived model may be incomplete, but authoritative construction still obeys world invariants. Budget searches incrementally across simulated time, permit revisions, and retain several meaningfully distinct alternatives when their functional or aesthetic trade-offs justify it. A small quality-diversity archive or bounded multiobjective search is preferable to a universal single-score optimizer if profiling supports it. Reuse plans by analogy only after checking relevant context. A rejected or poorly performing design may become useful in a later environment. Test a previously unseen design problem with the same operator vocabulary, multiple feasible solutions and an observed prediction error that changes a later design.

**Acceptance evidence:** a built layout produces observable use constraints, a resident or designer learns from those observations, and a later revision improves a measured outcome without a scripted design sequence. Show multiple valid designs for comparable needs and one coordination problem arising from real shared-space use.

**Package acceptance evidence:** Compare predictions with actual use; learn from a failed or inconvenient design and improve a later revision.

## P04.07 — Civilian signaling architecture

Allow civilian communities to design ordinary buildings and assemblies that emit perceivable visual or acoustic notices: bells, horns, drums, beacons and lighthouses are illustrative affordances rather than mandatory prefabricated classes. Use existing spatial components, occupancy, ownership, local labor, material costs, maintenance and design knowledge. A signal is a finite event with a source, simulated timestamp, learned meaning, local emission conditions and potential receivers; sending does not imply receiving or understanding. Initial range and obstruction can be coarse, with environmental field integration at P08 and regional delivery at P10. Give these signals ordinary civic purposes such as announcing a market, shared work, weather warnings, or maritime navigation. No military signaling, targeting or tactical coordination interface is part of this extension.

**Package acceptance evidence:** An occupied civic structure supports a local visual or acoustic message; actual obstruction or environmental change alters reception.

## P04.06 — Architecture integrated acceptance

**Gate:** demonstrate at least a multi-storey dwelling, courtyard compound, mixed-use building, continuous enclosure with openings, tower and an irregular building extension using the same component model; no dedicated complete-building sprite or bespoke building logic. Autonomous settlements must construct, occupy, modify and repair useful buildings on multiple terrain/resource seeds. The player can enter a cutaway view, inspect why a plan was selected or rejected and see how a modification changes access or capacity. Save/load, replay, blocked-route and structural consistency tests cover these cases. No exact autonomous layout is mandated. Additionally, construct and inspect a complete castle-like compound, with connected multi-level interiors, multiple buildings, courtyard, enclosure and gates, using only the ordinary component vocabulary; demonstrate incremental modification, independently occupied spaces and reusable subassemblies. A minimal autonomous communal compound must be possible without a castle template. Full autonomous monumental development is an P12–P13 gate.

**Whole-world integration gate (mandatory):** Run the P01–P02 sandbox with autonomous design, construction, occupancy and maintenance enabled together. Verify that available materials, individual skills and needs influence actual construction; that completed structures change movement, shelter and daily activity; and that earlier survival and household behavior still work without special overrides. Apply the full [whole-world sign-off](../../discipline/whole-world-signoff.md) protocol.

**Package acceptance evidence:** Pass every applicable integrated requirements and gates using the living world.

**Milestone-specific feature and whole-world demonstration:** Observe autonomous design and construction in different terrain or resource conditions, inspect occupants and design provenance, and see an actual revision following use. Pass all milestone requirements and gates.

Apply the [universal exit gate](../universal-exit-gate.md) and the full [whole-world sign-off](../../discipline/whole-world-signoff.md) protocol before sign-off.

