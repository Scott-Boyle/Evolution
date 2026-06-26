# 03 — Implementation

Last updated: 2026-06-27

This document maps the current codebase to the design and shows how the core engine, exports, and CLI are implemented.

## Goals

- Document the current Rust implementation of the simulation engine.
- Show how `evolution-cli` configures and runs experiments.
- Identify the next practical implementation priorities.

## Project layout

- `evolution-core`
  - `src/types.rs` — the core data model: `Agent`, `Vec3`, `StateVector`, `Event`, and `Aggregate`.
  - `src/engine.rs` — the simulation engine and timestep update logic.
  - `src/io.rs` — export helpers for CSV and Parquet output plus manifest writing.
- `evolution-cli`
  - `src/main.rs` — CLI argument parsing, experiment profile loading, run orchestration, and timed exports.
- `docs` — documentation and schema definitions.

## `evolution-core` implementation

### `types.rs`

This module defines the main domain objects:

- `Vec3` for 3D position and vector math.
- `StateVector` for the agent's internal quantum-like state.
- `Agent` for an entity with position, energy, state, alive status, and age.
- `Event` for recording discrete occurrences such as birth and death.
- `Aggregate` for timestep-level statistics.

The current code uses a compact state vector of length 2 and keeps the agent model lightweight.

### `engine.rs`

The `Engine` struct holds simulation parameters and the list of agents:

- `dt`
- `interaction_radius`
- `replication_energy`
- `replication_chance`
- `decoherence_rate`
- `movement_scale`
- `agents`

The key entrypoint is:

- `Engine::step(&mut self, rng: &mut impl Rng, timestep: usize) -> (Vec<Event>, Aggregate)`

Current behavior:

- Precomputes agent positions to compute neighbor forces without borrowing conflicts.
- Applies force-driven motion and stochastic noise to each active agent.
- Applies decay and coherent/decoherent evolution to the internal state.
- Generates `Event::death` when an agent dies or becomes incoherent.
- Generates `Event::birth` when replication conditions are met.
- Extends the agent list with new offspring.
- Computes aggregate statistics: population, average energy, average coherence, and diversity metric.

### `io.rs`

The export module provides three main sinks:

- `write_manifest(run_dir, run_id, seed, metadata)`
- `export_snapshots_csv(run_dir, agents)`
- `export_snapshots_parquet(run_dir, agents)`
- `export_events_parquet(run_dir, events)`
- `export_aggregates_parquet(run_dir, aggregates)`

Current Parquet export behavior:

- Uses a message-type schema for snapshots, events, and aggregates.
- Writes rows column-wise with `SerializedFileWriter`.
- Handles nullable `target_id` using definition and repetition level arrays.
- Snapshot exports now include `state0` and `state1` columns, encoding the agent's internal `StateVector`.

The `StateVector` type exposes an `encode()` method that converts the complex-like amplitude pair into two doubles for export.

### Tests

`evolution-core` already includes tests for:

- Snapshot Parquet roundtrip.
- Engine step behavior (movement, energy decay, replication).
- Event and aggregate Parquet export roundtrip.

These tests anchor the current implementation and protect export semantics.
A new end-to-end regression test now covers the full pipeline:

- `evolution-cli` runs a single-step experiment and writes timed snapshot exports.
- `evolution-visualizer` consumes the generated CSV snapshot and writes `scatter.csv`.
- The integration test verifies both snapshot export and scatter export behavior.
## `evolution-cli` implementation

### `main.rs`

The CLI performs the following steps:

1. Parse arguments with `clap`.
2. Load `ExperimentProfile` from JSON if `--config` is provided.
3. Merge command-line overrides.
4. Seed the RNG and initialize the `Engine`.
5. Create initial agents with random positions.
6. Write `manifest.json` including run metadata.
7. Run the timestep loop:
   - call `engine.step(...)`
   - collect events and aggregates
   - export CSV/Parquet snapshots at configured intervals
8. Write final event and aggregate Parquet files.

The current implementation is already a working prototype for experiment orchestration.

## Implementation status

What is implemented:

- Core agent and engine model
- Stepwise evolution, death, and replication
- Parquet exports for snapshots, events, and aggregates
- CLI-driven experiment profiles and run manifests
- Integration test coverage for CLI exports

What is still pending or worth strengthening:

- More detailed physics kernels for the quantum-like state update.
- Better separation of concerns: split physics, evolution, and reproduction into smaller traits/modules.
- Full `snapshot` schema with `timestep` and state-vector encoding.
- More robust event typing and richer `details` content.
- A visualization pipeline or dedicated reader.

## Next implementation priorities

1. Improve the `Engine` design by factoring physics into pluggable components:
   - `trait Hamiltonian`
   - `trait Decoherence`
   - `trait Replicator`
2. Add a stronger snapshot record schema with `timestep` and potentially a fixed-size `state` field.
3. Add targeted tests for the CLI experiment flow and the manifest content.
4. Add an example configuration JSON and a documented `runs/example_run` output reference.

## Immediate next step

- Expand the engine prototype by adding a dedicated physics pipeline and explicit timestep/state export.
- Keep the docs up to date with the new code and design changes.
