struct LocalLight { position: vec4f, direction: vec4f }
struct TrafficBeam { origin:vec4f, axis:vec4f, right:vec4f, flux:vec4f }
struct TrafficGrid {
    info: vec4u, cells: array<vec4u,256>, lights: array<TrafficBeam,32>,
    shadows: array<vec4f,128>
}
struct Rain {
    state:vec4f, grid:vec4f, wind:vec4f, drops:vec4f, quality:vec4f,
    screen:vec4f, last_vp:mat4x4f, travel:vec4f, jets:array<vec4f,16>, fog:vec4f
}
struct Lighting {
    light_vp: mat4x4f, eye: vec4f, wind: vec4f, weather: vec4f, vp: mat4x4f, inverse_vp: mat4x4f,
    sun: vec4f, control: vec4f, effects: vec4f,
    contact:array<vec4f,8>, tires:array<vec4f,16>, lamps: array<LocalLight,16>,
    traffic:TrafficGrid,
    far_vp:mat4x4f, ranges:vec4f,
    street_cells:array<vec4u,1024>, streets:array<LocalLight,128>,
    motion:vec4f, player:vec4f, rain:Rain,
    grading:vec4f, // intensity, Classic, daylight through weather and shelter, low sun
}
fn daylight(h:f32)->f32 { return smoothstep(-0.14,0.25,h); }
fn warmth(h:f32)->f32 {return 1.-smoothstep(0.,0.47,abs(h));}
fn storm_horizon(sun:vec3f)->vec3f {
    let base=mix(vec3f(0.026,0.037,0.065),vec3f(0.43,0.52,0.59),daylight(sun.y));
    return base+vec3f(0.25,0.115,0.032)*warmth(sun.y);
}
fn sun_color(h:f32)->vec3f {return mix(vec3f(1.,0.94,0.82),vec3f(1.,0.36,0.085),warmth(h));}
// Change the pigment before lighting, so green signs, paint and reflected
// sky don't get mistaken for leaves. Keep variation in the red maples.
fn autumn_leaf(base:vec3f, grading:vec4f)->vec3f {
    let gold=vec3f(base.r*1.08+0.52*base.g, base.g*0.91+0.07*base.r, base.b*0.64);
    return mix(base,gold,grading.x*grading.z*mix(0.57,0.88,grading.y));
}
// The sunlit pavement in the recorded daylight views is much brighter
// than the shaded shop fronts. Expose the direct lobe, leaving skylight,
// vehicle finishes, emissive lights and the reflection probe alone.
fn scenery_gain(grading:vec4f,paving:bool)->vec3f {
    let gain=mix(0.42,1.12,grading.y)*select(0.68,2.85,paving);
    return vec3f(1.)+vec3f(1.,0.95,0.73)*(gain*grading.x*grading.z);
}
fn atmosphere(ray:vec3f, sun:vec3f)->vec3f {
    let day=daylight(sun.y);
    let dawn=warmth(sun.y);
    let alignment=max(dot(ray,sun),0.);
    let horizon=mix(vec3f(0.046,0.063,0.12),vec3f(0.68,1.05,1.34),day)
        + dawn*vec3f(1.25,0.32,0.08)*(0.24+alignment*alignment);
    let zenith=mix(vec3f(0.004,0.009,0.032),vec3f(0.035,0.245,0.59),day);
    let base=mix(horizon,zenith,pow(clamp(ray.y,0.,1.),0.46));
    let glow=sun_color(sun.y)*(pow(alignment,12.)*0.65+pow(alignment,180.)*1.8+pow(alignment,4800.)*16.);
    return base+glow*smoothstep(-0.09,0.06,sun.y);
}


// Both sides of a vegetation LOD transition use the same screen-space
// sample, including in the sun's depth pass. The pattern is time independent.
fn lod_sample(pixel:vec2f)->f32 {
    return fract(52.982*fract(dot(floor(pixel),vec2f(0.06711,0.005838))));
}
fn lod_visible(pixel:vec2f,mask:f32)->bool {
    let value=lod_sample(pixel);
    return select(value<mask,value>=-mask,mask<0.);
}

fn hash(p:vec2f)->f32 {
    var q=fract(vec3f(p.xyx)*0.1031);
    q+=dot(q,q.yzx+33.33);
    return fract((q.x+q.y)*q.z);
}
fn noise(p:vec2f)->f32{
    let cell=floor(p);
    let f=fract(p);
    let w=f*f*(3.-2.*f);
    return mix(mix(hash(cell),hash(cell+vec2f(1.,0.)),w.x),
        mix(hash(cell+vec2f(0.,1.)),hash(cell+1.),w.x),w.y);
}
fn cloud_sky(ray:vec3f,sun:vec3f,eye:vec2f,rough:f32)->vec3f{
    let day=daylight(sun.y);
    let p=ray.xz/max(0.07,ray.y+0.12)*1.65+eye*0.00065;
    let f=noise(p)*0.54+noise(p*2.2)*0.26+noise(p*4.6)*0.13+noise(p*10.)*0.07;
    // Integrate fine cloud contrast toward mean coverage for broad lobes.
    let cover=mix(smoothstep(0.5,0.76,f)*0.76,0.22,smoothstep(0.12,0.58,rough))
        *smoothstep(-0.05,0.12,ray.y);
    let clouds=mix(vec3f(0.055,0.067,0.12),vec3f(1.8,1.85,1.9),day)
        +warmth(sun.y)*vec3f(1.,0.37,0.17);
    return mix(atmosphere(ray,sun),clouds*(0.6+f*0.7),cover);
}

// GGX half-width scales with perceptual roughness squared. Cube texels
// subtend approximately 2 / faceWidth radians near the face center.
fn painted_radiance(cube:texture_cube<f32>, s:sampler, ray:vec3f, sun:vec3f, eye:vec2f, rough:f32)->vec3f {
    let lod=log2(max(1.,0.5*f32(textureDimensions(cube,0).x)*rough*rough));
    let hit=textureSampleLevel(cube,s,ray,lod);
    // RGB is premultiplied by coverage. Add sky only for uncovered rays.
    if hit.a>=0.9999 {return hit.rgb;}
    let sky=min(cloud_sky(ray,sun,eye,rough),vec3f(1.65));
    let ground=vec3f(0.084,0.073,0.064)*(0.12+daylight(sun.y));
    return hit.rgb+(1.-hit.a)*mix(ground,sky,smoothstep(-0.18,0.08,ray.y));
}

