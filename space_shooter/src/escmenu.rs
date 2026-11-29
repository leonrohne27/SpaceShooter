use crate::{button::button, AppState, PauseState};
use bevy::{
    app::AppExit,
    prelude::*,
    ui_widgets::{observe, Activate},
};

pub struct EscMenuPlugin;

#[derive(Component)]
struct EscMenuUI;


impl Plugin for EscMenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            toggle_escmenu.run_if(in_state(AppState::InGame)),
        )
        .add_systems(OnEnter(PauseState::Paused), spawn_escmenu)
        .add_systems(OnExit(PauseState::Paused), despawn_escmenu);
    }
}

fn toggle_escmenu(
    keys: Res<ButtonInput<KeyCode>>,
    pause: Res<State<PauseState>>,
    mut next_pause: ResMut<NextState<PauseState>>
) {
    if !keys.just_pressed(KeyCode::Escape) {
        return;
    }

    if *pause.get() == PauseState::Running {
        next_pause.set(PauseState::Paused);
    } else {
        next_pause.set(PauseState::Running);
    }
}

fn spawn_escmenu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut time: ResMut<Time<Virtual>>
) {
    time.pause();

    commands
        .spawn((
            EscMenuUI,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: px(16),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.03, 0.10, 0.95)),
            GlobalZIndex(100),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("Paused"),
                TextFont {
                    font: asset_server
                        .load("Bonus/kenvector_future_thin.ttf")
                        .into(),
                    font_size: FontSize::Px(50.0),
                    ..default()
                },
            ));
            parent.spawn((
                button(&asset_server, "Continue"),
                observe(continue_clicked),
            ));

            parent.spawn((
                button(&asset_server, "Back to Menu"),
                observe(back_to_menu),
            ));

            parent.spawn((
                button(&asset_server, "Quit"),
                observe(quit_clicked),
            ));
        });
}

fn continue_clicked(
    _event: On<Activate>,
    mut next_pause: ResMut<NextState<PauseState>>,
) {
    next_pause.set(PauseState::Running);
}

fn back_to_menu(
    _event: On<Activate>,
    mut next_state: ResMut<NextState<AppState>>,
    mut next_pause: ResMut<NextState<PauseState>>
) {
    next_pause.set(PauseState::Running);
    next_state.set(AppState::Menu);
}

fn quit_clicked(
    _event: On<Activate>,
    mut exit: MessageWriter<AppExit>,
) {
    exit.write(AppExit::Success);
}

fn despawn_escmenu(
    mut commands: Commands,
    query: Query<Entity, With<EscMenuUI>>,
    mut time: ResMut<Time<Virtual>>,
) {
    for entity in &query {
        commands.entity(entity).despawn();
    }

    time.unpause();
}