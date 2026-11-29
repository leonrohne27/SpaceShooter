use crate::AppState;
use bevy::prelude::*;

// in seconds
const TIME_TO_MAX_DIFFICULTY: f32 = 120.0;

// seconds between enemy spawns
const SPAWN_INTERVAL_START: (f32, f32) = (2.0, 3.0);
const SPAWN_INTERVAL_MAX: (f32, f32) = (0.5, 0.9);

// seconds between enemies shoot
const SHOOT_INTERVAL_START: f32 = 1.5;
const SHOOT_INTERVAL_MAX: f32 = 0.6;

pub struct DifficultyPlugin;

// increases difficulty over time
#[derive(Resource, Default)]
pub struct Difficulty {
    elapsed: f32,
}

impl Plugin for DifficultyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Difficulty>();
        app.add_systems(OnEnter(AppState::InGame), reset_difficulty);
        app.add_systems(Update, tick_difficulty.run_if(in_state(AppState::InGame)));
    }
}

impl Difficulty {
    // from 0.0 to 1.0. Adjusting spawn and shoot interval based on current difficulty
    pub fn level(&self) -> f32 {
        (self.elapsed / TIME_TO_MAX_DIFFICULTY).clamp(0.0, 1.0)
    }
    
    
    pub fn spawn_interval(&self) -> (f32, f32) {
        let t = self.level();
        (
            lerp(SPAWN_INTERVAL_START.0, SPAWN_INTERVAL_MAX.0, t),
            lerp(SPAWN_INTERVAL_START.1, SPAWN_INTERVAL_MAX.1, t),
        )
    }
    
    pub fn shoot_interval(&self) -> f32 {
        lerp(SHOOT_INTERVAL_START, SHOOT_INTERVAL_MAX, self.level())
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn reset_difficulty(mut difficulty: ResMut<Difficulty>) {
    difficulty.elapsed = 0.0;
}

fn tick_difficulty(time: Res<Time>, mut difficulty: ResMut<Difficulty>) {
    difficulty.elapsed += time.delta_secs();
}
