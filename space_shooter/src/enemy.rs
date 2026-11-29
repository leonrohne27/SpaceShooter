use crate::AppState;
use crate::GAME_HEIGHT;
use crate::GameState;
use crate::PauseState;
use crate::difficulty::Difficulty;
use bevy::prelude::*;
use rand::prelude::*;

pub struct EnemyPlugin;

#[derive(Component)]
pub struct Enemy;

#[derive(Resource)]
pub struct EnemySpawnTimer(Timer);

#[derive(Component)]
pub struct EnemyShootTimer(pub Timer);

#[derive(Component)]
pub struct EnemySlot(pub Vec2);

// Marks an enemy that is still flying in from above the screen
#[derive(Component)]
pub struct EnemyEntering;

// Marks an enemy that flies out of the screen because the boss comes
#[derive(Component)]
pub struct EnemyLeaving;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        let mut rng = rand::rng();

        app.insert_resource(EnemySpawnTimer(Timer::from_seconds(
            rng.random_range(2.0..3.0),
            TimerMode::Once,
        )));
        app.add_systems(OnEnter(GameState::BossFight), enemies_leave);
        app.add_systems(
            Update,
            (
                spawn_enemy.run_if(in_state(GameState::Normal)),
                enemy_fly_in,
                enemy_fly_out,
                enemy_shoot_timer,
            )
                .run_if(in_state(AppState::InGame))
                .run_if(in_state(PauseState::Running)),
        );
    }
}

// enemy slots
const X_POSITIONS: [f32; 5] = [-250.0, -125.0, 0.0, 125.0, 250.0];

// Distance of the enemies from top edge of the window
const ENEMY_ROW_Y: f32 = 150.0;

const SPAWN_OFFSET_ABOVE_SCREEN: f32 = 60.0;
const FLY_IN_SPEED: f32 = 6.0;
const FLY_OUT_SPEED: f32 = 300.0;

fn spawn_enemy(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    time: Res<Time>,
    mut timer: ResMut<EnemySpawnTimer>,
    difficulty: Res<Difficulty>,
    enemy_query: Query<&EnemySlot, With<Enemy>>,
) {
    timer.0.tick(time.delta());

    if !timer.0.just_finished() {
        return;
    }

    // accelerating timer
    let mut rng = rand::rng();
    let (min_interval, max_interval) = difficulty.spawn_interval();
    timer.0 = Timer::from_seconds(
        rng.random_range(min_interval..max_interval),
        TimerMode::Once,
    );

    // Check against the target slots, so enemies still flying in count as occupying theirs
    let free_positions: Vec<Vec2> = X_POSITIONS
        .iter()
        .map(|&x| Vec2::new(x, ENEMY_ROW_Y))
        .filter(|pos| !enemy_query.iter().any(|slot| pos.distance(slot.0) < 100.0))
        .collect();

    if free_positions.is_empty() {
        return;
    }

    let spawn_pos = free_positions[rng.random_range(0..free_positions.len())];

    let start_y = GAME_HEIGHT / 2.0 + SPAWN_OFFSET_ABOVE_SCREEN;

    commands.spawn((
        Enemy,
        EnemySlot(spawn_pos),
        EnemyEntering,
        EnemyShootTimer(Timer::from_seconds(
            difficulty.shoot_interval(),
            TimerMode::Repeating,
        )),
        DespawnOnExit(AppState::InGame),
        Sprite::from_image(asset_server.load("PNG/Enemies/enemyRed1.png")),
        // 93 px sprite -> ~70 px, matches the 35 px hit radius
        Transform::from_xyz(spawn_pos.x, start_y, 1.0).with_scale(Vec3::splat(0.75)),
    ));
}

// moving enemy to their slot with smooth animation
fn enemy_fly_in(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &EnemySlot, &mut Transform), With<EnemyEntering>>,
) {
    let t = 1.0 - (-FLY_IN_SPEED * time.delta_secs()).exp();

    for (entity, slot, mut transform) in query.iter_mut() {
        let target_y = slot.0.y;
        transform.translation.y += (target_y - transform.translation.y) * t;

        if (transform.translation.y - target_y).abs() < 1.0 {
            transform.translation.y = target_y;
            commands.entity(entity).remove::<EnemyEntering>();
        }
    }
}

fn enemies_leave(mut commands: Commands, query: Query<Entity, With<Enemy>>) {
    for entity in query.iter() {
        commands
            .entity(entity)
            .remove::<EnemyEntering>()
            .insert(EnemyLeaving);
    }
}

fn enemy_fly_out(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Transform), With<EnemyLeaving>>,
) {
    for (entity, mut transform) in query.iter_mut() {
        transform.translation.y += FLY_OUT_SPEED * time.delta_secs();

        if transform.translation.y > GAME_HEIGHT / 2.0 + SPAWN_OFFSET_ABOVE_SCREEN {
            commands.entity(entity).despawn();
        }
    }
}

// leaving enemies stop shooting
fn enemy_shoot_timer(
    time: Res<Time>,
    mut query: Query<&mut EnemyShootTimer, (With<Enemy>, Without<EnemyLeaving>)>,
) {
    for mut timer in query.iter_mut() {
        timer.0.tick(time.delta());
    }
}
