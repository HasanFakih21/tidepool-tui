use rand::{Rng, SeedableRng, rngs::StdRng};
use serde::{Deserialize, Serialize};

pub const WORLD_WIDTH: f64 = 96.0;
pub const WORLD_HEIGHT: f64 = 28.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Aquarium {
    pub tick: u64,
    pub fish: Vec<Fish>,
    pub plants: Vec<Plant>,
    pub bubbles: Vec<Bubble>,
    pub food: Vec<Food>,
    pub event_log: Vec<String>,
    pub theme_index: usize,
    pub water_clarity: f64,
    pub next_id: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fish {
    pub id: u64,
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub hunger: f64,
    pub energy: f64,
    pub color: FishColor,
    pub personality: Personality,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plant {
    pub x: f64,
    pub height: u16,
    pub sway: f64,
    pub health: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bubble {
    pub x: f64,
    pub y: f64,
    pub speed: f64,
    pub wobble: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Food {
    pub x: f64,
    pub y: f64,
    pub freshness: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FishColor {
    Gold,
    Coral,
    Mint,
    Pearl,
    Blue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Personality {
    Curious,
    Shy,
    Lazy,
    Playful,
}

impl Aquarium {
    pub fn seeded(seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut aquarium = Self {
            tick: 0,
            fish: Vec::new(),
            plants: Vec::new(),
            bubbles: Vec::new(),
            food: Vec::new(),
            event_log: Vec::new(),
            theme_index: 0,
            water_clarity: 92.0,
            next_id: 1,
        };

        for _ in 0..5 {
            aquarium.add_fish(&mut rng);
        }
        for _ in 0..8 {
            aquarium.add_plant(&mut rng);
        }
        aquarium.add_bubbles(&mut rng, 18);
        aquarium.log("The tidepool lights warm up.");
        aquarium
    }

    pub fn update(&mut self, rng: &mut StdRng) {
        self.tick += 1;
        self.update_fish(rng);
        self.update_food();
        self.update_bubbles(rng);
        self.update_plants();
        self.update_water();

        if self.tick.is_multiple_of(28) {
            let bubble_count = rng.random_range(2..5);
            self.add_bubbles(rng, bubble_count);
        }
        if self.tick.is_multiple_of(260) {
            self.log(random_ambient_message(rng));
        }
    }

    pub fn add_food(&mut self, rng: &mut StdRng) {
        let count = rng.random_range(3..7);
        for _ in 0..count {
            self.food.push(Food {
                x: rng.random_range(4.0..WORLD_WIDTH - 4.0),
                y: rng.random_range(1.0..5.0),
                freshness: 100.0,
            });
        }
        self.log("A soft sprinkle of food drifts down.");
    }

    pub fn add_plant(&mut self, rng: &mut StdRng) {
        self.plants.push(Plant {
            x: rng.random_range(3.0..WORLD_WIDTH - 3.0),
            height: rng.random_range(3..8),
            sway: rng.random_range(0.0..10.0),
            health: rng.random_range(78.0..100.0),
        });
        if self.plants.len() > 1 {
            self.log("A new strand of sea grass takes root.");
        }
    }

    pub fn add_fish(&mut self, rng: &mut StdRng) {
        let id = self.next_id;
        self.next_id += 1;
        self.fish.push(Fish {
            id,
            name: fish_name(id, rng),
            x: rng.random_range(8.0..WORLD_WIDTH - 8.0),
            y: rng.random_range(4.0..WORLD_HEIGHT - 6.0),
            vx: rng.random_range(-0.45..0.45),
            vy: rng.random_range(-0.18..0.18),
            hunger: rng.random_range(10.0..36.0),
            energy: rng.random_range(72.0..100.0),
            color: random_color(rng),
            personality: random_personality(rng),
        });
        if self.fish.len() > 1 {
            self.log("A tiny newcomer peeks through the reef.");
        }
    }

    pub fn add_bubbles(&mut self, rng: &mut StdRng, count: usize) {
        for _ in 0..count {
            self.bubbles.push(Bubble {
                x: rng.random_range(1.0..WORLD_WIDTH - 1.0),
                y: rng.random_range(WORLD_HEIGHT * 0.45..WORLD_HEIGHT),
                speed: rng.random_range(0.18..0.58),
                wobble: rng.random_range(0.0..12.0),
            });
        }
    }

    pub fn cycle_theme(&mut self) {
        self.theme_index = (self.theme_index + 1) % 3;
        self.log("The observatory lights shift color.");
    }

    pub fn care_score(&self) -> f64 {
        let plant_health = if self.plants.is_empty() {
            65.0
        } else {
            self.plants.iter().map(|plant| plant.health).sum::<f64>() / self.plants.len() as f64
        };
        let fish_comfort = if self.fish.is_empty() {
            50.0
        } else {
            self.fish
                .iter()
                .map(|fish| (100.0 - fish.hunger).max(0.0) * 0.55 + fish.energy * 0.45)
                .sum::<f64>()
                / self.fish.len() as f64
        };
        ((plant_health + fish_comfort + self.water_clarity) / 3.0).clamp(0.0, 100.0)
    }

    pub fn log(&mut self, message: impl Into<String>) {
        self.event_log.push(message.into());
        let extra = self.event_log.len().saturating_sub(7);
        if extra > 0 {
            self.event_log.drain(0..extra);
        }
    }

    fn update_fish(&mut self, rng: &mut StdRng) {
        let food_positions: Vec<(usize, f64, f64)> = self
            .food
            .iter()
            .enumerate()
            .map(|(index, food)| (index, food.x, food.y))
            .collect();
        let mut eaten = Vec::new();
        let mut log_messages = Vec::new();

        for fish in &mut self.fish {
            fish.hunger = (fish.hunger + 0.045).clamp(0.0, 100.0);
            fish.energy = (fish.energy + 0.018 - fish.hunger * 0.00035).clamp(35.0, 100.0);

            if let Some((food_index, food_x, food_y)) = nearest_food(fish, &food_positions) {
                let dx = food_x - fish.x;
                let dy = food_y - fish.y;
                let distance = (dx * dx + dy * dy).sqrt();
                if distance < 1.7 {
                    eaten.push(food_index);
                    fish.hunger = (fish.hunger - 34.0).max(0.0);
                    fish.energy = (fish.energy + 6.0).min(100.0);
                    log_messages.push(format!("{} snaps up a glowing flake.", fish.name));
                } else if fish.hunger > 24.0 {
                    fish.vx += dx.signum() * fish.personality.chase_force();
                    fish.vy += dy.signum() * fish.personality.chase_force() * 0.45;
                }
            }

            if rng.random_bool(fish.personality.wander_chance()) {
                fish.vx += rng.random_range(-0.18..0.18) * fish.personality.speed_factor();
                fish.vy += rng.random_range(-0.08..0.08) * fish.personality.speed_factor();
            }

            let max_vx = 0.72 * fish.personality.speed_factor();
            let max_vy = 0.28 * fish.personality.speed_factor();
            fish.vx = fish.vx.clamp(-max_vx, max_vx);
            fish.vy = fish.vy.clamp(-max_vy, max_vy);
            fish.x += fish.vx;
            fish.y += fish.vy;

            if fish.x <= 1.0 || fish.x >= WORLD_WIDTH - 2.0 {
                fish.vx *= -0.88;
                fish.x = fish.x.clamp(1.0, WORLD_WIDTH - 2.0);
            }
            if fish.y <= 2.0 || fish.y >= WORLD_HEIGHT - 4.0 {
                fish.vy *= -0.88;
                fish.y = fish.y.clamp(2.0, WORLD_HEIGHT - 4.0);
            }

            fish.vx *= 0.988;
            fish.vy *= 0.992;
        }

        eaten.sort_unstable();
        eaten.dedup();
        for index in eaten.into_iter().rev() {
            if index < self.food.len() {
                self.food.remove(index);
            }
        }
        for message in log_messages {
            self.log(message);
        }
    }

    fn update_food(&mut self) {
        for food in &mut self.food {
            food.y = (food.y + 0.13).min(WORLD_HEIGHT - 2.0);
            food.freshness -= 0.28;
        }
        self.food.retain(|food| food.freshness > 0.0);
    }

    fn update_bubbles(&mut self, rng: &mut StdRng) {
        for bubble in &mut self.bubbles {
            bubble.y -= bubble.speed;
            bubble.x += (self.tick as f64 * 0.08 + bubble.wobble).sin() * 0.07;
        }
        self.bubbles.retain(|bubble| bubble.y > 0.4);
        while self.bubbles.len() < 14 {
            self.add_bubbles(rng, 1);
        }
    }

    fn update_plants(&mut self) {
        for plant in &mut self.plants {
            plant.sway += 0.08;
            let clarity_bonus = if self.water_clarity > 72.0 {
                0.012
            } else {
                -0.018
            };
            plant.health = (plant.health + clarity_bonus).clamp(12.0, 100.0);
        }
    }

    fn update_water(&mut self) {
        let waste = self.food.len() as f64 * 0.02 + self.fish.len() as f64 * 0.002;
        let plant_filter = self.plants.len() as f64 * 0.012;
        self.water_clarity = (self.water_clarity - waste + plant_filter).clamp(35.0, 100.0);
    }
}

impl Personality {
    fn speed_factor(self) -> f64 {
        match self {
            Self::Curious => 1.05,
            Self::Shy => 0.92,
            Self::Lazy => 0.68,
            Self::Playful => 1.22,
        }
    }

    fn chase_force(self) -> f64 {
        match self {
            Self::Curious => 0.052,
            Self::Shy => 0.035,
            Self::Lazy => 0.027,
            Self::Playful => 0.061,
        }
    }

    fn wander_chance(self) -> f64 {
        match self {
            Self::Curious => 0.15,
            Self::Shy => 0.07,
            Self::Lazy => 0.04,
            Self::Playful => 0.2,
        }
    }
}

fn nearest_food(fish: &Fish, food: &[(usize, f64, f64)]) -> Option<(usize, f64, f64)> {
    food.iter().copied().min_by(|left, right| {
        let left_distance = distance_squared(fish.x, fish.y, left.1, left.2);
        let right_distance = distance_squared(fish.x, fish.y, right.1, right.2);
        left_distance.total_cmp(&right_distance)
    })
}

fn distance_squared(ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let dx = ax - bx;
    let dy = ay - by;
    dx * dx + dy * dy
}

fn fish_name(id: u64, rng: &mut StdRng) -> String {
    const NAMES: &[&str] = &[
        "Pip", "Miso", "Kelp", "Dot", "Nori", "Bram", "Luma", "Reef", "Tuck", "Silt",
    ];
    format!("{}-{id}", NAMES[rng.random_range(0..NAMES.len())])
}

fn random_color(rng: &mut StdRng) -> FishColor {
    match rng.random_range(0..5) {
        0 => FishColor::Gold,
        1 => FishColor::Coral,
        2 => FishColor::Mint,
        3 => FishColor::Pearl,
        _ => FishColor::Blue,
    }
}

fn random_personality(rng: &mut StdRng) -> Personality {
    match rng.random_range(0..4) {
        0 => Personality::Curious,
        1 => Personality::Shy,
        2 => Personality::Lazy,
        _ => Personality::Playful,
    }
}

fn random_ambient_message(rng: &mut StdRng) -> &'static str {
    const MESSAGES: &[&str] = &[
        "A moonbeam ripples across the glass.",
        "The pump hums like distant rain.",
        "A shy fish inspects its reflection.",
        "Sea grass draws slow cursive in the current.",
        "The reef settles into a quiet rhythm.",
    ];
    MESSAGES[rng.random_range(0..MESSAGES.len())]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_simulation_is_deterministic() {
        let mut left = Aquarium::seeded(7);
        let mut right = Aquarium::seeded(7);
        let mut left_rng = StdRng::seed_from_u64(99);
        let mut right_rng = StdRng::seed_from_u64(99);

        for _ in 0..80 {
            left.update(&mut left_rng);
            right.update(&mut right_rng);
        }

        assert_eq!(left, right);
    }

    #[test]
    fn fish_stay_inside_world_bounds() {
        let mut aquarium = Aquarium::seeded(13);
        let mut rng = StdRng::seed_from_u64(31);

        for _ in 0..500 {
            aquarium.update(&mut rng);
        }

        for fish in aquarium.fish {
            assert!((1.0..=WORLD_WIDTH - 2.0).contains(&fish.x));
            assert!((2.0..=WORLD_HEIGHT - 4.0).contains(&fish.y));
        }
    }

    #[test]
    fn save_state_round_trips_through_json() {
        let aquarium = Aquarium::seeded(123);
        let json = serde_json::to_string(&aquarium).unwrap();
        let restored: Aquarium = serde_json::from_str(&json).unwrap();

        assert_eq!(aquarium.tick, restored.tick);
        assert_eq!(aquarium.fish.len(), restored.fish.len());
        assert_eq!(aquarium.plants.len(), restored.plants.len());
        assert_eq!(aquarium.bubbles.len(), restored.bubbles.len());
        assert_close(aquarium.care_score(), restored.care_score());
        for (left, right) in aquarium.fish.iter().zip(restored.fish.iter()) {
            assert_eq!(left.name, right.name);
            assert_close(left.x, right.x);
            assert_close(left.y, right.y);
            assert_eq!(left.personality, right.personality);
        }
    }

    fn assert_close(left: f64, right: f64) {
        assert!(
            (left - right).abs() < 0.000_000_001,
            "{left} was not close to {right}"
        );
    }
}
