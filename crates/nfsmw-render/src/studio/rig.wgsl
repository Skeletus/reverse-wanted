// World metres, car faces -Z. Both the camera and reflected rays intersect
// the same back wall, moving light cards and hanging fixtures.
struct Studio {
    vp: mat4x4f, inverse: mat4x4f,
    eye: vec4f, tint: vec4f, right: vec4f, viewport: vec4f, offsets: vec4f,
    // Atlas slice, column, row and eased reveal of the active card.
    panel: vec4f
}
@group(0) @binding(0) var<uniform> stage:Studio;
@group(0) @binding(1) var prints:texture_2d_array<f32>;
@group(0) @binding(2) var linear:sampler;

fn local(p:vec3f)->vec3f {
    let x=stage.right.xy;
    return vec3f(dot(p.xz,x), p.y, dot(p.xz,vec2f(-x.y,x.x)));
}
fn box_distance(p:vec2f,b:vec2f)->f32 {
    let d=abs(p)-b;
    return length(max(d,vec2f(0.)))+min(max(d.x,d.y),0.);
}
fn bent_frame(p:vec2f,c:vec2f,b:vec2f,tilt:vec2f)->f32 {
    let k=p-c;
    return abs(box_distance(vec2f(dot(k,tilt),dot(k,vec2f(-tilt.y,tilt.x))),b));
}
fn tube(dist:f32,width:f32,blur:f32)->vec3f {
    let c=stage.tint.rgb;
    let w=width+blur;
    let light=1.-smoothstep(w*0.7,w+0.009,dist);
    let halo=exp(-dist*20.)*0.46+exp(-dist*4.5)*0.043;
    return (c*8.+0.9)*light*(width/w) + c*halo;
}
fn print_ink(uv:vec2f,i:f32)->vec3f {
    let q=clamp(uv,vec2f(0.009),vec2f(0.991));
    return textureSampleLevel(prints,linear,q,i32(i),0.).rgb;
}
fn light_box()->bool {return stage.tint.w>=12. && stage.tint.w<=15.;}
fn white_room()->bool {return stage.tint.w>=10. && !light_box();}

fn spill()->vec3f {
    switch i32(stage.panel.x) {
        case 0: { return vec3f(1.,0.29,0.029); }
        case 1: { return vec3f(0.11,0.48,1.); }
        case 2: { return vec3f(1.,0.055,0.08); }
        default: { return vec3f(0.98,0.71,0.087); }
    }
}
fn card(uv:vec2f)->vec3f {
    let reveal=stage.panel.w;
    let layer=stage.panel.x;
    let bottom=stage.panel.z>0.;
    let corner=vec2f(0.05+0.451*stage.panel.y,select(0.24,0.70,bottom));
    let size=vec2f(0.449,select(0.33,0.17,bottom));
    let v=(uv-corner)/size;
    let edge=box_distance(v-vec2f(0.5,reveal*0.5),vec2f(0.5,reveal*0.5));
    let glow=spill()*exp(-max(0.,edge)*9.)*0.068*reveal;
    if edge>0. || reveal<0.001 {return glow;}
    // Reframe each tall paste-up to the motif in its centre. The poster
    // scrolls independently of the camera as the shutter slides open.
    let center=select(0.468,0.404,layer==2.);
    let scroll=sin(stage.eye.w*0.41+layer)*0.024+(1.-reveal)*0.084;
    let scan=fract(v.y*0.51+v.x*0.12-stage.eye.w*0.42);
    let shear=select(0.,0.016,scan<0.017);
    let print_uv=vec2f(0.018+v.x*0.96+shear,center+(v.y-0.5)*select(0.31,0.19,bottom)+scroll);
    let ink=print_ink(print_uv,layer);
    let paper=ink*1.16+spill()*(ink.r+ink.g+ink.b)*0.064;
    return paper*reveal+glow;
}

// Project the back wall into the menu framing for all rays. Mirror and coat
// rays then sample the same physical light box as the direct view of the room.
fn wall_card(p:vec2f)->vec3f {
    let x=stage.right.xy;
    let world=vec3f(p.x*x.x+3.7*x.y,p.y,p.x*x.y-3.7*x.x);
    let clip=stage.vp*vec4f(world,1.);
    let uv=clip.xy/clip.w*vec2f(0.5,-0.5)+0.5;
    if stage.panel.z>0. {return vec3f(0.);}
    return card(uv);
}

fn segment(p:vec2f,a:vec2f,b:vec2f,blur:f32)->vec3f {
    let ab=b-a;
    let f=clamp(dot(p-a,ab)/dot(ab,ab),0.,1.);
    let distance=length(p-a-ab*f);
    let tip=0.11/length(ab);
    let lamp=length(p-a-ab*clamp(f,tip,1.-tip));
    let sleeve=1.-smoothstep(0.037,0.047+blur,distance);
    let collar=1.-smoothstep(0.009,0.012+blur,abs(min(f,1.-f)*length(ab)-0.076));
    return tube(lamp,0.021,blur)+sleeve*vec3f(0.032,0.035,0.042)*(1.+collar*8.);
}
fn truss(p:vec2f,blur:f32)->vec3f {
    let a=vec2f(-3.95,0.045);
    let b=vec2f(-2.36,2.65);
    let c=vec2f(2.88,1.68);
    let d=vec2f(3.92,0.03);
    let e=vec2f(2.04,2.81);
    let f=vec2f(1.66,0.03);
    return segment(p,a,b,blur)+segment(p,b,c,blur)+segment(p,c,d,blur)
        +segment(p,e,f,blur)+segment(p,e,vec2f(5.9,0.44),blur)
        +segment(p,vec2f(-5.9,0.16),vec2f(-2.05,1.98),blur);
}

fn artwork(q:vec2f, side:f32, i:f32, tilt:f32, width:f32, height:f32)->vec3f {
    let time=stage.eye.w;
    let t=stage.right.z;
    let x=q.x*side+(q.y-1.8)*tilt;
    let edge=abs(x)-width*t;
    let sweep=0.5+0.5*sin(time*0.52);
    let uv=vec2f(0.5+(x*side)/(width*2.05),1.-q.y/height);
    let diagonal=q.y-0.84*x;
    let streak=fract(diagonal*0.35+time*0.13);
    let slice=select(0.,0.048,streak<0.07);
    let ink=print_ink(uv*vec2f(0.94,0.82)+vec2f(0.03+slice,0.026*sweep),i);
    let stripe=1.-smoothstep(0.,0.007,abs(streak-0.066));
    let mask=(1.-smoothstep(0.,0.012,edge))*smoothstep(0.,0.045,t);
    let trim=1.-smoothstep(0.015,0.027,abs(edge-0.065));
    let rim=exp(-abs(edge)*4.)*0.042+0.27*trim;
    let paper=ink*(0.93+0.13*sweep)+stripe*stage.tint.rgb*0.55;
    return (paper*mask+stage.tint.rgb*rim*t)*smoothstep(-0.05,0.,q.y);
}
fn backlight(p:vec2f,blur:f32)->vec3f {
    let rig=stage.tint.w;
    let t=stage.eye.w;
    let beat=0.86+0.14*cos(t*2.1-p.x*0.9);
    var led=vec3f(0.);
    if rig==0. {
        let a=bent_frame(p,vec2f(1.7,0.84),vec2f(3.7,1.6),vec2f(0.92,-0.392));
        let b=bent_frame(p,vec2f(-5.51,0.44),vec2f(1.75,1.54),vec2f(0.946,0.323));
        let c=bent_frame(p,vec2f(5.7,0.31),vec2f(1.62,1.32),vec2f(0.962,0.274));
        led=tube(min(min(a,b),c),0.022,blur);
    } else if rig==1. {
        let radius=length(p-vec2f(-1.55,0.));
        let line=clamp(round((radius-5.01)/0.186),0.,5.);
        let d=abs(radius-(5.01+line*0.186));
        led=tube(d,0.057,blur)*(0.81+0.19*cos(line*0.72-t*3.2));
        led+=stage.tint.rgb*exp(-d*1.9)*0.38;
    } else if rig==2. {
        let v=abs(p.x)-0.86*abs(p.y-1.79);
        let d=abs(v-2.36);
        led=tube(min(d,abs(d-0.31)),0.095,blur);
        led+=vec3f(1.6,0.09,0.14)*(1.-smoothstep(1.65,1.92,v));
    } else if rig==3. {
        let x=p.x-p.y*0.65;
        let f=clamp(round((x+4.8)/0.52),0.,4.);
        let d=min(abs(x+4.8-f*0.52),abs(x-2.7));
        led=tube(d,0.051,blur)*(0.68+0.32*cos(f*0.9-t*3.));
    } else if rig==4. {
        return artwork(p+vec2f(3.99,0.),1.,0.,0.09,1.58,4.19);
    } else if rig==6. {
        return artwork(p+vec2f(3.15,0.),1.,1.,-0.51,1.9,3.18);
    } else if rig==7. {
        return artwork(p-vec2f(3.15,0.),-1.,1.,-0.51,1.9,3.5);
    } else if rig==8. {
        return artwork(p-vec2f(1.67,0.),1.,2.,-0.39,1.72,4.02);
    } else if rig==9. {
        return artwork(p-vec2f(3.63,0.),1.,3.,0.52,1.66,3.28);
    } else if light_box() {
        return wall_card(p);
    } else if white_room() {
        return truss(p,blur);
    }
    return led*beat;
}

// Radiance returned from emissive geometry. Blur is a projected footprint
// in metres, so rougher materials broaden the same lights they see directly.
fn room_light(position:vec3f,direction:vec3f,blur:f32,specular:bool)->vec3f {
    let p=local(position);
    let d=local(direction);
    let rig=stage.tint.w;
    let tint=stage.tint.rgb;
    let time=stage.eye.w;
    var light=vec3f(0.0015,0.002,0.006);
    if d.z< -0.005 {
        let wall=p.xy+d.xy*((p.z+3.7)/-d.z);
        if wall.y>=-0.02 {
            light+=backlight(wall,blur);
            let x=wall.x*0.28;
            let haze=select(0.012,0.032,rig>0. && !white_room());
            light+=tint*haze*(0.39+exp(-x*x))*exp(-abs(wall.y)*0.53);
            if light_box() {
                light+=vec3f(0.025,0.004,0.061)*exp(-abs(wall.y)*0.57);
                let spill_x=wall.x+2.45-stage.panel.y*4.9;
                light+=spill()*(0.052*stage.panel.w)*exp(-0.1*spill_x*spill_x-abs(wall.y)*0.72);
            }
        }
    }
    if d.y>0.001 {
        let roof=p.xz+d.xz*((2.89-p.y)/d.y);
        let frame=abs(box_distance(roof,vec2f(3.26,2.35)));
        if rig==0. || rig==3. { light+=tube(frame,0.069,blur); }
        if white_room() {
            let tilted=bent_frame(roof,vec2f(0.),vec2f(2.98,2.01),vec2f(0.844,0.537));
            light+=tube(tilted,0.092,blur);
        }
    }
    if specular {
        // A moving softbox and strip lights behind the camera define the
        // beltline and carry the backlight around to the near shoulder.
        let a=abs(d.y-0.38-0.12*d.x-0.085*sin(time*0.81));
        let b=abs(d.y-0.71+0.23*d.x);
        let near=0.5+0.5*smoothstep(-0.55,0.,d.z);
        light+=near*(vec3f(0.46,0.53,0.81)*exp(-a*10.)+
            mix(vec3f(1.),tint,0.38)*4.1*(1.-smoothstep(0.017,0.044+blur,a))+
            tint*2.6*(1.-smoothstep(0.026,0.082+blur,b)));
        light+=vec3f(0.14,0.16,0.21)*max(0.,d.y);
        let ribbon=abs(d.y-0.076+0.034*sin(time*0.6+p.z*0.41));
        light+=mix(vec3f(1.),tint,0.38)*1.16*exp(-ribbon*24.);
        let kick=abs(d.y+0.17);
        light+=tint*1.35*(1.-smoothstep(0.01,0.04+blur,kick));
    }
    return light;
}
