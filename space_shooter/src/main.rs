mod asteroid;
mod boss;
mod bullet;
mod button;
mod collision;
mod damage_effect;
mod difficulty;
mod enemy;
mod game;
mod game_over;
mod health;
mod menu;
mod player;
mod powerup;
mod settings;
mod score;
mod escmenu;

use asteroid::AsteroidPlugin;
use boss::BossPlugin;
use bevy::camera::{ScalingMode, Viewport, visibility::RenderLayers};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bullet::BulletPlugin;
use collision::CollisionPlugin;
use damage_effect::DamageEffectPlugin;
use difficulty::DifficultyPlugin;
use enemy::EnemyPlugin;
use game::GamePlugin;
use game_over::GameOverPlugin;
use health::HealthPlugin;
use menu::MenuPlugin;
use player::PlayerPlugin;
use powerup::PowerUpPlugin;
use settings::SettingsPlugin;
use score::ScorePlugin;
use escmenu::EscMenuPlugin;

#[derive(States, Debug, Clone, Copy, Default, Eq, PartialEq, Hash)]
enum AppState {
    #[default]
    Menu,
    Settings,
    InGame,
    GameOver,
}

#[derive(States, Debug, Clone, Copy, Default, Eq, PartialEq, Hash)]
enum PauseState {
    #[default]
    Running,
    Paused,
    
}

// only exists while InGame, starts as Normal
#[derive(SubStates, Debug, Clone, Copy, Default, Eq, PartialEq, Hash)]
#[source(AppState = AppState::InGame)]
enum GameState {
    #[default]
    Normal,
    BossFight,
}



/// Size of the playfield in world units. It stays the same in every window mode;
/// a bigger window only scales it up, the rest of the screen stays black.
pub const GAME_WIDTH: f32 = 600.0;
pub const GAME_HEIGHT: f32 = 600.0;

/// The camera that renders the game and the UI.
#[derive(Component)]
struct GameCamera;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::BLACK))
        .add_systems(Startup, setup)
        .add_systems(Update, fit_game_to_window)
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "SpaceShooter".into(),
                resolution: (600, 600).into(),
                position: WindowPosition::Centered(MonitorSelection::Primary),
                ..default()
            }),
            ..default()
        }))
        .init_state::<AppState>()
        .init_state::<PauseState>()
        .add_sub_state::<GameState>()
        .add_plugins(MenuPlugin)
        .add_plugins(SettingsPlugin)
        .add_plugins(GamePlugin)
        .add_plugins(EscMenuPlugin)
        .add_plugins(PlayerPlugin)
        .add_plugins(BulletPlugin)
        .add_plugins(AsteroidPlugin)
        .add_plugins(HealthPlugin)
        .add_plugins(EnemyPlugin)
        .add_plugins(BossPlugin)
        .add_plugins(PowerUpPlugin)
        .add_plugins(CollisionPlugin)
        .add_plugins(ScorePlugin)
        .add_plugins(DamageEffectPlugin)
        .add_plugins(DifficultyPlugin)
        .add_plugins(GameOverPlugin)
        .run();
}

fn setup(mut commands: Commands) {
    // Renders nothing and only clears the whole window black (the bars left and right).
    commands.spawn((
        Camera2d,
        Camera {
            order: -1,
            ..default()
        },
        RenderLayers::layer(1),
    ));

    commands.spawn((
        GameCamera,
        Camera2d,
        IsDefaultUiCamera,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed {
                width: GAME_WIDTH,
                height: GAME_HEIGHT,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

/// Keeps the game in a centered square in the window, no matter how big the window is
/// (e.g. in fullscreen), and scales the UI along with it.
fn fit_game_to_window(
    window: Query<&Window, With<PrimaryWindow>>,
    mut camera: Query<&mut Camera, With<GameCamera>>,
    mut ui_scale: ResMut<UiScale>,
) {
    let (Ok(window), Ok(mut camera)) = (window.single(), camera.single_mut()) else {
        return;
    };

    let window_size = window.physical_size();
    let side = window_size.x.min(window_size.y).max(1);
    let viewport = Viewport {
        physical_position: (window_size - UVec2::splat(side)) / 2,
        physical_size: UVec2::splat(side),
        ..default()
    };

    let unchanged = camera.viewport.as_ref().is_some_and(|current| {
        current.physical_position == viewport.physical_position
            && current.physical_size == viewport.physical_size
    });
    if unchanged {
        return;
    }
    camera.viewport = Some(viewport);

    // UI sizes are in logical pixels, so scale them to the same factor as the game.
    let scale = side as f32 / window.scale_factor() / GAME_WIDTH;
    if ui_scale.0 != scale {
        ui_scale.0 = scale;
    }
}
