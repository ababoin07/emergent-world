# PROGRESS.md — Current progress

## Last verified state

- **Build:** ✅ Passing (cargo build, no warnings)
- **Tests:** ✅ 47/47 passing
- **Graphical renderer:** ✅ Implemented (minifb, isometric projection)
- **Rendering verified:** ✅ Frame dumped to image, pixel colors validated
- **Date:** 2025-01-15

## Milestone P01 — COMPLETE ✅

All 8 work packages verified:
- P01.01: Repository audit and native build
- P01.02: Clock and multirate scheduler
- P01.03: Terrain, coordinates, and isometric presentation
- P01.04: Action registry and planning
- P01.05: Life events, households and claims
- P01.06: Founding animals and inherited ecology
- P01.07: Historical identity and persistence
- P01.08: First playable tools and session

## Renderer

- **Library:** minifb 0.29 (MIT) — window + pixel buffer
- **Projection:** Isometric, 32x16 tiles, 2:1 ratio
- **Algorithm:** Painter's algorithm (sorted by x+y), diamond tiles
- **Features:** Terrain with elevation shading, entity sprites, camera pan, zoom, pause/step, click-to-select
- **Controls:** Arrows (pan), Space (pause), . (step), +/- (zoom), Click (inspect), Esc (quit)
- **Verification:** Rendered frame analyzed — all palette colors present (water, sand, grass, forest, people, animals)
- **Note:** Sandbox has no display server; window fallback to headless works. On a desktop machine, `cargo run` opens the interactive window.

## Project Statistics

- **Total tests:** 47 passing
- **Dependencies:** minifb (windowing/graphics only)
- **Modules:** core, sim, world, entities, social, io, render
- **Binary targets:** emergent-worlds (game), render_preview (off-screen frame dump)

## Next: P02 — Individual intelligence, development and social life

Ready to begin when you are.
