use crate::{AppState, PauseState};
use crate::boss::BossBullet;
use crate::enemy::{Enemy, EnemyShootTimer};
use crate::player::Player;
use crate::powerup::ActivePowerUps;
use bevy::prelude::*;

// seconds between two player shots
const SHOOT_COOLDOWN: f32 = 0.3;

pub struct BulletPlugin;

#[derive(Resource)]
struct ShootCooldown(Timer);

#[derive(Component)]
pub struct PlayerBullet;

#[derive(Component)]
pub struct EnemyBullet;

impl Plugin for BulletPlugin {
    fn build(&self, app: &mut App) {
        let mut cooldown = Timer::from_seconds(SHOOT_COOLDOWN, TimerMode::Once);
        // start finished, so the first shot works right away
        cooldown.finish();
        app.insert_resource(ShootCooldown(cooldown));

        app.add_systems(
            Update,
            (
                player_bullet_shot,
                enemy_bullet_shot,
                player_bullet_movement,
                enemy_bullet_movement,
            )
                .run_if(in_state(AppState::InGame))
                .run_if(in_state(PauseState::Running)),
        );
    }
}

fn player_bullet_shot(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut cooldown: ResMut<ShootCooldown>,
    power_ups: Res<ActivePowerUps>,
    player_query: Query<&mut Transform, With<Player>>,
) {
    cooldown.0.tick(time.delta());

    if !keys.just_pressed(KeyCode::Space) || !cooldown.0.is_finished() {
        return;
    }
    cooldown.0.reset();

    let player_transform = player_query.single().unwrap();

    // triple shot power-up: 3 bullets next to each other
    let offsets: &[f32] = if power_ups.triple_shot() { &[-20.0, 0.0, 20.0] } else { &[0.0] };

    for offset in offsets {
        commands.spawn((
            PlayerBullet,
            DespawnOnExit(AppState::InGame),
            Sprite::from_image(asset_server.load("PNG/Lasers/laserBlue05.png")),
            Transform::from_xyz(
                player_transform.translation.x + offset,
                player_transform.translation.y + 40.0,
                1.0,
            ),
        ));
    }
    commands.spawn((
        AudioPlayer::new(asset_server.load("Bonus/sfx_laser1.ogg")),
        PlaybackSettings::DESPAWN,
        DespawnOnExit(AppState::InGame),
    ));
}

pub fn enemy_bullet_shot(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    enemy_query: Query<(&Transform, &EnemyShootTimer), With<Enemy>>,
) {
    for (transform, shoot_timer) in enemy_query.iter() {
        if shoot_timer.0.just_finished() {
            commands.spawn((
                EnemyBullet,
                DespawnOnExit(AppState::InGame),
                Sprite::from_image(asset_server.load("PNG/Lasers/laserRed05.png")),
                Transform::from_xyz(transform.translation.x, transform.translation.y - 40.0, 1.0),
            ));
            commands.spawn((
                AudioPlayer::new(asset_server.load("Bonus/sfx_laser2.ogg")),
                PlaybackSettings::DESPAWN,
                DespawnOnExit(AppState::InGame),
            ));
        }
    }
}

fn player_bullet_movement(
    mut bullet_query: Query<&mut Transform, With<PlayerBullet>>,
    time: Res<Time>,
) {
    for mut bullet in bullet_query.iter_mut() {
        bullet.translation.y += 1000.0 * time.delta_secs();
    }
}

fn enemy_bullet_movement(
    mut bullet_query: Query<&mut Transform, (With<EnemyBullet>, Without<BossBullet>)>,
    time: Res<Time>,
) {
    for mut bullet in bullet_query.iter_mut() {
        bullet.translation.y -= 600.0 * time.delta_secs();
    }
}
