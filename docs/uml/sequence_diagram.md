# Sequence Diagram

Last updated: 2026-06-27

This diagram shows the runtime flow for a CLI experiment execution.

```plantuml
@startuml
actor User
participant "evolution-cli" as CLI
participant "ExperimentProfile"
participant Engine
participant "evolution-core::io" as IO
participant "File System" as FS

User -> CLI: run command
CLI -> ExperimentProfile: load_profile()
CLI -> ExperimentProfile: merge_profile(args)
CLI -> Engine: new()
CLI -> Engine: initialize agents
CLI -> IO: write_manifest(run_dir, run_id, seed, metadata)
loop for each timestep
  CLI -> Engine: step(rng, timestep)
  Engine -> Engine: update agents
  Engine --> CLI: (events, aggregate)
  CLI -> IO: append event/aggregate buffers
  alt snapshot step
    CLI -> IO: export_snapshots_csv(snapshot_dir, agents)
    CLI -> IO: export_snapshots_parquet(snapshot_dir, agents)
  end
end
CLI -> IO: export_events_parquet(run_dir, events)
CLI -> IO: export_aggregates_parquet(run_dir, aggregates)
IO -> FS: write parquet and manifest files
@enduml
```

## Notes
- Snapshot export is conditional on `snapshot_interval`.
- Events and aggregates are collected during the timestep loop and written at the end.
