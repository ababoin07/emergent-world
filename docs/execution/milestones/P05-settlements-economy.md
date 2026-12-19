# P05 — Settlements, material economy and commitments

**Playable outcome:** Watch a settlement allocate scarce resources, specialize, trade locally and change its production.

**Prerequisite:** P04 signed off.

**Work package order:** P05.01 → P05.02 → P05.03 → P05.04 → P05.05 → P05.06 → P05.07 → P05.08 → P05.09 → P05.10.

## P05.01 — Production and cultivation baseline

**Player experience:** compare settlements with different resources and cultures of work, follow a useful invention and see how it changes architecture and everyday life.

Introduce farming, gathering, fishing where suitable, livestock or domestication in simplified form, workshops, tool use, material conversion, resource stocks, task allocation, household specialization, basic property and exchange. Represent goods by shared material and functional properties. Balance material flows and make consumption, scarcity, spoilage and labor bottlenecks visible. Avoid simulating every trivial object or requiring a vast hand-authored crafting tree.

**Plant knowledge and emergent cultivation.** Through ordinary observation, trial, planning, teaching and trade, agents can learn plant-specific seasonal timing, requirements, harvest behavior, propagation and storage. Cultivation is a reusable composition of ordinary civilian actions and environmental affordances, not an unlock that spawns a farm or guarantees a yield. Let different environments and local plant lineages support different practices. Include seed stocks with viability, planting, tending, harvest, storage and losses in conserved resource accounting. Repeated propagation and harvesting can unintentionally alter which inherited traits persist; record plant lineage provenance without requiring a bespoke breeding minigame. Convert plant outputs to the shared material model with actual variable properties (e.g. timber density, durability, flexibility, fiber yield and food value). A change in the material supply may change a construction plan or production procedure; no decorative species label grants a technology bonus. Compare cultivation observations and beliefs with actual outcomes, allowing mistakes, discovery and knowledge loss. P08–P09 adds the full ecological feedback.

**Package acceptance evidence:** Observe seasonal cultivation and material production with real labor, stocks and accessible inputs.

## P05.02 — Animal care and coexistence

**Animal–economy integration.** Introduce gradual human–animal relationships through the common action, knowledge, property and care models: repeated coexistence, individual familiarity, learned tolerance, feeding and shelter where appropriate, companionship, civilian transport or other productive services supported by functional traits. A named domesticated species or a technology unlock must not create those services automatically. Time, resource consumption, suitable space, skills and animal welfare constraints matter. Keep learned familiarity distinct from inherited population changes. Let practical knowledge of animal care travel through observation, teaching and records, and let local animal characteristics affect civilian buildings, agricultural routines and trading opportunities. Track the origins of significant animals and animal-derived materials. Test a new civilian use of an animal through its actual supported affordances, and verify that loss of care or access changes economic plans without a scripted outcome.

**Package acceptance evidence:** Observe individual familiarity, care costs and a changed household or production outcome.

## P05.03 — Goods, economic organization and specialization

**Economic and organizational foundations.** Make time, available labor, storage, transport, maintenance and opportunity costs matter. Agents can specialize through repeated practice rather than assigned job classes. Introduce organizations as reusable records of members, goals, assets, claims, roles, commitments, resource-sharing and decision rules. Households, shared workshops, associations and civic projects may reuse this model. Support requests, commitments, reciprocity, reputation, trust, apprenticeship and competing demands. Decisions can fail, be renegotiated or change when members leave. Start with simple cooperative projects; extend institutional complexity in P12–P13. Use abstract exchange/credit records when useful rather than a detailed financial simulator.

Deepen architecture through newly available construction components and connections, fabrication methods, furnishings, workshops integrated into homes, specialized storage, improved insulation, multi-household housing, public facilities and locally adapted plans. Techniques unlock capabilities, not complete building types. Make plans copyable, editable, teachable, discoverable and inheritable. Track provenance and explain why one settlement adopted a design while another did not.

**Package acceptance evidence:** Show specialization through practice and workshops integrated into actual inhabited buildings.

## P05.04 — Knowledge and typed invention substrate

Implement knowledge as explicit reusable concepts, techniques, observations and plans with prerequisites and costs. Individuals learn from practice, experimentation, observation, teaching and written records; discoveries combine known concepts or exploit a newly available material. Validate generated techniques against the same physical and economic rules that govern existing techniques. Use a small set of abstract capabilities (e.g. shape, join, support, carry, insulate, store or transform), not arbitrary code generation or a fixed linear tech tree. Bounded search per agent and tick must not become a fixed global cap on the depth or number of valid inventions. Failed experiments and knowledge loss are possible. Separate invention, knowledge, access to materials, adoption and diffusion.

**Open-ended invention grammar.** Implement a typed declarative representation in the chosen native language: primitive operations and parameterized properties, composite procedures with typed inputs/outputs, composition, substitution, repetition with explicit limits, and reusable subassemblies. Every validated composite can itself be referenced in later candidates. Store definitions as canonical graphs with shared subgraphs, provenance, execution cost, knowledge requirements and actual effects. A discovered procedure becomes available only to agents who learn it and can execute it with accessible inputs. Do not restrict the registry to a hard-coded list of named technologies, a fixed number of recipe slots, tiers or an arbitrary maximum historical generation. Enforce runtime memory, planning and execution budgets; large candidates may be deferred, rejected for resource reasons or archived, never silently granted impossible effects. No arbitrary executable code, external AI or real-world hazardous fabrication recipes are required.

**Package acceptance evidence:** Represent and validate a reusable civilian procedure with typed inputs, outputs, prerequisites and costs.

## P05.05 — Civilian material transformations

**Civilian material transformations and functional semantics.** Expand the existing typed invention grammar through a documented, finite set of abstract material properties, compatible transformations and interfaces for civilian production, construction, agriculture, storage, transport and maintenance. Composites expose real capabilities and costs, not merely arbitrary labels. Permit material substitution, by-products, reuse, alternative workflows and novel combinations whose measurable effects differ. Keep fictional conflict equipment separate from this discovery grammar: its effects remain abstract game statistics, with no realistic weapon construction or optimization. Track functional equivalence and avoid retaining duplicate or useless variants indefinitely. There is no fixed final technology node; useful novelty is not guaranteed forever.

**Package acceptance evidence:** A supported new material combination changes a real civilian affordance; reject invalid combinations.

## P05.06 — Budgets, inventories and provenance

**Material equipment and competing investment domains.** Treat clothing, tools, ceremonial objects, and explicitly fictional weapon and armor items as named, transferable inventory assets with ownership, abstract category, generic quality, condition, availability, value, maintenance cost and cultural appearance. Equipment is manufactured using the same economy, labor allocation and abstract production accounting as other goods, but weapon/armor categories are opaque game-level content: no real fabrication recipes, physical specifications, damage optimization or actionable combat properties. They may contribute only coarse, bounded fictional readiness or protection indicators in abstract conflict resolution. Their variants can differ in cost, durability category, scarcity, visual palette, provenance and symbolic meaning. Keep ordinary production and architectural invention fully compositionally expressive; conflict equipment must not become a realistic weapon-design simulator. Use common inventory, trade, repair, ownership, cultural transmission and retirement mechanisms. Visuals are stylized modular pixel-art representations, not engineering diagrams.

**Endogenous priorities and institutional budgets.** Implement finite budgets of labor, material, time, teaching and collective funds. Agents and organizations express requests for housing, public facilities, food security, trade, care, education, art, and abstract fictional security equipment. Commitments compete for resources, can be postponed or revised, and have opportunity costs. Skills and production capacity grow through actual use, not a civilization-wide specialization switch. Different settlements may focus on architecture, commerce, learning, agriculture or fictional armament and armor production without hard-coded civilization archetypes. Allow multiple schools of design or production within one city. A priority can spread through persuasion, perceived need, reputation, local institutions and prior investments; changes in circumstances may lead to repurposing. No domain must be intrinsically optimal. The peaceful economy must remain viable without equipment production.

**Objects as carriers of history.** Give important tools, plans, artworks, inherited possessions and fictional equipment persistent identity or batch provenance. Ordinary objects can remain aggregated. Notable objects may be gifted, inherited, lost, found, repaired, exchanged, displayed or archived, linking individual biographies and settlement histories. A meaningful artifact is notable because of actual events, rarity or cultural importance, not an arbitrary rarity tier. Maintain sparse provenance and allow player bookmarks.

**Package acceptance evidence:** Trace ownership, condition and finite resource allocation, including abstract fictional equipment kept separate from civilian functionality.

## P05.07 — Durable agreements and obligations

**Economic commitments and intergenerational projects.** Add durable agreements with identifiable parties, obligations, due conditions, resource reservations, fulfillment, revision, transfer, cancellation and default. Start with barter, shared budgets and promises of future labor or goods; optional local accounting units or money can emerge as conventions if the economy benefits. Track debt and credit as abstract ledger claims without creating physical resources, and account for opportunity cost, insolvency, succession and disputes. Collective investment in workshops, education, infrastructure and monumental architecture may span multiple generations. Do not require a full banking system, modern financial instruments or a universal currency. Property, access and social opportunities can diverge or converge through actual transactions and institutions.

**Package acceptance evidence:** Reserve, fulfill, revise or default on an agreement; conserve resources and update affected parties.

## P05.08 — Settlement and knowledge inspection

Give people distinguishable temperaments, skills, memories and relationships at a bounded level; allow generational turnover and lineage browsing. Add readable settlement ledgers, production bottleneck overlays, a knowledge graph and discovery notifications. Let the player seed a technique or alter resources and compare the results.

**Package acceptance evidence:** Expose real bottlenecks, learned skills and discovery provenance to the player.

## P05.09 — Functional day/night and civilian light

Derive a consistent local day/night cycle from authoritative simulated time, independent of rendering and playback rate. Ambient light changes ordinary visibility, perception uncertainty, sleep and activity opportunities for people and animals. Nocturnal animal activity and ecological interactions depend on actual light and learned/inherited activity patterns, not a decorative time-of-day label or a scripted attack. Ordinary portable and fixed civilian light sources (for example torches or lanterns as abstract inventory objects) may be discovered, carried, placed and maintained using existing material and affordance systems. Model their resource cost, condition, finite coverage, obstruction and darkness in a bounded non-realistic light field. Do not provide real-world construction recipes. Compare ordinary work, rest, navigation and ecological behavior under different illumination; allow individual schedules and cultures to differ. Preserve accessibility: the player may inspect the world in an optional visibility mode without changing agent perception.

**Package acceptance evidence:** Compare the same settlement at day and night; finite light sources change actual perception and ordinary work or rest.

## P05.10 — Atypical material provenance

Extend the existing material vocabulary to accommodate uncommon naturally occurring deposits or recovered geological materials with bounded game properties, quantities and documented origins. Use ordinary gathering, transport, ownership, finite stocks, testing, processing and civilian invention. Discovery is local and uncertain. Rare does not automatically mean superior: materials may have useful, inconvenient or unknown properties, and a substitution may fail. No special technology unlock or guaranteed discovery follows from a rare material label. Initial fixtures may provide deposits until the dynamic sources arrive in P08; record fixture provenance honestly. Keep material transformations within the existing civilian scope.

**Package acceptance evidence:** A locally available unusual material enters the existing civilian invention grammar through measured properties, not a fixed unlock.

**Milestone-specific feature and whole-world demonstration:** Compare two settlements with different available resources, demonstrate a real production bottleneck and adaptation, track a commitment and care costs, and confirm architecture still responds to local materials.

Apply the [universal exit gate](../universal-exit-gate.md) and the full [whole-world sign-off](../../discipline/whole-world-signoff.md) protocol before sign-off.

