use crate::{AppState, GAME_WIDTH, PauseState};
use crate::health::Health;
use bevy::prelude::*;

pub struct PlayerPlugin;

#[derive(Component)]
pub struct Player;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), load_player);
        app.add_systems(Update, player_movement.run_if(in_state(AppState::InGame)).run_if(in_state(PauseState::Running)));
    }
}

fn load_player(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        Player,
        DespawnOnExit(AppState::InGame),
        Health::new(5),
        Sprite::from_image(asset_server.load("PNG/playerShip1_blue.png")),
        // 99 px sprite -> ~70 px, matches the 35 px hit radius
        Transform::from_xyz(0.0, -200.0, 1.0).with_scale(Vec3::splat(0.7)),
    ));
}

fn player_movement(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<&mut Transform, With<Player>>,
) {
    let right = GAME_WIDTH / 2.0 - 50.0;
    let left = -right;
    for mut transform in &mut query {
        if keys.pressed(KeyCode::ArrowRight) {
            transform.translation.x += 600. * time.delta_secs();
        }
        if keys.pressed(KeyCode::ArrowLeft) {
            transform.translation.x -= 600. * time.delta_secs();
        }

        if transform.translation.x > right {
            transform.translation.x = right;
        }

        if transform.translation.x < left {
            transform.translation.x = left;
        }
    }
}
