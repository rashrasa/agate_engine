struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normals: vec3<f32>,
    @location(2) uv: vec2<f32>,
}

struct Instance {
    @location(3) x: vec4<f32>,
    @location(4) y: vec4<f32>,
    @location(5) z: vec4<f32>,
    @location(6) w: vec4<f32>,
}

struct Camera {
    view_proj: mat4x4<f32>,
}

struct Global {
    max_speed: f32,
}

@group(0) @binding(0)
var<uniform> camera: Camera;

@group(1) @binding(0)
var<uniform> global: Global;

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec4<f32>,
}

@vertex
fn vs_main(vert: VertexInput, inst: Instance) -> VertexOutput {
    var out: VertexOutput;

    let model = mat4x4(
            inst.x,
            inst.y,
            inst.z,
            inst.w,
        );
    out.clip_position = camera.view_proj * model * vec4<f32>(vert.position, 1.0);

    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return in.color;
}
