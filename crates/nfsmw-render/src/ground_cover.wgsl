@group(0) @binding(0) var<uniform> env:Lighting;
@group(0) @binding(1) var shadow_map:texture_depth_2d;
@group(0) @binding(2) var shadow_filter:sampler_comparison;
@group(0) @binding(10) var far_shadow:texture_depth_2d;
@group(1) @binding(0) var atlas:texture_2d<f32>;
@group(1) @binding(1) var atlas_sampler:sampler;

struct Input {
    @location(0) root:vec4f, @location(1) normal:vec4f, @location(2) width_bend:vec4f,
    @location(3) point:vec3f, @location(4) local_n:vec3f, @location(5) uv:vec2f,
    @location(6) part:f32, @location(7) tone:f32, @location(8) mask:f32
}
struct Plant {
    @builtin(position) clip:vec4f,
    @location(0) world:vec3f, @location(1) normal:vec3f,
    @location(2) color:vec3f, @location(3) uv:vec2f, @location(4) @interpolate(flat) part:f32,
    @location(5) @interpolate(flat) mask:f32
}
fn form(v:Input)->Plant {
    var o:Plant;
    let p=v.root.xyz;
    let seed=fract(v.normal.w);
    let family=floor(v.normal.w);
    let grass=v.part==0.;
    let flower=family>=2. && v.part==2. && v.tone>0.78;
    let time=env.wind.w;
    let a=seed*6.283185;
    let f=vec3f(cos(a),0.,sin(a));
    let up=normalize(v.normal.xyz);
    let side=normalize(cross(f,up));
    let along=cross(up,side);
    let h=v.point.y;
    let basis=mat3x3f(along,up,side);
    let wind=sin(dot(p.xz,vec2f(0.79,0.39))+1.75*time)+0.38*sin(time*3.4+1.6*p.z+a);
    let gust=vec3f(0.22,0.,0.089)*env.weather.x*wind;
    let pressure=v.width_bend.zw;
    let press=vec3f(pressure.x,-0.83*length(pressure),pressure.y);
    let height=v.root.w;
    let scale=vec3f(v.width_bend.x,height,v.width_bend.y);
    var local=basis*(v.point*scale);
    var normal=basis*v.local_n;
    o.uv=v.uv;
    o.mask=v.mask;
    o.part=select(v.part,4.,flower);
    if grass {
        let rise=normalize(up+vec3f(0.,2.,0.));
        local+=(rise-up)*height*h-up*0.012;
        local+=(gust+press)*height*h*h;
        let dry=0.49+0.19*sin(p.x*0.51+p.z*0.34)+0.16*sin(p.z*0.92)+0.39*(seed-0.5);
        let straw=smoothstep(0.36,0.95,dry+0.14*(v.tone-0.4));
        let green=mix(vec3f(0.039,0.071,0.021),vec3f(0.113,0.141,0.052),v.tone);
        let light=mix(green,vec3f(0.25,0.177,0.076),straw);
        o.color=light*(0.28+0.99*h)*(0.75+0.55*seed);
    } else {
        // Keep the root and base width fixed while individual sides of the
        // crown grow towards the light. Mirror and rotate before fitting
        // to the footprint, so random yaw cannot widen a narrow planting.
        let mirror=select(1.,-1.,fract(seed*13.71)<0.5);
        let shape=v.point*vec3f(1.,1.,mirror);
        let bias=dot(shape.xz,vec2f(fract(7.21*seed),fract(4.87*seed))-0.5);
        let growth=vec3f(0.93+0.19*bias,0.92-0.22*bias,0.93+0.19*bias);
        // A moving prop may be tilted. Its length still follows its own
        // up direction, whereas a static thicket uses the world footprint.
        let tilted=abs(up.y)<0.999;
        let reflected=v.local_n*vec3f(1.,1.,mirror);
        let inv=1./max(vec3f(0.12),scale);
        local=select((basis*(shape*growth))*scale,basis*(shape*growth*scale),tilted);
        normal=normalize(select((basis*reflected)*inv,basis*(reflected*inv),tilted));
        let flutter=sin(dot(p+local,vec3f(4.1,6.2,3.1))+3.4*time);
        local+=(gust*0.37+normal*flutter*0.013*env.weather.x+press*0.37)*min(1.4,height)*h*h;
        if v.part==3. {
            let tile=fract(v.tone*5.83 + seed*2.71);
            o.uv.x*=select(1.,-1.,tile<0.5);
            o.uv.y=v.uv.y*0.5+select(0.,0.5,fract(tile*2.)<0.5);
        }
        let rim=clamp(dot(shape.xz,shape.xz)*3.45+h*0.57,0.,1.);
        let tips=clamp(h*0.28+v.tone*0.49+rim*0.33,0.,1.);
        let warm=0.68*fract(2.37*seed)+0.32*v.tone;
        let sunleaf=mix(vec3f(0.087,0.142,0.071),vec3f(0.167,0.173,0.052),warm);
        var leaf=mix(vec3f(0.029,0.055,0.032),sunleaf,tips*tips);
        if family==1. {leaf=mix(leaf,vec3f(0.206,0.061,0.024),tips);}
        if flower {
            leaf=select(vec3f(0.43,0.28,0.042),vec3f(0.239,0.095,0.211),family==3.);
        }
        let color=select(leaf,vec3f(0.078,0.049,0.025),v.part==1.);
        o.color=color*(0.51+0.32*h+0.27*rim)*(0.82+0.33*seed);
    }
    o.normal=normalize(normal);
    o.world=p+local;
    return o;
}

@vertex fn main_view(v:Input)->Plant {
    var o=form(v);
    o.clip=env.vp*vec4f(o.world-env.eye.xyz,1.);
    return o;
}
@vertex fn depth(v:Input)->Plant {
    var o=form(v);
    o.clip=env.light_vp*vec4f(o.world,1.);
    return o;
}
fn surface(v:Plant)->vec4f {
    if !lod_visible(v.clip.xy,v.mask) {discard;}
    if v.part<1.5 {return vec4f(0.5,0.5,0.5,1.);}
    if v.part>3.5 {
        // Five small lobes at the end of a shoot on the flowering cultivars.
        let uv=vec2f(v.uv.x,(v.uv.y-0.32)*2.38);
        let radius=length(uv);
        let edge=0.56+0.13*cos(5.*atan2(uv.y,uv.x+0.00001));
        if radius>edge {discard;}
        return vec4f(0.5+uv*0.39,0.26+radius+0.45*(1.-smoothstep(0.,0.14,radius)),1.);
    }
    let cluster=v.part>2.5;
    let uv=vec2f(select(0.25,0.75,cluster)+v.uv.x*0.248,0.002+v.uv.y*0.996);
    let detail=textureSampleBias(atlas,atlas_sampler,uv,-0.35);
    if detail.a<select(0.45,0.32,cluster) {discard;}
    return vec4f(detail.rgb/detail.a,detail.a);
}
@fragment fn mask(v:Plant){
    _=surface(v);
}
struct Out { @location(0) radiance:vec4f, @location(1) surface:vec4f }
@fragment fn shade(v:Plant)->Out {
    let detail=surface(v);
    let view=normalize(env.eye.xyz-v.world);
    let across=normalize(cross(v.normal,select(vec3f(0.,1.,0.),vec3f(1.,0.,0.),abs(v.normal.y)>0.93)));
    let slopes=detail.xy-0.5;
    let n=normalize(v.normal+across*slopes.x+cross(across,v.normal)*slopes.y);
    let sun=env.sun.xyz;
    let vis=sun_visibility(v.world,n,true);
    let nl=dot(n,sun);
    let day=daylight(sun.y);
    let direct=sun_color(sun.y)*env.sun.w*vis*smoothstep(0.,0.32,sun.y)*scenery_gain(env.grading,false);
    let transmission=(0.28*max(0.,-nl)+0.38*pow(max(0.,-dot(view,sun)),4.))*vec3f(1.,0.84,0.38);
    let sky=mix(vec3f(0.11,0.14,0.22),vec3f(0.62,0.68,0.79),day)*env.control.x*(0.69+0.31*n.y);

    let ridge=select(1.-smoothstep(0.,0.18,abs(v.uv.x)),0.,v.part>2.5);
    var albedo=v.color*mix(0.29,1.84,detail.b)*(1.+0.18*ridge);
    if v.part>1.5 && v.part<3.5 {albedo=autumn_leaf(albedo,env.grading);}
    let rough=select(0.8,0.68-0.24*detail.b,v.part>1.5);
    let nh=max(0.,dot(n,normalize(sun+view)));
    let a=rough*rough*rough*rough;
    let den=1.+(a-1.)*nh*nh;
    let spec=0.04*a/(4.*den*den)*max(0.,nl);
    var color=albedo*sky+direct*(albedo*(1.4*max(0.,nl)+transmission)+spec);
    for(var i=0u;i<u32(env.effects.z);i++){
        let light=env.lamps[i];
        let delta=light.position.xyz-v.world;
        let l=normalize(delta);
        let beam=smoothstep(0.65,0.99,dot(-l,light.direction.xyz));
        let tint=select(vec3f(1.,0.9,0.71),vec3f(1.,0.03,0.01),light.position.w==2.);
        color+=albedo*tint*max(0.,dot(n,l))*beam*48./(10.+dot(delta,delta));
    }
    let cells=street_mask(v.world);
    for(var word=0u;word<u32(env.ranges.y);word++){
        var bits=cells[word];
        while bits!=0u {
            let bulb=env.streets[word*32u+firstTrailingBit(bits)];
            bits &= bits-1u;
            let delta=bulb.position.xyz-v.world;
            let d2=max(0.01,dot(delta,delta));
            let l=delta*inverseSqrt(d2);
            color+=albedo*street_energy(bulb,l,d2)*max(0.,dot(n,l))/(10.+d2);
        }
    }
    var mask=traffic_mask(v.world);
    while mask!=0u {
        let b=env.traffic.lights[firstTrailingBit(mask)];
        mask=mask & (mask-1u);
        let delta=v.world-b.origin.xyz;
        let d2=dot(delta,delta);
        let light=traffic_irradiance(b,delta,d2);
        let cosine=dot(n,-delta)*inverseSqrt(max(0.01,d2));
        color+=light*albedo*(max(0.,cosine)+0.22*max(0.,-cosine));
    }
    return Out(vec4f(color,1.),vec4f(n,0.));
}
