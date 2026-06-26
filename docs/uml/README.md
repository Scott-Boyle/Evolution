# UML Documentation

Last updated: 2026-06-27

This folder contains UML documentation for the Evolution workspace. It captures the current architecture, key runtime flows, and type relationships for the Rust crates.

Files:
- `class_diagram.md` — class and type relationships for `evolution-core` and `evolution-cli`.
- `sequence_diagram.md` — runtime flow for a CLI experiment execution.
- `component_diagram.md` — high-level component relationships and crate boundaries.

Usage:
- Review these diagrams when changing core types, engine behavior, or CLI experiment wiring.
- Keep the PlantUML content in sync with code changes.

Notes:
- The markdown files include embedded PlantUML diagrams.
- If you use a PlantUML viewer, the diagrams can be rendered from the code blocks.
