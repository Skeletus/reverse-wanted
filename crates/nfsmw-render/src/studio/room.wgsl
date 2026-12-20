@group(1) @binding(0) var car:texture_2d<f32>;
@group(1) @binding(1) var mirror:texture_2d<f32>;

@vertex fn screen(@builtin(vertex_index) id:u32)->@builtin(position) vec4f {
    let p=vec2f(f32(id&1u),f32(id>>1u))*4.-1.;
    return vec4f(p,0.,1.);
}
@fragment fn black()->@location(0) vec4f {return vec4f(0.,0.,0.,1.);}

fn floor_color(origin:vec3f,ray:vec3f,uv:vec2f)->vec3f {
    let p=origin+ray*(origin.y/max(0.001,-ray.y));
    let d=length(p.xz);
    let rig=stage.tint.w;
    let tint=stage.tint.rgb;
    let pos=local(p);
    let grain=hash(floor(p.xz*412.));
    let ripple=noise(p.xz*vec2f(6.,14.))*0.45+noise(p.xz*56.)*0.33+grain*0.22;
    let slope=(ripple-0.5)*select(0.022,0.004,white_room());
    let n=normalize(vec3f(slope,1.,slope*0.7));
    let reflected=reflect(ray,n);
    let hit=room_light(p,reflected,select(0.042,0.012,white_room()),false);
    let glow=0.012+0.068*exp(-abs(pos.z)*0.9);
    var ground=mix(vec3f(0.064,0.071,0.1),tint,0.43)*glow;
    let k=smoothstep(0.,0.52,-ray.y);
    ground+=min(hit,vec3f(2.8))*mix(0.26,0.038,k)*(0.67+0.55*ripple);
    if white_room() {
        let a=segment(pos.xz,vec2f(-4.03,-0.55),vec2f(-1.25,1.93),0.003);
        let b=segment(pos.xz,vec2f(1.87,1.89),vec2f(3.72,-1.55),0.003);
        let c=segment(pos.xz,vec2f(-0.48,2.67),vec2f(2.81,3.24),0.003);
        ground+=a+b+c;
    }
    if light_box() {
        let panel_x=pos.x+2.45-stage.panel.y*4.9;
        let plume=exp(-0.13*panel_x*panel_x-abs(pos.z)*0.43)*stage.panel.w;
        ground+=mix(vec3f(0.028,0.008,0.064),spill()*0.32,plume)*(0.46+0.64*ripple);
    }
    if rig==0. || rig==3. {
        let lights=abs(box_distance(pos.xz,vec2f(3.67,2.1)));
        let strip=abs(box_distance(vec2f(abs(pos.x)-4.6,pos.z-0.66),vec2f(0.86,1.1)));
        let dist=min(lights,strip);
        // Surface-mounted tubes, dark joints and their spill on the wet slab.
        ground+=tube(dist,0.024,0.001)*smoothstep(0.015,0.05,abs(fract(pos.x*0.34+pos.z*0.32)-0.5));
        ground+=tint*0.13*exp(-dist*2.2)*ripple;
    }
    if rig==5. {
        let art=artwork(vec2f(pos.x+1.96,1.6-pos.z),1.,1.,-0.33,2.22,5.94);
        let corner=smoothstep(-4.27,-4.24,pos.x+pos.z);
        ground+=art*corner;
    }
    if stage.viewport.w>0. {
        let foot=box_distance(p.xz,vec2f(0.87,2.08));
        let tires=length((abs(p.xz)-vec2f(0.85,1.36))*vec2f(1.2,0.94));
        let puddle=uv+vec2f(slope*0.26,slope*0.83);
        let defocus=vec2f(0.,0.003+0.005*max(0.,foot))*select(1.,0.35,white_room());
        let image=textureSampleLevel(mirror,linear,puddle,0.)*0.5+
            0.25*(textureSampleLevel(mirror,linear,puddle-defocus,0.)+
                  textureSampleLevel(mirror,linear,puddle+defocus,0.));
        let reflectance=select(0.14+0.12*ripple,0.54+0.12*ripple,white_room());
        ground=ground*(1.-image.a)+image.rgb*reflectance*(1.-0.82*k);
        ground*=0.096+0.904*smoothstep(-0.08,0.69,foot);
        ground*=0.12+0.88*smoothstep(0.055,0.35,tires);
    }
    return ground*(0.85+0.21*grain)*(1.-smoothstep(6.,17.,d));
}

// Estimate the local edge tangent in compressed luminance. The alpha term
// also detects black tires and trim against the transparent clear color.
fn edge_weight(rgba:vec4f)->f32 {
    let y=dot(rgba.rgb,vec3f(0.21,0.72,0.07));
    return sqrt(y/(1.+y))+0.3*rgba.a;
}
fn resolve_vehicle(pixel:vec2i,uv:vec2f,texel:vec2f)->vec4f {
    let center=textureLoad(car,pixel,0);
    let a=textureLoad(car,pixel+vec2i(1,0),0);
    let b=textureLoad(car,pixel-vec2i(1,0),0);
    let c=textureLoad(car,pixel+vec2i(0,1),0);
    let d=textureLoad(car,pixel-vec2i(0,1),0);
    let lum=vec4f(edge_weight(a),edge_weight(b),edge_weight(c),edge_weight(d));
    let delta=abs(lum-edge_weight(center));
    let peak=max(max(delta.x,delta.y),max(delta.z,delta.w));
    if peak<0.064 {return center;}
    let tangent=vec2f(lum.z-lum.w,lum.y-lum.x);
    let span=tangent*texel/(max(abs(tangent.x),abs(tangent.y))+0.035);
    let lo=textureSampleLevel(car,linear,uv-span*1.25,0.);
    let hi=textureSampleLevel(car,linear,uv+span*1.25,0.);
    let local_average=0.25*(a+b+c+d);
    let aligned=0.5*(lo+hi);
    let error=abs(edge_weight(aligned)-edge_weight(center));
    let filtered=mix(aligned,local_average,smoothstep(0.2,0.63,error/peak));
    return mix(center,filtered,0.5*smoothstep(0.064,0.28,peak));
}
@fragment fn compose(@builtin(position) pos:vec4f)->@location(0) vec4f {
    let uv=pos.xy/stage.viewport.xy;
    let world=stage.inverse*vec4f(uv*vec2f(2.,-2.)+vec2f(-1.,1.),0.82,1.);
    let eye=stage.eye.xyz;
    let ray=normalize(world.xyz/world.w-eye);
    let back=room_light(eye,ray,0.,false);
    var radiance=back;
    if ray.y<0. {
        let at_floor=local(eye+ray*(eye.y/max(0.001,-ray.y)));
        if at_floor.z> -3.7 || stage.tint.w==5. {radiance=floor_color(eye,ray,uv);}
    }
    if light_box() && stage.panel.z>0. {
        radiance+=card(uv);
    }
    let pixel=vec2i(pos.xy);
    let texel=1./stage.viewport.xy;
    let aa=resolve_vehicle(pixel,uv,texel);
    var c=aa.rgb+radiance*(1.-aa.a);
    // A compact, contiguous bilinear kernel keeps thin roof highlights from
    // scattering into detached dashes as the camera orbits the glass.
    var glow=vec3f(0.);
    for(var i=0;i<9;i++){
        let offset=vec2f(f32(i%3)-1.,f32(i/3)-1.);
        let tap=textureSampleLevel(car,linear,uv+offset*texel*1.47,0.);
        let weight=1.-0.21*dot(offset,offset);
        glow+=clamp(tap.rgb-1.,vec3f(0.),vec3f(5.))*weight;
    }
    let falloff=1.-0.69*dot(uv-0.5,uv-0.5);
    c=(c+0.029*glow)*falloff;
    let mapped=(c*(2.51*c+0.03))/(c*(2.43*c+0.59)+0.14);
    let dither=(hash(pos.xy)-0.5)*0.001;
    return vec4f(saturate(mapped+dither)*stage.viewport.z*stage.right.w,1.);
}
