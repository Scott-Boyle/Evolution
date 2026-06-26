# Export schema (Parquet + manifest)

Purpose: compact, columnar export for large simulations with a lightweight `manifest.json` for metadata.

Run layout
- `runs/{run_id}/manifest.json` — metadata and file list
- `runs/{run_id}/snapshots.parquet` — entity snapshots per timestep (columnar)
- `runs/{run_id}/events.parquet` — event log (birth/death/interactions)
- `runs/{run_id}/aggregates.parquet` — per-timestep aggregated stats (optional)

manifest.json example
{
  "run_id": "2026-06-26T12-00-00Z",
  "seed": 12345,
  "params": {
    "model": "quantum_like",
    "timestep_dt": 0.1,
    "space_dims": 3,
    "notes": "baseline run"
  },
  "files": {
    "snapshots": "snapshots.parquet",
    "events": "events.parquet",
    "aggregates": "aggregates.parquet"
  }
}

snapshots.parquet schema (recommended)
- `timestep` (int32)
- `entity_id` (int64)
- `x` (double)
- `y` (double)
- `z` (double) // omit or set to 0 for 2D runs
- `state` (fixed-size list<double> or binary) // compact state vector
- `energy` (double)
- `alive` (boolean)

events.parquet schema
- `timestep` (int32)
- `event_type` (string) // e.g., birth, death, interaction, measurement
- `entity_id` (int64)
- `target_id` (int64, nullable)
- `details` (string or binary JSON)

aggregates.parquet schema
- `timestep` (int32)
- `population` (int32)
- `avg_energy` (double)
- `diversity_metric` (double)

Notes
- Use Parquet compression (Snappy or Zstd) for speed and size.
- Keep `manifest.json` small and human-readable.
- For very large state vectors, store separate binary blobs and reference them by filename in `snapshots.parquet`.

Reader suggestions
- Python: `pyarrow` / `pandas` for fast exploration and plotting.
- Rust: `parquet` or `arrow2` crates to build fast readers/visualizers.
