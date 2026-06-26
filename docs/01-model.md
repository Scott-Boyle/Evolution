# 01 — Scientific model: quantum-informed evolution

Last updated: 2026-06-26

Purpose
- Define the conceptual and mathematical model that guides the simulation engine.
- Capture key quantum behaviors (superposition, entanglement, measurement/decoherence) while keeping the model computationally tractable for large discrete-agent simulations.
- Support emergent selection: no explicit GA operators; selection arises from stability, replication and interactions.

High-level overview
- Entities: discrete agents composed of a small number of internal "sub-quantum" degrees of freedom.
- Each agent holds a compact quantum-like state (a vector in a low-dimensional Hilbert space) and interacts with nearby agents and an environment (a bath) via simplified Hamiltonian terms and dissipative channels.
- Evolutionary dynamics are emergent: agents that form stable, low-energy, and replicating configurations persist and proliferate; instability or high decoherence leads to decay.

Assumptions & scope
- We model quantum features at a coarse-grained level — the simulation is not a full-scale quantum many-body solver. Instead we approximate open quantum-system dynamics using tractable operators (state vectors, density matrices with small dimension, or stochastic unravelings).
- Space and time are discretized: the simulation runs on timesteps and agents occupy positions in continuous or discretized space (2D/3D). The user selected large-scale runs (10k+ agents), so efficiency is primary.
- Environmental decoherence is significant: realistic quantum coherence is only preserved locally and transiently. Decoherence and measurement-like events are modelled explicitly and drive selection.
- No requirement for quantum hardware; everything is simulated classically.

Agent state representation
- For each agent we use a compact state representation of dimension D (e.g., D=2..16 depending on desired fidelity). Options:
  - Pure-state vector |ψ⟩ ∈ C^D (if we approximate closed or weakly open dynamics via stochastic unravelling).
  - Density matrix ρ ∈ C^{D×D} for explicit mixed states and simple Lindblad updates.
- Choose D small to keep memory/time manageable. For many scenarios D=2 (a qubit-like internal state) is a useful starting point.

Dynamics — overview
- Deterministic evolution: a local Hamiltonian H_agent governs coherent internal evolution between timesteps.
- Dissipative evolution: Lindblad-like operators L_k implement decoherence, energy exchange with the environment, and measurement-like state collapse.
- Interactions: pairwise (or short-range) interaction terms couple agents' states and positions, creating entanglement-like correlations and exchange of excitations/energy.
- Stochastic events: spontaneous localization, measurements, or noise-driven transitions model random environmental interactions.

Representative update (per agent, per timestep)
- Coherent step (small dt):
  $\displaystyle |\psi\rangle \leftarrow e^{-iH\,dt/\hbar}|\psi\rangle$ (or via a truncated integrator)
- Dissipative step: apply simplified Lindblad map
  $\displaystyle \rho\leftarrow \rho + dt\,\mathcal{L}(\rho)$
  where $\mathcal{L}$ encodes dominant decoherence channels (dephasing, amplitude damping).
- Measurement / collapse: with probability p(dt) perform a projective readout on a selected observable; outcomes affect agent behaviour (e.g., trigger replication) and are logged.

Emergent replication and selection
- Replication is not an explicit genotype/phenotype operator. Instead:
  - Certain multi-agent configurations and internal state patterns create a physical condition (resource gradients, catalytic couplings) where copying or templating events probabilistically occur.
  - Replication events consume local resources/energy and produce new agents whose internal states are noisy copies of templates (introducing variation).
  - Stability (low internal energy and resistance to decoherence) increases expected lifetime and replication likelihood.
- Selection arises as configurations with higher replication rates and longer lifetimes become overrepresented.

Energy, resources, and conservation
- Agents have an `energy` scalar representing usable free energy.
- Interactions and internal dynamics exchange energy with the environment; replication costs energy.
- Simple bookkeeping enforces approximate local conservation: injections and sinks (external driving and dissipation) are explicit simulation parameters.

Spatial model
- Agents inhabit continuous 2D/3D space with short-range interaction radius r_int.
- Force-like terms can be used for movement (diffusion, chemotaxis-like gradients) or agents can be stationary templates.

Observables and metrics
- Per-agent: lifespan, energy, replication events, coherence (off-diagonal magnitude), state descriptors.
- System-level: population size, diversity metrics (state-space coverage), mean energy, entropy-like measures, event rates.

Computational approximations and efficiency
- Use small D and sparse interactions to meet large-scale targets (10k+ agents).
- Use stochastic unraveling (quantum trajectories) when using pure states — this avoids storing full density matrices for every agent.
- Parallelize agent updates via data-parallel crates (e.g., `rayon` in Rust) and compact binary exports (Parquet) for post hoc analysis/visualization.
- Optionally use reduced-order representations (projected state vectors, low-rank density matrices) for large runs.

Validation & limitations
- This model is a coarse-grained, conceptual simulator — not a substitute for physics-grade quantum simulations.
- Validate components by comparing limiting cases to known behaviors: pure decoherence models, simple two-agent entanglement decay, and conservation checks.
- Track reproducibility via fixed seeds and manifests; store full event logs for post-mortem analysis.

Open questions / choices to make next
- Choose internal dimension D (start with D=2).
- Decide on a specific Lindblad operator set (dephasing + amplitude damping recommended initially).
- Define exact replication mechanism parameters (energy cost, templating probability, mutation noise distribution).

Links
- Export format and readers: [docs/export_schema.md](export_schema.md)
- Implementation notes and architecture: [docs/02-architecture.md](02-architecture.md)


