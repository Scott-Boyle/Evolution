use crate::types::{Agent, Aggregate, Event, PhysicsState, Vec3};
use rand::Rng;

pub trait PhysicsBehavior {
    fn apply_agent_motion<R: Rng>(
        agent: &mut Agent,
        neighbor_force: Vec3,
        movement_scale: f64,
        rng: &mut R,
    );
    fn apply_internal_dynamics<R: Rng>(
        agent: &mut Agent,
        dt: f64,
        decoherence_rate: f64,
        rng: &mut R,
    );
    fn apply_environmental_decay(agent: &mut Agent, neighbor_force: Vec3, dt: f64);
    fn agent_should_die(agent: &Agent) -> bool;
    fn try_replicate<R: Rng>(
        agent: &mut Agent,
        timestep: usize,
        next_id: &mut u64,
        offspring: &mut Vec<Agent>,
        events: &mut Vec<Event>,
        replication_energy: f64,
        replication_chance: f64,
        rng: &mut R,
    );
}

pub struct Engine {
    pub agents: Vec<Agent>,
    pub dt: f64,
    pub interaction_radius: f64,
    pub replication_energy: f64,
    pub replication_chance: f64,
    pub decoherence_rate: f64,
    pub movement_scale: f64,
}

impl Engine {
    pub fn new() -> Self {
        Self {
            agents: Vec::new(),
            dt: 0.1,
            interaction_radius: 1.0,
            replication_energy: 1.4,
            replication_chance: 0.04,
            decoherence_rate: 0.03,
            movement_scale: 0.1,
        }
    }

    pub fn step(&mut self, rng: &mut impl Rng, timestep: usize) -> (Vec<Event>, Aggregate) {
        let positions: Vec<Vec3> = self.agents.iter().map(|agent| agent.position).collect();
        let mut next_id = self.agents.iter().map(|agent| agent.id).max().unwrap_or(0) + 1;
        let mut offspring = Vec::new();
        let mut events = Vec::new();

        for (index, agent) in self.agents.iter_mut().enumerate() {
            if !agent.is_active() {
                continue;
            }

            let neighbor_force =
                Engine::compute_neighbor_force(index, &positions, self.interaction_radius);
            Engine::apply_agent_motion(agent, neighbor_force, self.movement_scale, rng);
            Engine::apply_internal_dynamics(agent, self.dt, self.decoherence_rate, rng);
            Engine::apply_environmental_decay(agent, neighbor_force, self.dt);
            agent.age = agent.age.saturating_add(1);

            if Engine::agent_should_die(agent) {
                agent.alive = false;
                events.push(Event::death(timestep, agent.id, "energy_or_coherence"));
                continue;
            }

            Engine::try_replicate(
                agent,
                timestep,
                &mut next_id,
                &mut offspring,
                &mut events,
                self.replication_energy,
                self.replication_chance,
                rng,
            );
        }

        self.agents.extend(offspring);
        let aggregate = self.compute_aggregate(timestep);
        (events, aggregate)
    }

    fn compute_aggregate(&self, timestep: usize) -> Aggregate {
        let active_agents: Vec<&Agent> = self
            .agents
            .iter()
            .filter(|agent| agent.is_active())
            .collect();
        let population = active_agents.len();
        let avg_energy =
            active_agents.iter().map(|agent| agent.energy).sum::<f64>() / population.max(1) as f64;
        let avg_coherence = active_agents
            .iter()
            .map(|agent| agent.state.coherence())
            .sum::<f64>()
            / population.max(1) as f64;
        let diversity_metric = self.compute_diversity(population, avg_energy);
        Aggregate::new(
            timestep,
            population,
            avg_energy,
            avg_coherence,
            diversity_metric,
        )
    }

    fn compute_neighbor_force(index: usize, positions: &[Vec3], interaction_radius: f64) -> Vec3 {
        let origin = positions[index];
        let mut force = Vec3::zero();

        for (other_index, &other_position) in positions.iter().enumerate() {
            if other_index == index {
                continue;
            }
            let separation = other_position.sub(origin);
            let distance = separation.magnitude();
            if distance > 0.0 && distance < interaction_radius {
                force = force.add(separation.normalized().scale(1.0 / distance));
            }
        }

        force
    }

    fn compute_diversity(&self, population: usize, avg_energy: f64) -> f64 {
        if population == 0 {
            return 0.0;
        }

        let total_diff: f64 = self
            .agents
            .iter()
            .filter(|agent| agent.is_active())
            .map(|agent| (agent.energy - avg_energy).abs())
            .sum();

        total_diff / population as f64
    }
}

impl PhysicsBehavior for Engine {
    fn apply_agent_motion<R: Rng>(
        agent: &mut Agent,
        neighbor_force: Vec3,
        movement_scale: f64,
        rng: &mut R,
    ) {
        let noise = Vec3::new(
            (rng.gen::<f64>() - 0.5) * movement_scale,
            (rng.gen::<f64>() - 0.5) * movement_scale,
            (rng.gen::<f64>() - 0.5) * movement_scale,
        );
        let drift = neighbor_force.scale(0.4);
        agent.position = agent.position.add(drift).add(noise);
    }

    fn apply_internal_dynamics<R: Rng>(
        agent: &mut Agent,
        dt: f64,
        decoherence_rate: f64,
        rng: &mut R,
    ) {
        PhysicsState::evolve(&mut agent.state, dt * 0.8, rng);
        PhysicsState::decohere(&mut agent.state, decoherence_rate * dt, rng);
    }

    fn apply_environmental_decay(agent: &mut Agent, neighbor_force: Vec3, dt: f64) {
        let movement_cost = neighbor_force.magnitude() * 0.02 + 0.001;
        agent.apply_decay(dt * 0.02 + movement_cost);
    }

    fn agent_should_die(agent: &Agent) -> bool {
        !agent.is_active() || agent.state.coherence() < 0.1
    }

    fn try_replicate<R: Rng>(
        agent: &mut Agent,
        timestep: usize,
        next_id: &mut u64,
        offspring: &mut Vec<Agent>,
        events: &mut Vec<Event>,
        replication_energy: f64,
        replication_chance: f64,
        rng: &mut R,
    ) {
        if agent.energy > replication_energy && rng.gen_bool(replication_chance.min(1.0)) {
            let mut child = agent.clone();
            child.id = *next_id;
            *next_id += 1;
            child.age = 0;
            child.energy = agent.energy * 0.4;
            child.position = agent.position.add(Vec3::new(0.05, 0.05, 0.0));
            child.state.mutate(0.15, rng);
            agent.energy *= 0.6;
            events.push(Event::birth(timestep, child.id, agent.id));
            offspring.push(child);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    #[test]
    fn step_moves_active_agents_and_reduces_energy() {
        let mut engine = Engine::new();
        engine.agents.push(Agent::new(0, 0.0, 0.0, 0.0));

        let initial_energy = engine.agents[0].energy;
        let mut rng = StdRng::seed_from_u64(123);
        engine.step(&mut rng, 1);

        let agent = &engine.agents[0];
        assert!(
            agent.energy < initial_energy,
            "energy should decrease after a step"
        );
        assert!(
            agent.position.x != 0.0 || agent.position.y != 0.0 || agent.position.z != 0.0,
            "agent should move in space"
        );
    }

    #[test]
    fn high_energy_agent_can_replicate_when_chance_is_one() {
        let mut engine = Engine::new();
        engine.replication_chance = 1.0;
        let mut agent = Agent::new(0, 0.0, 0.0, 0.0);
        agent.energy = engine.replication_energy + 0.5;
        engine.agents.push(agent);

        let mut rng = StdRng::seed_from_u64(42);
        engine.step(&mut rng, 1);

        assert_eq!(
            engine.agents.len(),
            2,
            "replication should create one offspring"
        );
        assert!(engine.agents.iter().any(|candidate| candidate.id != 0));
        assert!(
            engine.agents.iter().any(|candidate| candidate.age == 0),
            "newly replicated offspring should start with age 0"
        );
    }

    #[test]
    fn low_energy_agent_emits_death_event() {
        let mut engine = Engine::new();
        let mut agent = Agent::new(0, 0.0, 0.0, 0.0);
        agent.energy = 0.02;
        engine.agents.push(agent);
        engine.dt = 1.0;
        engine.movement_scale = 0.0;
        engine.interaction_radius = 0.0;

        let mut rng = StdRng::seed_from_u64(123);
        let (events, aggregate) = engine.step(&mut rng, 1);

        assert_eq!(events.len(), 1, "one death event should be emitted");
        assert_eq!(events[0].event_type, "death");
        assert_eq!(events[0].entity_id, 0);
        assert_eq!(
            aggregate.population, 0,
            "dead agent should not count as active population"
        );
    }

    #[test]
    fn aggregate_metrics_reflect_active_population() {
        let mut engine = Engine::new();
        let active = Agent::new(0, 0.0, 0.0, 0.0);
        let mut dead = Agent::new(1, 1.0, 1.0, 1.0);
        dead.energy = 0.0;
        dead.alive = false;
        engine.agents.push(active);
        engine.agents.push(dead);

        let mut rng = StdRng::seed_from_u64(321);
        let (_events, aggregate) = engine.step(&mut rng, 1);

        assert_eq!(aggregate.population, 1);
        assert!(
            aggregate.avg_energy > 0.0,
            "average energy should be computed for active agents"
        );
    }
}
