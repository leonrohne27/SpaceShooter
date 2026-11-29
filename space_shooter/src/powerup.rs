use crate::health::Health;
use crate::player::Player;
use crate::{AppState, GAME_HEIGHT, GAME_WIDTH, PauseState};
use bevy::prelude::*;
use rand::prelude::*;

// random time between two power-ups (min, max)
const SPAWN_INTERVAL: (f32, f32) = (8.0, 14.0);
const FALL_SPEED: f32 = 350.0;
const SHIELD_DURATION: f32 = 5.0;
const TRIPLE_SHOT_DURATION: f32 = 8.0;

pub struct PowerUpPlugin;

#[derive(Component, Clone, Copy)]
enum PowerUp {
    // +1 HP
    Heal,
    // no damage for a few seconds
    Shield,
    // shoot 3 bullets for a few seconds
    TripleShot,
}

// shield sprite around the player
#[derive(Component)]
struct ShieldVisual;

#[derive(Resource)]
struct PowerUpSpawnTimer(Timer);

// how long the active power-ups are still running
#[derive(Resource)]
pub struct ActivePowerUps {
    shield: Timer,
    triple_shot: Timer,
}

impl ActivePowerUps {
    pub fn shield(&self) -> bool {
        !self.shield.is_finished()
    }

    pub fn triple_shot(&self) -> bool {
        !self.triple_shot.is_finished()
    }
}

impl Default for ActivePowerUps {
    // both start finished = inactive
    fn default() -> Self {
        let mut shield = Timer::from_seconds(SHIELD_DURATION, TimerMode::Once);
        let mut triple_shot = Timer::from_seconds(TRIPLE_SHOT_DURATION, TimerMode::Once);
        shield.finish();
        triple_shot.finish();
        Self { shield, triple_shot }
    }
}

impl Plugin for PowerUpPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ActivePowerUps>();
        app.insert_resource(PowerUpSpawnTimer(random_spawn_timer()));
        app.add_systems(OnEnter(AppState::InGame), reset_power_ups);
        app.add_systems(
            Update,
            (spawn_power_up, move_power_ups, collect_power_ups, tick_power_ups)
                .run_if(in_state(AppState::InGame))
                .run_if(in_state(PauseState::Running)),
        );
    }
}

fn random_spawn_timer() -> Timer {
    let (min, max) = SPAWN_INTERVAL;
    Timer::from_seconds(rand::rng().random_range(min..max), TimerMode::Once)
}

fn reset_power_ups(mut commands: Commands) {
    commands.insert_resource(ActivePowerUps::default());
    commands.insert_resource(PowerUpSpawnTimer(random_spawn_timer()));
}

fn spawn_power_up(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    time: Res<Time>,
    mut timer: ResMut<PowerUpSpawnTimer>,
) {
    timer.0.tick(time.delta());
    if !timer.0.just_finished() {
        return;
    }
    timer.0 = random_spawn_timer();

    let mut rng = rand::rng();
    let (power_up, image) = match rng.random_range(0..3) {
        0 => (PowerUp::Heal, "PNG/Power-ups/pill_red.png"),
        1 => (PowerUp::Shield, "PNG/Power-ups/powerupBlue_shield.png"),
        _ => (PowerUp::TripleShot, "PNG/Power-ups/powerupYellow_bolt.png"),
    };
    let x = rng.random_range(-GAME_WIDTH / 2.0 + 30.0..GAME_WIDTH / 2.0 - 30.0);

    commands.spawn((
        power_up,
        DespawnOnExit(AppState::InGame),
        Sprite::from_image(asset_server.load(image)),
        Transform::from_xyz(x, GAME_HEIGHT / 2.0 + 30.0, 1.0),
    ));
}

// fall down, remove when below the screen
fn move_power_ups(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Transform), With<PowerUp>>,
) {
    for (entity, mut transform) in query.iter_mut() {
        transform.translation.y -= FALL_SPEED * time.delta_secs();

        if transform.translation.y < -GAME_HEIGHT / 2.0 - 30.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn collect_power_ups(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut active: ResMut<ActivePowerUps>,
    mut player_query: Query<(Entity, &Transform, &mut Health), With<Player>>,
    power_up_query: Query<(Entity, &Transform, &PowerUp)>,
    shield_query: Query<(), With<ShieldVisual>>,
) {
    let Ok((player, player_transform, mut health)) = player_query.single_mut() else {
        return;
    };

    for (entity, transform, power_up) in power_up_query.iter() {
        let distance = player_transform
            .translation
            .truncate()
            .distance(transform.translation.truncate());

        if distance > 40.0 {
            continue;
        }
        commands.entity(entity).despawn();

        let sound = match power_up {
        PowerUp::Heal => {
            health.current = (health.current + 1).min(health.max);
            "Bonus/sfx_pickup_health.ogg"
        }
        PowerUp::Shield => {
            active.shield.reset();

            if shield_query.is_empty() {
                commands.entity(player).with_child((
                    ShieldVisual,
                    Sprite::from_image(
                        asset_server.load("PNG/Effects/shield1.png"),
                    ),
                ));
            }

            "Bonus/sfx_ShieldUp.ogg"
        }
        PowerUp::TripleShot => {
            active.triple_shot.reset();
            "Bonus/sfx_pickup_tripleshot.ogg"
        }};

        commands.spawn((
            AudioPlayer::new(asset_server.load(sound)),
            PlaybackSettings::DESPAWN,
            DespawnOnExit(AppState::InGame),
        ));
    }
}

// count down active power-ups, remove the shield sprite when it runs out
fn tick_power_ups(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    time: Res<Time>,
    mut active: ResMut<ActivePowerUps>,
    shield_query: Query<Entity, With<ShieldVisual>>,
) {
    active.shield.tick(time.delta());
    active.triple_shot.tick(time.delta());

    if active.shield.just_finished() {
        commands.spawn((
            AudioPlayer::new(asset_server.load("Bonus/sfx_shieldDown.ogg")),
            PlaybackSettings::DESPAWN,
            DespawnOnExit(AppState::InGame),
        ));
    }

    if !active.shield() {
        for entity in shield_query.iter() {
            commands.entity(entity).despawn();
        }
    }
}