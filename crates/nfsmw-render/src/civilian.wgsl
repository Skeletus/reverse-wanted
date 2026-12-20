// The 32-bit mask describes a conservative set of beams per 6 m cell.
// Each receiver performs the exact pitch/roll-aware light-volume test.
fn traffic_mask(p:vec3f)->u32 {
    if env.traffic.info.x==0u { return 0u; }
    let coord=(p.xz-env.eye.xz)*(1./6.)+16.;
    if any(coord<vec2f(0.)) || any(coord>=vec2f(32.)) { return 0u; }
    let tile=vec2u(coord);
    let i=tile.x+32u*tile.y;
    return env.traffic.cells[i>>2u][i & 3u];
}

// Filter visibility rather than depths at wall ends. A small receiver bias
// keeps the illuminated side of the facade out of its own shadow.
fn bank_visibility(slot:f32, offset:vec2f)->f32 {
    if slot==0. || dot(offset,offset)<0.01 {return 1.;}
    let t=offset.y/(abs(offset.x)+abs(offset.y));
    let bin=select(4.+t,2.-t,offset.x<0.)*16.;
    let i=u32(floor(bin)) & 63u;
    let j=(i+1u) & 63u;
    let row=(u32(slot)-1u)*16u;
    let a=env.traffic.shadows[row+(i>>2u)][i&3u];
    let b=env.traffic.shadows[row+(j>>2u)][j&3u];
    let range=length(offset);
    let bias=0.10+range*0.035;
    let shadow=smoothstep(vec2f(bias),vec2f(bias+0.58),vec2f(range)-vec2f(a,b));
    return 1.-mix(shadow.x,shadow.y,fract(bin));
}

fn traffic_irradiance(b:TrafficBeam, delta:vec3f, d2:f32)->vec3f {
    let range2=b.origin.w*b.origin.w;
    if d2>=range2 || d2<0.0001 { return vec3f(0.); }
    let along=dot(delta,b.axis.xyz);
    // Suppress close self-reflections from trim in front of a recessed
    // lens, and let the outermost grid cells fade out at their boundary.
    let offset=abs(delta.xz+b.origin.xz-env.eye.xz);
    let edge=(1.-smoothstep(0.40*range2,range2,d2))*smoothstep(0.025,0.29,d2)
        *(1.-smoothstep(84.,95.,max(offset.x,offset.y)));
    if b.axis.w<0. {
        let dir=delta*inverseSqrt(d2);
        let facing=dot(dir,b.axis.xyz);
        var profile=0.;
        if b.axis.w== -1. {
            // Wrap-around bar with stronger fore/aft optics, soft side spill
            // and shielding below the roof. All axes follow the chassis.
            let vertical=dot(dir,cross(b.right.xyz,b.axis.xyz));
            let horizon=1.-smoothstep(0.23,0.91,abs(vertical));
            profile=(0.11+0.89*horizon)*(0.69+0.31*facing*facing);
        } else {
            // Concealed banks face out through their respective windows.
            // Aircraft pylons have a wider downward distribution.
            let edgeCos=select(0.02,-0.48,b.axis.w== -3.);
            profile=smoothstep(edgeCos,0.78,facing);
        }
        if profile<=0. {return vec3f(0.);}
        let visibility=bank_visibility(b.flux.w,delta.xz);
        return b.flux.rgb*(profile*edge*visibility/(5.5+d2));
    }
    if b.axis.w<0.5 {
        // Small, diffuse spill from rear and indicator lenses.
        let cone=smoothstep(-0.025,0.83,along*inverseSqrt(d2));
        return b.flux.rgb*(0.24*cone*edge/(1.65+d2));
    }
    if along<=0.025 { return vec3f(0.); }
    let up=cross(b.right.xyz,b.axis.xyz);
    let uv=vec2f(dot(delta,b.right.xyz),dot(delta,up))/(along+0.36);
    // Dipped beam for right-hand traffic: a flat near-side cutoff with
    // a small lift on the shoulder. The broad flood fades below the hotspot.
    let cutoff=-0.021+0.045*smoothstep(0.015,0.23,uv.x);
    let visor=1.-smoothstep(cutoff-0.038,cutoff+0.036,uv.y);
    let wide=1.-smoothstep(0.28,0.54,abs(uv.x));
    let spill=smoothstep(-0.32,-0.105,uv.y)*wide;
    let q=(uv-vec2f(0.022,-0.055))*vec2f(5.4,15.5);
    let core=exp2(-dot(q,q)*1.33);
    let response=spill*(0.24+0.76*core)*visor;
    return b.flux.rgb*(128.*response*edge/(5.+d2));
}
