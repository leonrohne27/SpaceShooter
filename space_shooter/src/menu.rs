use crate::AppState;
use crate::button::*;
use bevy::{
    prelude::*,
    ui_widgets::{Activate, observe},
    app::AppExit,
};

#[derive(Component)]
struct MenuUI;

#[derive(Component)]
struct PlayButton;
#[derive(Component)]
struct SettingsButton;
#[derive(Component)]
struct QuitButton;
pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Menu), spawn_menu);
        app.add_systems(OnExit(AppState::Menu), despawn_menu);
        app.add_systems(Update, button_on_hover.run_if(in_state(AppState::Menu)));
    }
}

fn spawn_menu(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        MenuUI,
        ImageNode::new(asset_server.load("Backgrounds/darkPurple.png")),
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            position_type: PositionType::Absolute,
            ..default()
        },
        ZIndex(-1),
    ));

    commands
        .spawn((
            MenuUI,
            Node {
                width: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                justify_content: JustifyContent::Center,
                top: Val::Px(20.0),
                ..default()
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("Space Shooter"),
                TextFont {
                    font: asset_server.load("Bonus/kenvector_future_thin.ttf").into(),
                    font_size: FontSize::Px(50.0),
                    ..default()
                },
            ));
        });

    commands
        .spawn((
            MenuUI,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(10.0),
                ..default()
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                button(&asset_server, "Play"),
                PlayButton,
                observe(play_clicked),
            ));
            parent.spawn((
                button(&asset_server, "Settings"),
                SettingsButton,
                observe(settings_clicked),
            ));
            parent.spawn((
                button(&asset_server, "Quit Game"),
                QuitButton,
                observe(quit_clicked),
            ));
        });
}

fn despawn_menu(mut commands: Commands, query: Query<Entity, With<MenuUI>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

fn play_clicked(_activate: On<Activate>, mut next_state: ResMut<NextState<AppState>>) {
    next_state.set(AppState::InGame);
}

fn settings_clicked(_activate: On<Activate>, mut next_state: ResMut<NextState<AppState>>) {
    next_state.set(AppState::Settings);
}

fn quit_clicked(_activate: On<Activate>, mut exit:MessageWriter<AppExit>) {
    exit.write(AppExit::Success);
}
