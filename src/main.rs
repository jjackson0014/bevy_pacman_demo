//// Crates ////
use bevy::prelude::*;

//// Constants ////
// Window
pub const TILE_SIZE: f32 = 16.0;
pub const SCREEN_WIDTH: f32 = 448.0;
pub const SCREEN_HEIGHT: f32 = 512.0;

// Colors
pub const BLACK: Color = Color::srgb(0.0, 0.0, 0.0);

fn main() {
    App::new()
        // Default Plugins and Config
        .add_plugins((
            DefaultPlugins
                .set(
                    WindowPlugin {
                        primary_window: Some(Window {
                            resolution: (SCREEN_WIDTH, SCREEN_HEIGHT).into(),
                            title: "PacMan".into(),
                            ..default()
                        }),
                        ..default()
                    },
                )
                .set(ImagePlugin::default_nearest()),
        ))
        // Resources
        // States
        // Systems - Startup
        // Systems - Pre-Update
        // Systems - Update
        .run();
}

//// Components ////


/// Resources ////


/// Systems ////

// Spawn a Camera Entity 
pub fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2dBundle::default());
}