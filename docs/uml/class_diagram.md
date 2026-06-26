# Class Diagram

Last updated: 2026-06-27

This document captures the main types and relationships in the Evolution workspace.

```plantuml
@startuml
package "evolution-core" {
  class Agent {
    +u64 id
    +Vec3 position
    +StateVector state
    +f64 energy
    +bool alive
    +u32 age
    +apply_decay(amount: f64)
    +is_active() : bool
  }

  class Vec3 {
    +f64 x
    +f64 y
    +f64 z
    +magnitude() : f64
    +normalized() : Vec3
  }

  class StateVector {
    +[f64; 2] amplitudes
    +coherence() : f64
    +evolve(phase: f64)
    +decohere(strength: f64, rng)
    +mutate(amount: f64, rng)
  }

  class Event {
    +usize timestep
    +String event_type
    +u64 entity_id
    +Option<u64> target_id
    +String details
  }

  class Aggregate {
    +usize timestep
    +usize population
    +f64 avg_energy
    +f64 avg_coherence
    +f64 diversity_metric
  }

  class Engine {
    +Vec<Agent> agents
    +f64 dt
    +f64 interaction_radius
    +f64 replication_energy
    +f64 replication_chance
    +f64 decoherence_rate
    +f64 movement_scale
    +step(rng, timestep: usize) : (Vec<Event>, Aggregate)
  }
}

package "evolution-cli" {
  class Args {
    +PathBuf out
    +Option<PathBuf> config
    +Option<u64> seed
    +Option<usize> steps
    +Option<usize> snapshot_interval
    +Option<usize> initial_agents
    +Option<String> run_id
  }

  class ExperimentProfile {
    +usize steps
    +usize snapshot_interval
    +usize initial_agents
    +f64 interaction_radius
    +f64 replication_energy
    +f64 replication_chance
    +f64 decoherence_rate
    +f64 movement_scale
    +f64 dt
    +String run_id
  }
}

Engine --> Agent
Engine --> Event
Engine --> Aggregate
Engine --> Vec3
Engine --> StateVector
Args --> ExperimentProfile : merge_profile()
ExperimentProfile --> Engine : configure
@enduml
```

## Notes
- `evolution-core` implements the simulation engine and export utilities.
- `evolution-cli` configures the experiment and orchestrates timed exports.
