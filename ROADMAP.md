# Emergent Worlds — Open-Ended Development Roadmap

**Revision 15 · Unified normative specification · 15 playable milestones · 111 work packages**

This document is the single authoritative product specification and execution plan. It has been split into focused files for navigability. All requirements are mandatory unless explicitly identified as experimental or optional.

## Quick links

- [Product vision](docs/vision/product-vision.md) — Section 1
- [Shared foundations](docs/vision/shared-foundations.md) — Section 1A (emergence, cognition, ecology, material history)
- [Technical and visual contract](docs/technical-contract.md) — Section 2
- [Execution plan overview](docs/execution/README.md) — Section 3 intro and 3.1
- [Agent execution protocol](docs/execution/execution-protocol.md) — Section 3.2
- [Universal exit gate](docs/execution/universal-exit-gate.md) — Section 3.3
- [Milestones index](docs/execution/milestones/README.md) — Section 3.4 (P01–P15)
- [Requirement ownership](docs/execution/requirement-ownership.md) — Section 3.5
- [Cross-milestone discipline](docs/discipline/cross-milestone.md) — Section 4
- [Validation matrix](docs/discipline/validation-matrix.md) — Section 4A
- [High-leverage ideas and boundaries](docs/discipline/high-leverage-ideas.md) — Section 4B
- [Whole-world sign-off protocol](docs/discipline/whole-world-signoff.md) — Section 4C

## Milestones at a glance

| ID | Title | Specification |
| --- | --- | --- |
| P01 | Living island and deterministic foundation | [P01](docs/execution/milestones/P01-living-island.md) |
| P02 | Individual intelligence, development and social life | [P02](docs/execution/milestones/P02-individual-intelligence.md) |
| P03 | Spatial components and inhabited structures | [P03](docs/execution/milestones/P03-spatial-components.md) |
| P04 | Autonomous architectural design and urban form | [P04](docs/execution/milestones/P04-autonomous-design.md) |
| P05 | Settlements, material economy and commitments | [P05](docs/execution/milestones/P05-settlements-economy.md) |
| P06 | Recursive invention, scientific inquiry and writing | [P06](docs/execution/milestones/P06-recursive-invention.md) |
| P07 | Dynamic civilian machines and automation | [P07](docs/execution/milestones/P07-dynamic-machines.md) |
| P08 | Hydrology, erosion and environmental infrastructure | [P08](docs/execution/milestones/P08-hydrology-erosion.md) |
| P09 | Evolving vegetation, animals and coevolution | [P09](docs/execution/milestones/P09-evolving-ecology.md) |
| P10 | Regional logistics, migration and contact | [P10](docs/execution/milestones/P10-regional-logistics.md) |
| P11 | Compositional vehicles and cultural translation | [P11](docs/execution/milestones/P11-vehicles-translation.md) |
| P12 | Institutions, culture and intergenerational society | [P12](docs/execution/milestones/P12-institutions-culture.md) |
| P13 | Civilizational decline, archaeology and lost technology | [P13](docs/execution/milestones/P13-decline-archaeology.md) |
| P14 | Complete player sandbox and causal exploration | [P14](docs/execution/milestones/P14-player-sandbox.md) |
| P15 | Performance, regression and release | [P15](docs/execution/milestones/P15-performance-release.md) |

## Non-negotiable design rules

These rules apply across all milestones. See [product vision](docs/vision/product-vision.md) for full context.

- **Independent and adaptive tick rates (mandatory):** one authoritative clock, not one universal update rate. Each subsystem may use a different fixed, adaptive, or event-driven cadence.
- **Observable fictional battles (mandatory from P12):** use WorldBox as a minimum reference for recognizable, animated on-map presentation of fictional confrontations. This is a presentation benchmark, not realistic combat physics.
- **Playable increments:** each milestone ends in a complete, launchable game. No multi-month engine-only phase.
- **Whole-world validation:** a milestone is not complete until the complete playable game passes integrated causal, long-run, regression and player-experience checks (see [Section 4C](docs/discipline/whole-world-signoff.md)).
- **Combinatorial content:** prefer shared rules, material properties, topology, agent needs and reusable components over lists of special cases or fixed recipes.
- **Explainable emergence:** events have causes; the player can inspect decisions, relationships, provenance and changes.
- **Architecture first:** prioritize spatial construction, autonomous design, functional buildings and visible architectural history.
- **Bounded simulation, not bounded creativity:** approximate processes at the appropriate scale while preserving causal consequences.
- **No mandatory grind:** provide pause, speed control, meaningful tools and readable notifications.
