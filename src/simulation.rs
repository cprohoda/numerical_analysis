use bevy::prelude::*;

use crate::render::SimulationAssets;

pub const GRID_SIZE: f32 = 10.0;
pub const CELL_SIZE: f32 = 1.0;

pub(crate) struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(Update, simulate);
    }
}

fn setup(mut commands: Commands, assets: Res<SimulationAssets>) {
    let cell_high = (GRID_SIZE / (2.0 * CELL_SIZE)).ceil() as i32;
    let cell_low = -(GRID_SIZE / (2.0 * CELL_SIZE)).floor() as i32;

    let cell_batch = (cell_low..cell_high)
        .flat_map(|x| {
            (cell_low..cell_high)
                .flat_map(|y| {
                    (cell_low..cell_high)
                        .map(|z| {
                            (
                                Transform::from_xyz(x as f32, y.clone() as f32, z as f32),
                                Mesh3d(assets.mesh()),
                                MeshMaterial3d(assets.material()),
                                SimulationData(
                                    100.0_f32.min(100.0 / (x as f32 * y as f32 * z as f32)),
                                ),
                            )
                        })
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    commands.spawn_batch(cell_batch);
}

#[derive(Clone, Copy, Component, Debug, Deref, DerefMut)]
pub(crate) struct SimulationData(f32);

fn simulate(mut cells: Query<(&Transform, &mut SimulationData)>) {
    /*
        Need these sorted because I'll be retrieving them by location during the update.
        Will be sorted by x first, then y, then z

        TODO: change this up to avoid reordering each frame, but consider using a resource and then rendering from a single location
    */
    let mut ordered_cells: Vec<(&Transform, Mut<SimulationData>)> = cells.iter_mut().sort_by::<&Transform>(|left, right| {
        let lt = left.translation;
        let rt = right.translation;
        (lt.x, lt.y, lt.z).partial_cmp(&(rt.x, rt.y, rt.z)).expect(format!("Some non comparable number like nan on the following cell translations: left: {:?}, right: {:?}", left, right).as_str())
    }).collect::<Vec<_>>();

    // then calculate the updated values
    let updates = ordered_cells
        .iter()
        .map(|(transform, _)| {
            let p = transform.translation;
            let mut total = 0.0;

            (-1..1).for_each(|delta_x| {
                (-1..1).for_each(|delta_y| {
                    (-1..1).for_each(|delta_z| {
                        /*
                            TODO here's where it needs the most improvement. Ex:
                                - Incorporating time
                                - Introduce a dampening/forcing factor
                                - Holistic understanding of how different algos affect it
                                - Ideally swap-in-replacement for various algorithms to test differences easily
                                - Etc
                        */
                        let factor = if delta_x == 0 && delta_y == 0 && delta_z == 0 {
                            0.8
                        } else {
                            -0.2 / 6.0
                        };
                        if let Some((_, data)) = ordered_cells.get(find_cell_index(
                            p.x + delta_x as f32,
                            p.y + delta_y as f32,
                            p.z + delta_z as f32,
                        )) {
                            total += factor * ***data;
                        }
                    });
                });
            });

            total
        })
        .collect::<Vec<f32>>();

    // then actually update the data
    ordered_cells.iter_mut().for_each(|(transform, data)| {
        let p = transform.translation;
        let Some(updated_value) = updates.get(find_cell_index(p.x, p.y, p.z)) else {
            return;
        };
        ***data = *updated_value;
    });
}

fn find_cell_index(x: f32, y: f32, z: f32) -> usize {
    let dimension_min = (GRID_SIZE / (2.0 * CELL_SIZE)).ceil();
    let dimension_max = -(GRID_SIZE / (2.0 * CELL_SIZE)).floor();
    let cell_count_dimension = (GRID_SIZE / (CELL_SIZE)).ceil();

    (
        (x - dimension_min) / (dimension_max - dimension_min) * CELL_SIZE
        + (y - dimension_min) / (dimension_max - dimension_min) * CELL_SIZE * cell_count_dimension
        + (z - dimension_min) / (dimension_max - dimension_min) * CELL_SIZE * cell_count_dimension * cell_count_dimension
    ) as usize
}
