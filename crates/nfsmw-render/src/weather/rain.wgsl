// One fixed pool of analytic trajectories. No particle buffers, readback,
// per-emitter textures or changes to the destruction particle cache.
@group(0) @binding(0) var<uniform> env:Lighting;
@group(0) @binding(1) var heights:texture_2d<f32>;
struct Drop {
    @builtin(position) clip:vec4f,
    @location(0) uv:vec2f,
    @location(1) tint:vec4f,
    @location(2) mist:f32,
}

fn rain_height(xz:vec2f)->vec2f {
    return textureLoad(heights,vec2i((xz-env.rain.grid.xy)*env.rain.grid.z),0).rg;
}

fn seed(i:u32)->vec3f {
    var a=vec3u(i,i+11291u,i+9373u)*vec3u(76543u,37531u,97321u);
    a=(a^(a>>vec3u(16u)))*vec3u(2246822519u);
    a=(a^(a>>vec3u(13u)))*vec3u(3266489917u);
    return vec3f(a>>vec3u(8u))*(1./16777216.);
}

@vertex fn vs_rain(@builtin(vertex_index) corner:u32,@builtin(instance_index) slot:u32)->Drop {
    var o:Drop;
    o.clip=vec4f(2.,2.,2.,1.);
    let uv=vec2f(select(-1.,1.,corner==1u || corner==4u || corner==5u),
                 select(-1.,1.,corner==2u || corner==3u || corner==5u));
    let budget=env.rain.quality;
    let time=env.rain.state.w;
    let size=env.rain.screen.xy;
    let eye=env.eye.xyz;
    let sun=daylight(env.sun.y);
    let light=mix(vec3f(0.28,0.36,0.53),vec3f(1.05,1.08,1.13),sun);
    o.uv=uv;
    if slot<u32(budget.y) {
        // Wrap the moving volume in world space. Fade at its boundary before
        // reusing a trajectory on the other side of the camera.
        let s=seed(slot);
        let k=seed(slot+45117u);
        let terminal=5.4+5.7*k.y;
        let drift=env.rain.wind.zw*(0.65+0.35*k.x);
        let extent=vec3f(48.,20.,48.);
        let travel=vec3f(drift.x,-terminal*time,drift.y);
        let p=(fract(s+(travel-eye)/extent)-0.5)*extent;
        let r=length(p);
        if r<0.75 || r>24. || p.y+eye.y<rain_height(p.xz+eye.xz).x+0.015 {return o;}
        let clip=env.vp*vec4f(p,1.);
        if clip.w<0.65 || any(abs(clip.xy)>vec2f(clip.w*1.25)) {return o;}
        let wind=env.rain.wind.xy*(0.65+0.35*k.x);
        let fall=vec3f(wind.x,-terminal,wind.y)*(0.015+0.009*k.y);
        let tail=env.vp*vec4f(p-fall,1.);
        // Include angular motion by projecting the point through both views.
        let last=env.rain.last_vp*vec4f(p+env.rain.travel.xyz,1.);
        let cameraDelta=(last.xy/max(0.1,last.w)-clip.xy/clip.w)*env.rain.travel.w;
        let displacement=(tail.xy/max(0.1,tail.w)-clip.xy/clip.w+cameraDelta)*size*0.5;
        let len=max(0.001,length(displacement));
        let dir=displacement/len;
        let width=clamp((0.0014+0.002*k.z)*size.y/clip.w,0.74,1.38);
        let offset=uv.x*vec2f(-dir.y,dir.x)*width+uv.y*dir*clamp(len*0.5,1.1,0.042*size.y);
        let fade=(1.-smoothstep(14.,24.,r))*smoothstep(0.75,2.1,r)*(1.-smoothstep(8.,10.,abs(p.y)));
        let alpha=fade*(0.15+0.31*k.z)*min(1.,10./r)*clamp(26./len,0.47,1.);
        o.clip=vec4f(clip.xy+offset*2./size*clip.w,clip.zw);
        o.tint=vec4f(light,alpha);
        return o;
    }

    let i=slot-u32(budget.y);
    var pos=vec3f(0.);
    var radius=vec2f(0.);
    var opacity=0.;
    if i<u32(budget.z) {
        // Short crown of droplets above the first surface struck from above.
        let cycle=time*6.7+seed(i).x;
        let k=seed(i+2781u+u32(floor(cycle))*3779u);
        let age=fract(cycle);
        let xz=(fract(k.yz-eye.xz/24.)-0.5)*24.;
        let deck=rain_height(xz+eye.xz);
        let h=deck.x-eye.y;
        if h < -9. || h > 6. || deck.y<0. {return o;}
        pos=vec3f(xz.x,h+age*(1.-age)*0.12+0.005,xz.y);
        radius=vec2f(0.009+age*0.031,0.011+age*0.013);
        opacity=(1.-age)*0.29;
        o.mist=-1.;
    } else {
        let jet=i-u32(budget.z);
        let id=jet/u32(budget.w);
        let v=env.rain.jets[id];
        let speed=length(v.xyz);
        if speed<1. {return o;}
        let tire=env.tires[id];
        let load=smoothstep(1.8,25.,speed);
        let k=seed(jet+977u);
        let cycle=time*3.1+k.x;
        let random=seed(jet+u32(floor(cycle))*31u);
        let age=fract(cycle);
        let side=vec3f(-v.z,0.,v.x)/speed;
        let across=(random.x-0.5)*(1.45+3.2*v.w);
        let t=age*0.32;
        let burst=(1.6+2.6*v.w)*random.y*load;
        let drift=vec3f(env.rain.wind.x,0.,env.rain.wind.y)*t*t;
        pos=tire.xyz-eye-vec3f(0.,tire.w*0.91,0.)
            -v.xyz*(t*(0.32+0.54*random.z)) + side*across*age + drift;
        pos.y+=t*(burst+1.5*random.z-4.9*t);
        radius=vec2f(0.19+age*0.48,0.105+age*0.31)*(1.+v.w*0.56);
        opacity=env.rain.screen.z*load*(0.085+0.10*v.w)*(1.-age)*smoothstep(0.,0.16,age);
        if random.z<0.28 {
            radius=vec2f(0.004,0.017)*(1.+v.w);
            opacity*=2.4;
        } else {o.mist=1.;}
    }
    let clip=env.vp*vec4f(pos,1.);
    if clip.w<0.8 {return o;}
    o.clip=vec4f(clip.xy+uv*radius*vec2f(size.y/size.x,1.)*1.7,clip.zw);
    o.tint=vec4f(light*0.8,opacity*smoothstep(0.8,2.2,clip.w));
    return o;
}

@fragment fn fs_rain(o:Drop)->@location(0) vec4f {
    let r2=dot(o.uv,o.uv);
    let edge=max(0.,1.-r2);
    var shape=edge;
    if o.mist<0. {
        let crown=abs(abs(o.uv.x)-0.54-o.uv.y*0.32);
        shape=edge*(1.-smoothstep(0.,0.41,crown));
    } else if o.mist>0. {
        let billow=noise(o.uv*3.7+env.rain.state.w*0.8);
        shape=edge*edge*(0.37+billow*1.05);
    }
    return vec4f(o.tint.rgb,o.tint.a*shape);
}
