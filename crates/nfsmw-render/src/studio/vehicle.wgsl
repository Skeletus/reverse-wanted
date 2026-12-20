struct VertexOut {
    @builtin(position) clip:vec4f,
    @location(0) world:vec3f,
    @location(1) normal:vec3f,
    @location(2) uv:vec2f,
    @location(3) color:vec4f,
    @location(4) sign_y:f32,
}
@vertex fn vertex(@location(0) p:vec3f,@location(1) n:vec3f,@location(2) uv:vec2f,
    @location(3) tint:vec4f,@builtin(instance_index) id:u32)->VertexOut {
    let y=stage.offsets.x-select(stage.offsets.y,0.,(id&1u)!=0u);
    let world=p+vec3f(0.,y,0.);
    let sign_y=select(1.,-1.,id>=2u);
    let clip=stage.vp*vec4f(world.x,world.y*sign_y,world.z,1.);
    return VertexOut(clip,world,n,uv,tint,sign_y);
}

@fragment fn finish(v:VertexOut)->@location(0) vec4f {
    let tex=textureSample(color_texture,color_sampler,v.uv);
    let base=tex*material.tint*v.color;
    let p=material.params;
    let view=normalize(stage.eye.xyz*vec3f(1.,v.sign_y,1.)-v.world);
    let face=cross(dpdy(v.world),dpdx(v.world));
    var n=normalize(select(face,v.normal,dot(v.normal,v.normal)>0.0001));
    n=select(-n,n,dot(n,view)>=0.);
    let nv=max(0.015,dot(n,view));
    let dx=dpdx(n);
    let dy=dpdy(n);
    let variance=min(0.038,max(dot(dx,dx),dot(dy,dy))*0.095);
    if base.a<0.025 {discard;}
    let glass=p.w==2. || p.w==15.;
    var pigment=base.rgb;
    var metal=p.x;
    var rough=p.y;
    if p.w==1. {
        let peak=max(max(pigment.r,pigment.g),pigment.b);
        let chroma=(peak-min(min(pigment.r,pigment.g),pigment.b))/max(peak,0.001);
        let dye=smoothstep(0.18,0.85,chroma);
        metal=mix(p.x,0.32,dye);
        rough=mix(p.y,0.31,dye);
        pigment*=mix(0.76,0.39,dye);
    } else if glass {
        pigment=vec3f(0.004,0.007,0.014);
    } else if p.w==10. {
        pigment=clamp(pigment*0.38,vec3f(0.008),vec3f(0.043));
    } else if p.w==13. {
        pigment=mix(vec3f(0.09),vec3f(0.86,0.89,0.93),sqrt(saturate(pigment)));
    } else if p.w==11. || p.w==12. || p.w==14. {
        pigment*=select(0.42,0.05,p.w==14.);
    }
    let r=sqrt(rough*rough+variance);
    let rc=sqrt(0.012+variance);
    let f0=mix(vec3f(0.04),pigment,metal);
    let m=Finish(pigment*(1.-metal)/3.14159,f0,r,p.z,rc,0.04);
    var accent=stage.tint.rgb;
    var side=select(-1.,1.,stage.tint.w==7. || stage.tint.w>=8.);
    if light_box() {
        accent=mix(accent,spill(),stage.panel.w*0.78);
        side=stage.panel.y*2.-1.;
    }
    let right=vec3f(stage.right.x,0.,stage.right.y);
    let forward=cross(right,vec3f(0.,1.,0.));
    let key=normalize(forward*0.72-right*0.64*side+vec3f(0.,1.,0.));
    let rim=normalize(-forward+right*0.74*side+vec3f(0.,0.37,0.));
    let fill=mix(vec3f(0.84,0.92,1.),accent,0.13);
    let direct=layered_brdf(m,n,view,key,0.41)*fill*1.48+
        layered_brdf(m,n,view,rim,0.36)*accent*4.1;
    let reflection=reflect(-view,n);
    let radiance=room_light(v.world,reflection,rc*0.18,true);
    let broad=mix(radiance,vec3f(0.075,0.102,0.14)+accent*0.055,smoothstep(0.1,0.58,r));
    let coat=p.z*integrated_ggx(vec3f(0.04),rc,nv).x;
    let flake=integrated_ggx(f0,r,nv);
    let hemi=mix(vec3f(0.07,0.074,0.095),fill*0.44,0.5+n.y*0.5);
    let diffuse=pigment*(1.-metal)*hemi*(1.-flake);
    let rolloff=0.34+0.66*smoothstep(-0.72,0.94,n.y);
    var color=(direct+(diffuse+broad*flake)*(1.-coat))*rolloff+radiance*coat;
    if white_room() {
        color*=1.24;
    }
    var alpha=base.a;
    if glass {
        let f=fresnel(vec3f(0.042),nv).x;
        let absorption=select(0.83,0.08,p.w==15.);
        alpha=1.-(1.-f)*pow(1.-absorption,1./max(0.5,nv));
        var shine=(direct+radiance*f)/alpha;
        if white_room() {
            // A scrim on the side softbox leaves the pilasters and roll cage
            // legible as the camera approaches the specular angle.
            shine=shine/(1.+2.7*shine);
        }
        color=pigment+shine;
    }
    if p.w==6. {color+=vec3f(0.69,0.88,1.1)*projector_flux(tex,v.uv)*1.7;}
    if p.w==7. {
        let red=smoothstep(0.015,0.26,tex.r-max(tex.g,tex.b));
        color+=vec3f(1.,0.022,0.004)*red*(0.21+tex.r*2.8);
    }
    let ao=0.27+0.73*smoothstep(0.,0.34,v.world.y);
    return vec4f(color*ao,alpha);
}
