import bevy_pbr::render::{forward_io::VertexOutput, mesh_bindings::mesh};

struct SimulationData {
    value: f32,
}

struct SimulationDataArray {
    data: array<SimulationData>,
}

struct ColorRange {
    low_color: vec3<f32>,
    low_value: f32,
    high_color: vec3<f32>,
    high_value: f32,
    opacity: f32,
    padding: vec3<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage> simulation_data: SimulationDataArray;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<uniform> color_range: ColorRange;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let tag = mesh[in.instance_index].tag;

    let value = simulation_data.data[tag].value;

    let color = min(
        color_range.high_color,
        max(
            color_range.low_color,
            color_range.low_color + (color_range.high_color - color_range.low_color) * value / (color_range.high_value - color_range.low_value),
        ),
    );

    return vec4<f32>(color, color_range.opacity);
}
