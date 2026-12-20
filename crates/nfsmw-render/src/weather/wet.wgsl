@group(3) @binding(14) var rain_surface:texture_2d<f32>;

// Second component records where the receiving deck can retain water.
fn roof(p:vec3f)->vec2f {
    let q=p.xz-env.rain.grid.xy;
    if any(q<vec2f(0.)) || any(q>=vec2f(env.rain.grid.w)) {return vec2f(-1e5,1.);}
    return textureLoad(rain_surface,vec2i(q*env.rain.grid.z),0).rg;
}
fn surface_film(p:vec3f)->f32 {
    if env.effects.w<=0. {return 0.;}
    return env.effects.w*(1.-smoothstep(0.32,0.68,roof(p).x-p.y));
}

// Materials with a known substrate are wetted after all the detail layers.
fn detail_film(p:vec3f)->f32 {
    if material.stream.z>0. {return 0.;}
    return surface_film(p);
}

struct WetLayer { tint:f32, rough:f32, coat:f32, width:f32 }

// Substrate IDs from weather::substrate. The four artist parameters are
// absorption, fractional base polishing, continuous film area and its
// perceptual roughness. Sealed asphalt retains a film, while porous slabs
// absorb water even where no continuous, optically smooth layer forms.
fn wet_layer(kind:f32,rough:f32,damp:f32,mask:f32,pool:f32,rail:f32)->WetLayer {
    let metal=vec4f(0.055,0.14,0.54,0.21);
    var response=metal;
    if kind==1. {response=vec4f(0.37,0.29,0.66,0.31);} // asphalt and paint
    if kind==2. {response=vec4f(0.25,0.08,0.09,0.62);} // concrete
    if kind==3. {response=vec4f(0.27,0.16,0.24,0.46);} // stone
    if kind==4. {response=mix(vec4f(0.39,0.09,0.035,0.74),metal,rail);} // soil and ballast
    let stain=max(damp,pool);
    let film=damp*mask*(1.-0.34*smoothstep(0.75,0.98,rough));
    return WetLayer(1.-response.x*stain,rough*(1.-response.y*film),
                    mix(response.z*film,1.,pool),mix(response.w,0.083,pool));
}

// The screen trace is a single unfiltered ray. Let the filtered probe carry
// broad lobes and fade in the ray only where a smooth water surface exists.
fn water_ray(pool:f32,width:f32)->f32 {
    return smoothstep(0.18,0.85,pool)*(1.-smoothstep(0.11,0.35,width));
}

fn basin_hash(cell:vec2i)->f32 {
    let p=bitcast<vec2u>(cell);
    let a=p.x*1597334677u ^ p.y*3812015801u;
    let b=(a^(a>>16u))*2246822519u;
    return f32(b>>8u)/16777216.;
}
fn basin(p:vec2f)->f32 {
    let a=vec2i(floor(p));
    let f=smoothstep(vec2f(0.),vec2f(1.),fract(p));
    return mix(mix(basin_hash(a),basin_hash(a+vec2i(1,0)),f.x),
               mix(basin_hash(a+vec2i(0,1)),basin_hash(a+vec2i(1)),f.x),f.y);
}
fn standing_water(p:vec3f,up:f32,stored:f32)->f32 {
    if stored<=0. || up<0.986 {return 0.;}
    let depth=0.65*basin(p.xz*0.48)+0.24*basin(p.xz*1.34)+0.11*basin(p.xz*4.3);
    let edge=0.99-0.37*stored;
    return stored*smoothstep(edge,edge+0.078,depth)*smoothstep(0.986,0.998,up);
}

// A damped travelling ring. Keep each footprint inside its source cell.
fn ripples(p:vec2f)->vec2f {
    let cell=floor(p);
    let seed=hash(cell);
    let phase=fract(env.rain.state.w*1.84+seed*7.);
    let center=0.35+0.3*vec2f(hash(cell+31.),hash(cell-147.));
    let v=fract(p)-center;
    let d=length(v);
    let r=d-0.36*phase;
    let mask=1.-smoothstep(env.rain.state.x*0.72,env.rain.state.x*0.72+0.08,seed);
    let slope=sin(r*94.)*exp(-230.*r*r)*(1.-phase);
    return mask*slope*v/max(d,0.001);
}

// Project onto the dominant body-local plane so beads follow individual
// panels through turns. Small pinned drops and larger moving rivulets
// have separate size, lifetime and flow fields.
fn beads(uv:vec2f,film:f32,flow:f32)->vec3f {
    let q=uv+vec2f(0.,flow);
    let cell=floor(q);
    let seed=hash(cell);
    let age=fract(seed*5.+env.rain.state.w*0.12);
    let growth=smoothstep(0.,0.24,age)*(1.-smoothstep(0.80,1.,age));
    let size=0.047+0.141*seed*seed;
    let offset=0.27+0.46*vec2f(hash(cell-67.),hash(cell+123.));
    let d=(fract(q)-offset)/size;
    let r2=dot(d,d);
    let mask=growth*film*(1.-smoothstep(0.48,1.18,r2));
    return vec3f(d*mask,mask);
}
fn beaded_panel(p:vec3f,n:vec3f,glass:bool,film:f32)->vec4f {
    let axis=transpose(mat3x3f(model.matrix[0].xyz,model.matrix[1].xyz,model.matrix[2].xyz));
    let local=axis*(p-model.matrix[3].xyz);
    let normal=abs(axis*n);
    let top=normal.y>max(normal.x,normal.z);
    let u=select(vec3f(1.,0.,0.),vec3f(0.,0.,1.),!top && normal.x>normal.z);
    let v=select(vec3f(0.,-1.,0.),vec3f(0.,0.,1.),top);
    let uv=vec2f(dot(local,u),dot(local,v));
    let runoff=env.rain.drops.z*select(1.1,1.9,glass);
    let staticDrops=beads(uv*67.,film,0.);
    let streams=beads(uv*vec2f(35.,19.),film,-runoff);
    let shape=staticDrops*0.68+streams;
    let delta=(u*shape.x+v*shape.y)*axis;
    return vec4f(normalize(n+delta*0.73),min(1.,shape.z));
}
