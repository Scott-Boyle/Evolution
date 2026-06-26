use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn zero() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }

    pub fn magnitude(self) -> f64 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    pub fn distance(self, other: Self) -> f64 {
        self.sub(other).magnitude()
    }

    pub fn normalized(self) -> Self {
        let mag = self.magnitude();
        if mag == 0.0 {
            Self::zero()
        } else {
            Self::new(self.x / mag, self.y / mag, self.z / mag)
        }
    }

    pub fn scale(self, factor: f64) -> Self {
        Self::new(self.x * factor, self.y * factor, self.z * factor)
    }

    pub fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }

    pub fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

pub trait PhysicsState {
    fn coherence(&self) -> f64;
    fn evolve<R: Rng>(&mut self, phase: f64, rng: &mut R);
    fn decohere<R: Rng>(&mut self, strength: f64, rng: &mut R);
    fn mutate<R: Rng>(&mut self, amount: f64, rng: &mut R);
    fn encode(&self) -> [f64; 2];
}

#[derive(Serialize, Clone, Debug)]
pub struct StateVector {
    pub amplitudes: [f64; 2],
}

impl StateVector {
    pub fn new() -> Self {
        Self {
            amplitudes: [1.0, 0.0],
        }
    }

    pub fn coherence(&self) -> f64 {
        (self.amplitudes[0].powi(2) + self.amplitudes[1].powi(2)).sqrt()
    }

    pub fn normalize(&mut self) {
        let norm = self.coherence();
        if norm > 0.0 {
            self.amplitudes[0] /= norm;
            self.amplitudes[1] /= norm;
        }
    }

    pub fn evolve(&mut self, phase: f64) {
        let cos = phase.cos();
        let sin = phase.sin();
        let a = self.amplitudes[0];
        let b = self.amplitudes[1];
        self.amplitudes[0] = a * cos - b * sin;
        self.amplitudes[1] = a * sin + b * cos;
        self.normalize();
    }

    pub fn decohere(&mut self, strength: f64, rng: &mut impl Rng) {
        self.amplitudes[0] *= 1.0 - strength;
        self.amplitudes[1] *= 1.0 - strength;
        let noise = (rng.gen::<f64>() - 0.5) * strength;
        let index = rng.gen_range(0..2);
        self.amplitudes[index] += noise;
        self.normalize();
    }

    pub fn mutate(&mut self, amount: f64, rng: &mut impl Rng) {
        self.amplitudes[0] += (rng.gen::<f64>() - 0.5) * amount;
        self.amplitudes[1] += (rng.gen::<f64>() - 0.5) * amount;
        self.normalize();
    }

    pub fn encode(&self) -> [f64; 2] {
        self.amplitudes
    }
}

impl PhysicsState for StateVector {
    fn coherence(&self) -> f64 {
        self.coherence()
    }

    fn evolve<R: Rng>(&mut self, phase: f64, _rng: &mut R) {
        self.evolve(phase);
    }

    fn decohere<R: Rng>(&mut self, strength: f64, rng: &mut R) {
        self.decohere(strength, rng);
    }

    fn mutate<R: Rng>(&mut self, amount: f64, rng: &mut R) {
        self.mutate(amount, rng);
    }

    fn encode(&self) -> [f64; 2] {
        self.encode()
    }
}

#[derive(Serialize, Clone, Debug)]
pub struct Agent {
    pub id: u64,
    pub position: Vec3,
    pub state: StateVector,
    pub energy: f64,
    pub alive: bool,
    pub age: u32,
}

impl Agent {
    pub fn new(id: u64, x: f64, y: f64, z: f64) -> Self {
        Self {
            id,
            position: Vec3::new(x, y, z),
            state: StateVector::new(),
            energy: 1.0,
            alive: true,
            age: 0,
        }
    }

    pub fn apply_decay(&mut self, amount: f64) {
        self.energy -= amount;
        if self.energy <= 0.0 {
            self.alive = false;
        }
    }

    pub fn is_active(&self) -> bool {
        self.alive && self.energy > 0.0
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Event {
    pub timestep: usize,
    pub event_type: String,
    pub entity_id: u64,
    pub target_id: Option<u64>,
    pub details: String,
}

impl Event {
    pub fn birth(timestep: usize, child_id: u64, parent_id: u64) -> Self {
        Self {
            timestep,
            event_type: "birth".to_string(),
            entity_id: child_id,
            target_id: Some(parent_id),
            details: "replication".to_string(),
        }
    }

    pub fn death(timestep: usize, entity_id: u64, reason: &str) -> Self {
        Self {
            timestep,
            event_type: "death".to_string(),
            entity_id,
            target_id: None,
            details: reason.to_string(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Aggregate {
    pub timestep: usize,
    pub population: usize,
    pub avg_energy: f64,
    pub avg_coherence: f64,
    pub diversity_metric: f64,
}

impl Aggregate {
    pub fn new(
        timestep: usize,
        population: usize,
        avg_energy: f64,
        avg_coherence: f64,
        diversity_metric: f64,
    ) -> Self {
        Self {
            timestep,
            population,
            avg_energy,
            avg_coherence,
            diversity_metric,
        }
    }
}
