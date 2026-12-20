
struct Outcrop {
    @location(0) position: vec3f,
    @location(1) normal: vec3f,
    @location(2) parent_pos: vec3f,
    @location(3) color: vec3f,
    @location(4) center: vec4f,
    @location(5) x: vec4f,
    @location(6) y: vec4f,
    @location(7) z: vec4f,
}

fn outcrop_offset(v: Outcrop) -> vec3f {
    let p = mix(v.position, v.parent_pos, v.center.w);
    return v.x.xyz * p.x + v.y.xyz * p.y + v.z.xyz * p.z;
}

@vertex fn vs_outcrop_shadow(v: Outcrop) -> @builtin(position) vec4f {
    return camera.view_projection * vec4f(v.center.xyz + outcrop_offset(v), 1.);
}

@vertex fn vs_outcrop(v: Outcrop) -> Output {
    let offset = outcrop_offset(v);
    // Inverse transpose of a scaled orthogonal frame. Shallow ledges can
    // have an order of magnitude more lateral span than exposed depth.
    let n = v.normal / max(vec3f(dot(v.x.xyz,v.x.xyz), dot(v.y.xyz,v.y.xyz),
                                dot(v.z.xyz,v.z.xyz)), vec3f(1e-8));
    var o: Output;
    o.clip = camera.view_projection * vec4f((v.center.xyz - camera.eye.xyz) + offset, 1.);
    o.world = v.center.xyz + offset;
    o.normal = normalize(v.x.xyz * n.x + v.y.xyz * n.y + v.z.xyz * n.z);
    o.color = vec4f(v.color * vec3f(v.x.w, v.y.w, v.z.w), 1.);
    o.uv = vec2f(0.);
    o.brake = 0.;
    return o;
}
