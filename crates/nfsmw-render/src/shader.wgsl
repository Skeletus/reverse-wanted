struct Camera { view_projection: mat4x4<f32>, eye: vec4<f32> }
@group(0) @binding(0) var<uniform> camera: Camera;
@group(1) @binding(0) var color_texture: texture_2d<f32>;
@group(1) @binding(1) var color_sampler: sampler;
@group(1) @binding(2) var<uniform> tint: vec4<f32>;
struct Model { matrix: mat4x4<f32>, normal: mat4x4<f32> }
@group(2) @binding(0) var<uniform> model: Model;
struct Output { @builtin(position) clip: vec4<f32>, @location(0) normal: vec3<f32>, @location(1) uv: vec2<f32>, @location(2) world: vec3<f32>, @location(3) color: vec4<f32> }
@vertex fn vs_main(@location(0) p: vec3<f32>, @location(1) n: vec3<f32>, @location(2) uv: vec2<f32>, @location(3) color: vec4<f32>) -> Output {
    var o: Output;
    let world = model.matrix * vec4<f32>(p, 1.0);
    o.clip = camera.view_projection * world;
    o.normal = (model.normal * vec4<f32>(n, 0.0)).xyz; o.uv = uv; o.world = world.xyz; o.color = color;
    return o;
}
@fragment fn fs_main(v: Output, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let texel = textureSample(color_texture, color_sampler, v.uv) * tint * v.color;
    if texel.a < 0.025 { discard; }
    let n = normalize(select(-v.normal, v.normal, front));
    let light = normalize(vec3<f32>(-0.4, 0.8, 0.55));
    let diffuse = max(dot(n, light), 0.0);
    let secondary = max(dot(n, normalize(vec3<f32>(0.6, 0.3, -0.6))), 0.0);
    let half_direction = normalize(light + normalize(camera.eye.xyz - v.world));
    let specular = pow(max(dot(n, half_direction), 0.0), 48.0) * 0.12;
    return vec4<f32>(texel.rgb * (0.40 + diffuse * 0.53 + secondary * 0.16) + vec3<f32>(specular), texel.a);
}

// Native environmental quads use texture/color modulation without world lighting.
@fragment fn fs_particle(v: Output) -> @location(0) vec4<f32> {
    return textureSample(color_texture, color_sampler, v.uv) * tint * v.color;
}
