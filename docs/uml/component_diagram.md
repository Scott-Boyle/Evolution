# Component Diagram

Last updated: 2026-06-27

This document describes the high-level component relationships in the Evolution workspace.

```plantuml
@startuml
package "Evolution Workspace" {
  [evolution-cli] as CLI
  [evolution-core] as Core
  [Run Directory] as RunDir
  [docs] as Docs
}

CLI --> Core : depends on
Core --> [types] : provides
Core --> [engine] : provides
Core --> [io] : provides
CLI --> RunDir : writes outputs
Core --> RunDir : exports Parquet + manifest
Docs --> Core : documents
Docs --> CLI : documents

note right of Core
  Core contains:
  - types.rs
  - engine.rs
  - io.rs
end note

note left of CLI
  CLI contains:
  - main.rs
  - experiment profile loader
  - timed snapshot orchestration
end note
@enduml
```

## Notes
- `evolution-cli` is the runtime entrypoint.
- `evolution-core` is the shared library for simulation logic and exports.
- The `Run Directory` holds produced Parquet and manifest files.
