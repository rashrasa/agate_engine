struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) color: vec3<f32>,
}

struct Instance {
    @location(2) x: vec4<f32>,
    @location(3) y: vec4<f32>,
    @location(4) z: vec4<f32>,
    @location(5) w: vec4<f32>,
    @location(6) v: vec4<f32>,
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

    let speed = length(inst.v.xyz);

    let color_a = vec3<f32>(0, 0, 255) / 255;
    let color_b = vec3<f32>(0, 255, 0) / 255;
    let color_c = vec3<f32>(255, 0, 0) / 255;

    let l = speed / global.max_speed;

    let a = select(0.0, (0.5 - l) / 0.5, l <= 0.5);
    let b = select((1 - l) / 0.5, l / 0.5, l <= 0.5);
    let c = select(0.0, (l - 0.5) / 0.5, l >= 0.5);

    out.color = vec4(a * color_a + b * color_b + c * color_c, 1.0);
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return in.color;
}
