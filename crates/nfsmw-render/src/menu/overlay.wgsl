struct Vertex {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs(@location(0) p: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) c: vec4<f32>) -> Vertex {
    return Vertex(vec4(p, 0., 1.), uv, c);
}

@group(0) @binding(0) var atlas: texture_2d<f32>;
@group(0) @binding(1) var mask_sampler: sampler;

@fragment
fn fs(input: Vertex) -> @location(0) vec4<f32> {
    let dx = dpdx(input.uv);
    let dy = dpdy(input.uv);
    // Solid fills and gradients use a constant UV. Only glyphs need the
    // four subsamples that keep oblique stems readable at 720p.
    if all(dx == vec2(0.)) && all(dy == vec2(0.)) {
        return input.color;
    }
    let a = 0.25 * (dx + dy);
    let b = 0.25 * (dx - dy);
    let uv = input.uv;
    let coverage = 0.25 * (
        textureSampleGrad(atlas, mask_sampler, uv+a, dx*0.42, dy*0.42).r +
        textureSampleGrad(atlas, mask_sampler, uv-a, dx*0.42, dy*0.42).r +
        textureSampleGrad(atlas, mask_sampler, uv+b, dx*0.42, dy*0.42).r +
        textureSampleGrad(atlas, mask_sampler, uv-b, dx*0.42, dy*0.42).r);
    // Compensate for linear blending on an sRGB surface. Otherwise dark
    // lettering looks too light when its backing changes on selection.
    let edge = coverage * (1. - coverage);
    let alpha = coverage + select(-0.6, 0.6, input.color.g < 0.1) * edge;
    return vec4(input.color.rgb, input.color.a * alpha);
}
