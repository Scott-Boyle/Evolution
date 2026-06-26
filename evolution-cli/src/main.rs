use clap::Parser;
use evolution_core::{engine::Engine, io, types::Agent};
use rand::{rngs::StdRng, Rng, SeedableRng};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Parser)]
struct Args {
    #[clap(long, default_value = "runs/example_run")]
    out: PathBuf,

    #[clap(long)]
    config: Option<PathBuf>,

    #[clap(long)]
    seed: Option<u64>,

    #[clap(long)]
    steps: Option<usize>,

    #[clap(long, short = 'i')]
    snapshot_interval: Option<usize>,

    #[clap(long)]
    initial_agents: Option<usize>,

    #[clap(long)]
    run_id: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
struct ExperimentProfile {
    steps: usize,
    snapshot_interval: usize,
    initial_agents: usize,
    interaction_radius: f64,
    replication_energy: f64,
    replication_chance: f64,
    decoherence_rate: f64,
    movement_scale: f64,
    dt: f64,
    run_id: String,
}

impl Default for ExperimentProfile {
    fn default() -> Self {
        Self {
            steps: 100,
            snapshot_interval: 10,
            initial_agents: 100,
            interaction_radius: 1.0,
            replication_energy: 1.4,
            replication_chance: 0.04,
            decoherence_rate: 0.03,
            movement_scale: 0.1,
            dt: 0.1,
            run_id: "example_run".to_string(),
        }
    }
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let seed = args.seed.unwrap_or(42);
    let config = load_profile(args.config.as_deref())?;
    let profile = merge_profile(config, &args);

    let mut rng = StdRng::seed_from_u64(seed);
    let mut engine = Engine::new();
    engine.dt = profile.dt;
    engine.interaction_radius = profile.interaction_radius;
    engine.replication_energy = profile.replication_energy;
    engine.replication_chance = profile.replication_chance;
    engine.decoherence_rate = profile.decoherence_rate;
    engine.movement_scale = profile.movement_scale;

    for i in 0..profile.initial_agents {
        let x = (rng.gen::<f64>() - 0.5) * 2.0;
        let y = (rng.gen::<f64>() - 0.5) * 2.0;
        let z = (rng.gen::<f64>() - 0.5) * 2.0;
        engine.agents.push(Agent::new(i as u64, x, y, z));
    }

    let run_dir = args.out;
    fs::create_dir_all(&run_dir)?;
    io::write_manifest(
        &run_dir,
        &profile.run_id,
        seed,
        Some(serde_json::json!({
            "steps": profile.steps,
            "snapshot_interval": profile.snapshot_interval,
            "initial_agents": profile.initial_agents,
            "interaction_radius": profile.interaction_radius,
            "replication_energy": profile.replication_energy,
            "replication_chance": profile.replication_chance,
            "decoherence_rate": profile.decoherence_rate,
            "movement_scale": profile.movement_scale,
            "dt": profile.dt,
        })),
    )?;

    let mut event_log = Vec::new();
    let mut aggregates = Vec::new();

    for step in 0..profile.steps {
        let (events, aggregate) = engine.step(&mut rng, step + 1);
        event_log.extend(events);
        aggregates.push(aggregate);

        let should_snapshot = profile.snapshot_interval > 0
            && ((step + 1) % profile.snapshot_interval == 0 || step + 1 == profile.steps);
        if should_snapshot {
            export_timed_snapshot(&run_dir, step + 1, &engine.agents)?;
        }
    }

    io::export_events_parquet(&run_dir, &event_log).map_err(|e| anyhow::anyhow!(e))?;
    io::export_aggregates_parquet(&run_dir, &aggregates).map_err(|e| anyhow::anyhow!(e))?;

    println!(
        "Wrote run {} to {:?} with {} agents, {} events, and timed snapshots every {} steps",
        profile.run_id,
        run_dir,
        engine.agents.len(),
        event_log.len(),
        profile.snapshot_interval
    );
    Ok(())
}

fn load_profile(config: Option<&Path>) -> anyhow::Result<ExperimentProfile> {
    if let Some(path) = config {
        let content = fs::read_to_string(path)?;
        let profile = serde_json::from_str(&content)?;
        Ok(profile)
    } else {
        Ok(ExperimentProfile::default())
    }
}

fn merge_profile(mut profile: ExperimentProfile, args: &Args) -> ExperimentProfile {
    if let Some(steps) = args.steps {
        profile.steps = steps;
    }
    if let Some(interval) = args.snapshot_interval {
        profile.snapshot_interval = interval;
    }
    if let Some(initial_agents) = args.initial_agents {
        profile.initial_agents = initial_agents;
    }
    if let Some(run_id) = &args.run_id {
        profile.run_id = run_id.clone();
    }
    profile
}

fn export_timed_snapshot(run_dir: &Path, step: usize, agents: &[Agent]) -> anyhow::Result<()> {
    let snapshot_dir = run_dir.join(format!("snapshots_{:04}", step));
    fs::create_dir_all(&snapshot_dir)?;
    io::export_snapshots_csv(&snapshot_dir, agents)?;
    io::export_snapshots_parquet(&snapshot_dir, agents).map_err(|e| anyhow::anyhow!(e))?;
    Ok(())
}
