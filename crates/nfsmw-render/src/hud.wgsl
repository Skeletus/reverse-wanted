struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) mask: vec3<f32>,
};
@vertex fn vs_main(@location(0) position: vec2<f32>, @location(1) uv: vec2<f32>,
                   @location(2) color: vec4<f32>, @location(3) mask: vec3<f32>) -> VertexOut {
    return VertexOut(vec4<f32>(position, 0., 1.), uv, color, mask);
}
@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var image_sampler: sampler;
@group(1) @binding(0) var mask_texture: texture_2d<f32>;
@fragment fn fs_main(input: VertexOut) -> @location(0) vec4<f32> {
    var color = textureSample(image, image_sampler, input.uv) * input.color;
    if input.mask.z > 4.5 {
        // The original black FEng backings attenuate display RGB. Convert
        // that attenuation before blending over this linear framebuffer.
        return vec4(0., 0., 0., 1. - pow(1. - clamp(color.a, 0., 1.), 2.2));
    } else if input.mask.z > 3.5 {
        // Heat icon glow adds light without attenuating the scene behind it.
        return vec4(color.rgb * color.a, 0.);
    } else if input.mask.z > 0.5 {
        let coverage = textureSampleLevel(mask_texture, image_sampler, input.mask.xy, 0.).a;
        if input.mask.z > 2.5 {
            color.a *= coverage;
        } else if input.mask.z < 1.5 {
            if any(abs(input.uv - vec2(0.5)) > vec2(0.5)) { discard; }
            color.a *= coverage;
        } else {
            color.a *= min(1., coverage / 0.8);
        }
    }
    return vec4(color.rgb * color.a, color.a);
}
