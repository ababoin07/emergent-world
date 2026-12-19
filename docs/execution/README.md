# Development plan — fifteen playable milestones

This is the single authoritative product specification and execution plan. The only milestones are P01–P15. All requirements are mandatory unless explicitly identified as experimental or optional. Later packages extend earlier capabilities without weakening them.

## Contents

- [Delivery order and dependencies](#delivery-order-and-dependencies)
- [Agent execution protocol](execution-protocol.md)
- [Universal exit gate](universal-exit-gate.md)
- [Milestones P01–P15](milestones/README.md)
- [Requirement ownership and change control](#requirement-ownership-and-change-control)

## Delivery order and dependencies

The plan defines 111 work packages across 15 successive playable milestones. Each milestone depends on the signed-off preceding milestone; P01 starts with the repository audit. Within a milestone the listed package order is the default dependency order (not necessarily numerical order). After audit, agents may document explicit interface dependencies and parallelize independent tasks, provided no prerequisite or gate is skipped. Do not start a later milestone until the preceding milestone has passed. Keep the main version playable. Package IDs are stable; subdivide packages into bounded subtasks where useful without adding milestones or weakening acceptance criteria. No artificial limit applies to the number of tasks, packages or milestones completed per session; continue through eligible work until completion, an execution limit or an unresolved blocker. Maintain a single normative specification and record actual progress separately.

## Requirement ownership and change control

Each package is accountable for its detailed requirements and acceptance evidence. Cross-cutting contracts apply wherever relevant. Track subtask dependencies, actual verification and blockers in the repository records; never weaken mandatory requirements without explicit approval. The package plan is the sole delivery schedule.
