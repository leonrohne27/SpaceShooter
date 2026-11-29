use crate::bullet::EnemyBullet;
use crate::health::Health;
use crate::player::Player;
use crate::score::Score;
use crate::{AppState, GAME_HEIGHT, GAME_WIDTH, GameState, PauseState};
use bevy::prelude::*;
use rand::prelude::*;

// seconds of normal play until the boss appears
const BOSS_INTERVAL: f32 = 30.0;

const BOSS_HP: u8 = 60;
const BOSS_SCALE: f32 = 1.6;
const BOSS_Y: f32 = 170.0;
const BOSS_ENTER_SPEED: f32 = 100.0;
const BOSS_POINTS: u32 = 10000;

// seconds until the boss switches to the next movement pattern
const PATTERN_DURATION: f32 = 6.0;

// random time between two shots (min, max)
const BOSS_SHOOT_INTERVAL: (f32, f32) = (0.6, 2.0);
const BOSS_BULLET_SPEED: f32 = 400.0;
// sideways speed of the slanted bullets
const BOSS_BULLET_SLANT: f32 = 70.0;

pub struct BossPlugin;

#[derive(Resource)]
struct BossTimer(Timer);

#[derive(Clone, Copy)]
enum BossPattern {
    // move left and right
    Sweep,
    // follow the player
    Chase,
    // fly in a figure eight
    Wave,
}

impl BossPattern {
    fn next(self) -> Self {
        match self {
            BossPattern::Sweep => BossPattern::Chase,
            BossPattern::Chase => BossPattern::Wave,
            BossPattern::Wave => BossPattern::Sweep,
        }
    }
}

#[derive(Component)]
pub struct Boss {
    pattern: BossPattern,
    pattern_timer: Timer,
    shoot_timer: Timer,
    direction: f32,
    // running time, used for the figure eight
    t: f32,
}

// Marks the boss while it flies in, it can't be hit then
#[derive(Component)]
pub struct BossEntering;

// boss bullets can fly in any direction, so they move on their own
#[derive(Component)]
pub struct BossBullet {
    velocity: Vec2,
}

impl Plugin for BossPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(BossTimer(Timer::from_seconds(BOSS_INTERVAL, TimerMode::Once)));
        app.add_systems(OnEnter(GameState::Normal), reset_boss_timer);
        app.add_systems(OnEnter(GameState::BossFight), spawn_boss);
        app.add_systems(
            Update,
            (
                tick_boss_timer.run_if(in_state(GameState::Normal)),
                (switch_pattern, boss_fly_in, boss_movement, boss_shoot, boss_defeated)
                    .run_if(in_state(GameState::BossFight)),
                boss_bullet_movement,
            )
                .run_if(in_state(AppState::InGame))
                .run_if(in_state(PauseState::Running)),
        );
    }
}

fn reset_boss_timer(mut timer: ResMut<BossTimer>) {
    timer.0.reset();
}

// Normal -> BossFight after BOSS_INTERVAL
fn tick_boss_timer(
    time: Res<Time>,
    mut timer: ResMut<BossTimer>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    timer.0.tick(time.delta());

    if timer.0.just_finished() {
        next_state.set(GameState::BossFight);
    }
}

fn spawn_boss(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        Boss {
            pattern: BossPattern::Sweep,
            pattern_timer: Timer::from_seconds(PATTERN_DURATION, TimerMode::Repeating),
            shoot_timer: random_shoot_timer(),
            direction: 1.0,
            t: 0.0,
        },
        BossEntering,
        Health::new(BOSS_HP),
        DespawnOnExit(AppState::InGame),
        Sprite::from_image(asset_server.load("PNG/Enemies/enemyBlack2.png")),
        Transform::from_xyz(0.0, GAME_HEIGHT / 2.0 + 80.0, 1.0).with_scale(Vec3::splat(BOSS_SCALE)),
    ));
    commands.spawn((
        AudioPlayer::new(asset_server.load("Bonus/sfx_boss_spawn.ogg")),
        PlaybackSettings::DESPAWN,
        DespawnOnExit(AppState::InGame),
    ));
}

fn random_shoot_timer() -> Timer {
    let (min, max) = BOSS_SHOOT_INTERVAL;
    Timer::from_seconds(rand::rng().random_range(min..max), TimerMode::Once)
}

fn switch_pattern(time: Res<Time>, mut query: Query<&mut Boss, Without<BossEntering>>) {
    for mut boss in query.iter_mut() {
        boss.pattern_timer.tick(time.delta());

        if boss.pattern_timer.just_finished() {
            boss.pattern = boss.pattern.next();
        }
    }
}

// fly down into position, then it can fight
fn boss_fly_in(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Transform), With<BossEntering>>,
) {
    for (entity, mut transform) in query.iter_mut() {
        transform.translation.y -= BOSS_ENTER_SPEED * time.delta_secs();

        if transform.translation.y <= BOSS_Y {
            transform.translation.y = BOSS_Y;
            commands.entity(entity).remove::<BossEntering>();
        }
    }
}

fn boss_movement(
    time: Res<Time>,
    mut query: Query<(&mut Boss, &mut Transform), (Without<Player>, Without<BossEntering>)>,
    player_query: Query<&Transform, With<Player>>,
) {
    let limit = GAME_WIDTH / 2.0 - 80.0;
    let dt = time.delta_secs();

    for (mut boss, mut transform) in query.iter_mut() {
        boss.t += dt;

        let pos = transform.translation;
        let target = match boss.pattern {
            // turn around shortly before reaching the edge
            BossPattern::Sweep => {
                if pos.x * boss.direction > limit - 20.0 {
                    boss.direction *= -1.0;
                }
                Vec2::new(boss.direction * limit, BOSS_Y)
            }
            BossPattern::Chase => {
                let player_x = player_query.single().map_or(0.0, |p| p.translation.x);
                Vec2::new(player_x, BOSS_Y)
            }
            BossPattern::Wave => Vec2::new(
                (boss.t * 0.8).sin() * limit,
                BOSS_Y + (boss.t * 1.6).sin() * 50.0,
            ),
        };

        // move smoothly towards the target, so pattern switches don't jump
        let t = 1.0 - (-2.0 * dt).exp();
        let new_pos = pos.truncate().lerp(target, t);
        transform.translation.x = new_pos.x.clamp(-limit, limit);
        transform.translation.y = new_pos.y;
    }
}

// 1-4 bullets, straight down and slightly slanted
fn boss_shoot(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    time: Res<Time>,
    mut query: Query<(&mut Boss, &Transform), Without<BossEntering>>,
) {
    for (mut boss, transform) in query.iter_mut() {
        boss.shoot_timer.tick(time.delta());
        if !boss.shoot_timer.just_finished() {
            continue;
        }
        boss.shoot_timer = random_shoot_timer();

        commands.spawn((
            AudioPlayer::new(asset_server.load("Bonus/sfx_boss_shot.ogg")),
            PlaybackSettings::DESPAWN,
            DespawnOnExit(AppState::InGame),
        ));

        let count = rand::rng().random_range(1..=4);

        for i in 0..count {
            // e.g. 3 bullets -> -1, 0, 1 (left, straight, right)
            let side = i as f32 - (count - 1) as f32 / 2.0;

            commands.spawn((
                EnemyBullet,
                BossBullet {
                    velocity: Vec2::new(side * BOSS_BULLET_SLANT, -BOSS_BULLET_SPEED),
                },
                DespawnOnExit(AppState::InGame),
                Sprite::from_image(asset_server.load("PNG/Lasers/laserRed01.png")),
                Transform::from_xyz(
                    transform.translation.x + side * 30.0,
                    transform.translation.y - 60.0,
                    1.0,
                ),
            ));
        }
    }
}

// boss bullets also get removed outside of the screen
fn boss_bullet_movement(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &BossBullet, &mut Transform)>,
) {
    for (entity, bullet, mut transform) in query.iter_mut() {
        transform.translation += (bullet.velocity * time.delta_secs()).extend(0.0);

        let pos = transform.translation;
        if pos.x.abs() > GAME_WIDTH / 2.0 + 50.0 || pos.y.abs() > GAME_HEIGHT / 2.0 + 50.0 {
            commands.entity(entity).despawn();
        }
    }
}

// turns redder with less HP, back to Normal when destroyed
fn boss_defeated(
    mut commands: Commands,
    mut query: Query<(Entity, &Health, &mut Sprite), With<Boss>>,
    mut score: ResMut<Score>,
    mut next_state: ResMut<NextState<GameState>>,
    asset_server: Res<AssetServer>,
) {
    for (entity, health, mut sprite) in query.iter_mut() {
        let hp = health.current as f32 / health.max as f32;
        sprite.color = Color::srgb(1.0, hp, hp);

        if health.current == 0 {
            commands.spawn((
                AudioPlayer::new(asset_server.load("Bonus/sfx_boss_defeated.ogg")),
                PlaybackSettings::DESPAWN,
                DespawnOnExit(AppState::InGame),
            ));
            commands.entity(entity).despawn();
            score.points += BOSS_POINTS;
            next_state.set(GameState::Normal);
        }
    }
}
