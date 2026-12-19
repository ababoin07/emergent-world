# Cross-milestone implementation discipline

## Contents

- [Cross-milestone rules](#cross-milestone-rules)
- [Common acceptance invariants](#common-acceptance-invariants)
- [Validation matrix](../validation/README.md)
- [High-leverage ideas and boundaries](high-leverage-ideas.md)
- [Whole-world sign-off protocol](whole-world-signoff.md)

## Cross-milestone rules

- **Audit before rebuilding.** If this roadmap is applied to an existing project, inventory its language, source architecture, save format and working features. Map verified systems to the applicable gates and keep what passes. Introduce compatible adapters or a deliberate migration when necessary. Replace an implementation only when evidence shows that it cannot meet a required invariant or its maintenance cost is unreasonable. Preserve a baseline build and version history. Do not mark an unverified feature complete just because it appears in this specification or a progress record.
- **One playable version.** Integrate small changes with tests, a working build and short notes. Use isolated experimental versions for risky architecture changes. Prefer feature flags or a temporary disabled subsystem to shipping broken default behavior. Do not leave placeholder functionality marked complete.
- **Test emergence, not a scripted demo.** Use controlled fixtures for exact invariants and varied seeded simulations for outcomes. Establish a small reproducible suite of contrasting worlds (different material availability, geography, population and climate) and record how buildings, economies, knowledge and social structures diverge. Examine causality, not just variation or a random event count. Regression checks must permit multiple legitimate outcomes.
- **Instrument from the beginning.** Expose agent decisions, design candidates, rejected constraints, quantities, event provenance and update costs in inspectors or developer tools. Save and replay bugs using seed and command sequences. Keep performance baselines at each milestone.
- **Scope release honestly.** The full release must pass P15 and all mandatory requirements. A smaller interim release is allowed only if clearly labeled incomplete and playable; prioritize the foundation and architecture contract, do not bypass gates or represent deferred functionality as shipped. Experimental features remain non-blocking unless explicitly promoted by an approved scope change.

## Common acceptance invariants

1. Every completed spatial component has valid occupancy and connectivity; unsupported or inaccessible spaces are handled explicitly. Rendering and picking match the simulation.
2. Building functions and agent actions have accessible locations and appropriate resources; no goods or completed labor appear without an explicit source, including player interventions.
3. Material transfers, knowledge transmission, ownership changes and important historical events have coherent provenance. Approximation boundaries are documented.
4. A save/load round trip restores authoritative state; a replay with the same compatible build, initial state and command stream produces the same result under supported settings.
5. Every milestone has a repeatable scenario, automated invariants and an interactive playtest. New mechanics have a visible consequence or an inspection path; otherwise they are not ready.
6. Inherited predispositions, learned skills, social membership and available opportunities remain separate. No community identifier supplies an innate intelligence or hostility modifier. A deceased entity cannot act; its historical identity and relevant references remain valid.
7. Significant personal and collective events affect only actual dependencies; information reaches agents through modeled sources, not global notifications in their private beliefs. A peaceful outcome is always a supported trajectory. No scripted role- or identity-based violence.
8. Sector investments and fictional equipment use the same conserved resources and commitments as civilian production. No priority gives unlimited free capacity or an intrinsic civilization-wide advantage.
