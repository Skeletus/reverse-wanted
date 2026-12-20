// Shared by world surfaces, instanced rocks and ground cover.
fn street_mask(p:vec3f)->vec4u {
    if env.ranges.y==0. {return vec4u(0u);}
    let cell=vec2i(floor((p.xz-env.eye.xz)/32.+16.));
    if any(cell<vec2i(0)) || any(cell>=vec2i(32)) {return vec4u(0u);}
    return env.street_cells[u32(cell.y*32+cell.x)];
}
// Project the existing vehicle footprints toward the receiver. The finite
// lantern widens the penumbra with separation, without another shadow map.
fn park_visibility(light:vec3f,delta:vec3f)->f32 {
    var visibility=1.;
    for(var i=0;i<4;i++){
        let body=env.contact[2*i];
        if body.w==0. {break;}
        let below=body.y+0.85-(light.y-delta.y);
        if below<=0. || below>=delta.y {continue;}
        let t=below/delta.y;
        let offset=light.xz-delta.xz*(1.-t)-body.xz;
        let axis=env.contact[2*i+1];
        let local=vec2f(dot(offset,axis.zx*vec2f(1.,-1.)),dot(offset,axis.xz));
        let d=abs(local)-vec2f(body.w,axis.w)*0.88;
        let width=0.12+0.35*t;
        visibility=min(visibility,0.24+0.76*smoothstep(-width,width,max(d.x,d.y)));
    }
    return visibility;
}
fn street_energy(bulb:LocalLight,dir:vec3f,d2:f32)->vec3f {
    let weight=bulb.direction.w;
    let cone=dot(-dir,bulb.direction.xyz);
    if bulb.position.w==5. {
        if d2>=196. {return vec3f(0.);}
        let cap=smoothstep(-0.55,-0.08,cone);
        let base=1.-0.72*smoothstep(0.96,0.999,cone);
        let shadow=park_visibility(bulb.position.xyz,dir*sqrt(d2));
        return vec3f(1.,0.70,0.36)*(1.-daylight(env.sun.y))*weight
            *cap*base*shadow*42.*(1.-smoothstep(64.,196.,d2));
    }
    if bulb.position.w==4. {
        return vec3f(1.,0.85,0.65)*weight*smoothstep(0.54,0.91,cone)*175.*(1.-smoothstep(121.,324.,d2));
    }
    return vec3f(1.,0.56,0.22)*(1.-daylight(env.sun.y))*weight
        *smoothstep(0.25,0.88,cone)*285.*(1.-smoothstep(180.,480.,d2));
}

fn sun_visibility(p:vec3f,n:vec3f,cover:bool)->f32 {
    if env.effects.x<0.5 || env.sun.y<=0. || env.sun.w<=0. {return 1.;}
    let distance=length(p-env.eye.xyz);
    let end=env.ranges.x;
    if distance>=end {return 1.;}
    let c=(env.light_vp*vec4f(p+n*0.036,1.)).xyz;
    // Also split by distance: looking along the sun vector projects remote
    // receivers into the middle of the near map at sunset.
    let edge=max(abs(c.x),abs(c.y));
    let blend=max(smoothstep(0.72,0.98,edge),smoothstep(56.,86.,distance));
    var near=1.;
    var far=1.;
    if blend<1. {
        let uv=c.xy*vec2f(0.5,-0.5)+0.5;
        let radius=select(select(1,2,env.effects.x>1.5),0,cover);
        var sum=0.;
        for(var i=-radius;i<=radius;i++){
            for(var j=-radius;j<=radius;j++){
                let offset=vec2f(f32(i),f32(j))/vec2f(textureDimensions(shadow_map));
                sum+=textureSampleCompareLevel(shadow_map,shadow_filter,uv+offset,c.z-0.0135/(end+180.));
            }
        }
        near=sum/f32((2*radius+1)*(2*radius+1));
    }
    if blend>0. {
        let texel=1./vec2f(textureDimensions(far_shadow));
        let bias=end*2.2*texel.x;
        let f=(env.far_vp*vec4f(p+n*bias*0.51,1.)).xyz;
        let uv=f.xy*vec2f(0.5,-0.5)+0.5;
        let z=f.z-bias*0.18/(end+180.);
        // Four bilinearly filtered comparisons on the coarse map.
        let o=texel*0.55;
        far=0.25*(textureSampleCompareLevel(far_shadow,shadow_filter,uv+o,z)
            +textureSampleCompareLevel(far_shadow,shadow_filter,uv-o,z)
            +textureSampleCompareLevel(far_shadow,shadow_filter,uv+vec2f(o.x,-o.y),z)
            +textureSampleCompareLevel(far_shadow,shadow_filter,uv+vec2f(-o.x,o.y),z));
    }
    return mix(mix(near,far,blend),1.,smoothstep(0.74*end,end,distance));
}
