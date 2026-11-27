use bevy::prelude::*;

mod render;
mod simulation;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            render::RenderPlugin,
            simulation::SimulationPlugin,
        ))
        .run();
}
