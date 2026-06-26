# 02 — Architecture & Rust stack

Last updated: 2026-06-26

Goal
- Provide a concrete, high-performance Rust architecture for the quantum-informed evolution simulator.
- Recommend crates and module layout to keep the codebase modular, testable, and efficient.

High-level architecture
- Crates/workspaces:
  - `evolution-core` (library): core types, simulation engine, agents, physics, and export facilities.
  - `evolution-cli` (binary): command-line runner for headless experiments, configuration parsing, and run management.
  - `evolution-visualizer` (optional): small Rust or WebAssembly visualizer consuming Parquet/manifest outputs.
  - `examples` folder containing small runnable scenarios.

Core modules (in `evolution-core`)
- `types`: core structs (Agent, StateVector, Energy, Position, Event).
- `physics`: Hamiltonians, Lindblad channels, interaction kernels, and time integrators.
- `engine`: simulation loop, scheduling, parallelization, and resource accounting.
- `io`: export to Parquet/manifest, checkpointing, and logging.
- `metrics`: runtime statistics, performance counters, and experiment summaries.

Key types
- `Agent`:
  - `id: u64`
  - `position: Vec3` (or `Vec2`)
  - `state: SmallState` (fixed-size array wrapper for complex numbers)
  - `energy: f64`
  - `alive: bool`
- `SmallState`:
  - wrapper around `nalgebra` small complex vectors or a custom `ndarray` view.

Concurrency and performance
- Use `rayon` for data-parallel agent updates (map-reduce style updates per timestep).
- Minimize allocations: pre-allocate agent arrays and reuse buffers.
- Use `ahash` or `fxhash` for faster hashmaps when needed.
- Consider memory layout: store agents in Struct-of-Arrays (SoA) for SIMD-friendly processing when updating specific fields en masse.

Numerics
- Use `nalgebra` or `ndarray` for small-vector math. For complex numbers, use `num-complex`.
- For Parquet/Arrow exports, prefer `arrow2` + `parquet` crates for efficient writing.

Crate recommendations
- `rayon` — parallel iteration and processing.
- `nalgebra` — linear algebra for small fixed-size state vectors and transforms.
- `num-complex` — complex number support.
- `rand` — RNG with reproducible seeds (`SmallRng` or `ChaCha` as desired).
- `serde` + `serde_json` — manifest and config serialization.
- `clap` — CLI argument parsing.
- `arrow2` and `parquet` — Parquet writing and reader support.
- `log` + `env_logger` — runtime logging.
- `criterion` (dev-dependency) — benchmarking performance-critical kernels.

Design patterns
- Use trait abstractions for pluggable components:
  - `trait Hamiltonian { fn evolve(&self, state: &mut SmallState, dt: f64); }`
  - `trait Lindblad { fn apply(&self, state: &mut SmallState, dt: f64); }`
  - `trait Replicator { fn attempt_replicate(&self, agent_idx: usize, world: &mut World) -> Option<Agent>; }`
- Keep `Engine` generic over `R: Rng + Send` so experiments can require custom RNGs.

Testing & reproducibility
- Use `cargo test` with deterministic seeds for unit tests of physics kernels.
- Add an integration test that runs a short simulation and checks invariants (e.g., energy bookkeeping, event log format).

CLI & configuration
- `evolution-cli` should accept a `--config <path>` JSON/TOML file describing model parameters, and `--seed` override.
- Output folder layout matches `docs/export_schema.md`.

Example `Cargo.toml` (workspace)

[workspace]
members = ["evolution-core", "evolution-cli"]


Next steps
- Scaffold `Cargo.toml` and source files for `evolution-core` and `evolution-cli`.
- Implement minimal `Agent`, `Engine` and a tiny runnable demo that emits Parquet snapshots.

