# Evolution (workspace)

Rust workspace for the sub-quantum evolution simulator.

This project now exports agent snapshots with encoded internal state in both CSV and Parquet formats. Each snapshot row includes `state0` and `state1` columns that represent the agent's `StateVector` amplitudes.

Example CSV snapshot output:

```csv
id,x,y,z,state0,state1,energy,alive
1,0.0,0.0,0.0,1.0,0.0,1.0,true
```

Use `cargo run -p evolution-cli -- --out runs/example_run --seed 42 --steps 1 --snapshot-interval 1` to execute the small demo and generate a snapshot.

### New export path

The simulator now writes timed snapshot exports to subfolders under the run directory. Each snapshot folder contains both:

- `snapshots.csv` — CSV snapshot export with `state0` and `state1`
- `snapshots.parquet` — Parquet snapshot export using the same schema

The visualizer also generates a simple 2D scatter export from the first snapshot:

- `snapshots_0001/scatter.csv` — columns: `x,y,state0,state1,alive`

Example workflow:

```bash
cargo run -p evolution-cli -- --out runs/example_run --seed 42 --steps 1 --snapshot-interval 1
cargo run -p evolution-visualizer
```

The visualizer reads `runs/example_run/snapshots_0001/snapshots.csv` and prints summary metrics, then writes `runs/example_run/snapshots_0001/scatter.csv` for plotting.

### End-to-end pipeline coverage

This repository now includes regression coverage for the full export + visualization pipeline.

- `evolution-cli` exports timed snapshots to `runs/<out>/snapshots_XXXX/` folders.
- Each snapshot folder contains both `snapshots.csv` and `snapshots.parquet`.
- `evolution-visualizer` consumes the CSV snapshot and writes `scatter.csv`.
- The integration test `evolution-cli/tests/cli_integration.rs` runs `evolution-cli`, then invokes `evolution-visualizer` against the generated snapshot and verifies the scatter export.
