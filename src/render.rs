use bevy::{
    ecs::{query::QueryItem, system::lifetimeless::Read},
    prelude::*,
    render::{
        gpu_component_array_buffer::{
            GpuComponentArray, GpuComponentArrayBuffer, GpuComponentArrayBufferPlugin,
        },
        render_resource::{AsBindGroup, ShaderType},
        storage::ShaderBuffer,
    },
    shader::ShaderRef,
};
use bytemuck::{Pod, Zeroable};

use crate::simulation::{GRID_SIZE, SimulationData};

const SHADER_ASSET_PATH: &str = "shaders/simulation_material.wesl";

pub(crate) struct RenderPlugin;

impl Plugin for RenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MaterialPlugin::<SimulationMaterial>::default(),
            GpuComponentArrayBufferPlugin::<SimulationData>::default(),
        ))
        .add_systems(PreStartup, setup);
    }
}

fn setup(
    mut commands: Commands,
    mut materials: ResMut<Assets<SimulationMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    simulation_data: Res<GpuComponentArray<SimulationData>>,
) {
    let grid_mesh = meshes.add(Cuboid::from_length(1.0));

    let simulation_material = materials.add(SimulationMaterial {
        data: simulation_data.buffer.clone(),
        color_range: ColorRange::new(
            Vec3::new(1.0, 0.0, 0.0),
            0.0,
            Vec3::new(0.0, 0.0, 0.5),
            100.0,
            0.5,
        ),
    });

    commands.insert_resource(SimulationAssets::new(grid_mesh, simulation_material));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.6 * GRID_SIZE, 0.2 * GRID_SIZE, 0.6 * GRID_SIZE).looking_at(Vec3::ZERO, Vec3::Z), // TODO dynamic camera
    ));
}

#[derive(Resource)]
pub(crate) struct SimulationAssets {
    material: Handle<SimulationMaterial>,
    mesh: Handle<Mesh>,
}

impl SimulationAssets {
    fn new(mesh: Handle<Mesh>, material: Handle<SimulationMaterial>) -> Self {
        Self {
            mesh,
            material,
        }
    }

    pub(crate) fn mesh(&self) -> Handle<Mesh> {
        self.mesh.clone()
    }

    pub(crate) fn material(&self) -> Handle<SimulationMaterial> {
        self.material.clone()
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub(crate) struct SimulationMaterial {
    #[storage(0, read_only)]
    data: Handle<ShaderBuffer>,
    #[uniform(1)]
    color_range: ColorRange,
}

impl Material for SimulationMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER_ASSET_PATH.into()
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(crate) struct GpuSimulationData {
    value: f32,
    padding: Vec3, // needs 16 byte alignment. TODO figure out a better use for this padding memory
}

impl GpuComponentArrayBuffer for SimulationData {
    type QueryData = Read<SimulationData>;
    type QueryFilter = Changed<SimulationData>;
    type Out = GpuSimulationData;

    fn extract_component(item: QueryItem<'_, '_, Self::QueryData>) -> Option<Self::Out> {
        Some(GpuSimulationData {
            value: **item,
            padding: Vec3::ZERO,
        })
    }
}

#[derive(Clone, Debug, ShaderType)]
struct ColorRange {
    low_color: Vec3,
    low_value: f32,
    high_color: Vec3,
    high_value: f32,
    opacity: f32,
    padding: Vec3,
}

impl ColorRange {
    fn new(
        low_color: Vec3,
        low_value: f32,
        high_color: Vec3,
        high_value: f32,
        opacity: f32,
    ) -> Self {
        Self {
            low_color,
            low_value,
            high_color,
            high_value,
            opacity,
            padding: Vec3::ZERO,
        }
    }
}
