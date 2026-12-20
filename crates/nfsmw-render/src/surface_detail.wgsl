
// Extra layers use the same texture arrays and anisotropic sampler as the
// facade library. The last channel of city_orm stores relief in these layers.
fn fitted_trunk()->bool {
    return material.params.w==18. && material.details.y<0.;
}
fn surface_layer()->i32 {
    if material.details.y>=0. || textureNumLayers(city_color)<32u {return 0;}
    return i32(-material.details.y/8.);
}

fn unit_axis(p:vec3f)->vec3f{
    return p*inverseSqrt(max(1e-15,dot(p,p)));
}

struct WoodGrain {
    rgb:vec3f, slope:vec3f, orm:vec3f,
}
fn root_grain(pos:vec3f,dx:vec3f,dy:vec3f,x:vec3f,slot:i32)->WoodGrain {
    let uv=vec2f(dot(pos,x),-pos.y)*0.79;
    let du=vec2f(dot(dx,x),-dx.y)*0.79;
    let dv=vec2f(dot(dy,x),-dy.y)*0.79;
    let rgb=textureSampleGrad(city_color,color_sampler,uv,slot,du,dv).rgb;
    let g=textureSampleGrad(city_normal,color_sampler,uv,slot,du,dv).rg*2.-1.;
    let orm=textureSampleGrad(city_orm,color_sampler,uv,slot,du,dv).rgb;
    return WoodGrain(rgb,x*g.x+vec3f(0.,g.y,0.),orm);
}

// Reconstruct the frame from UV gradients. This follows forked branches
// and the backs of the root flares, avoiding axis projection seams.
fn fitted_wood(v:Output,n:vec3f,view:vec3f,dist:f32,slot:i32)->CitySample {
    let du=dpdx(v.uv);
    let dv=dpdy(v.uv);
    let dx=dpdx(v.world);
    let dy=dpdy(v.world);
    let a=cross(dy,n);
    let b=cross(n,dx);
    let signUV=sign(dot(dx,a));
    let t=unit_axis(a*du.x+b*dv.x)*signUV;
    let up=unit_axis(a*du.y+b*dv.y)*signUV;
    let eye=vec2f(dot(t,view),dot(up,view));
    let depth=select(0.009,0.0032,slot==27);
    let falloff=1.-smoothstep(5.,22.,dist);
    let ray=eye*depth*falloff/max(0.42,abs(dot(n,view)));
    var uv=v.uv;
    if falloff>0. {
        // Follow the height field through deep fissures. Explicit gradients
        // keep narrow ridges stable while the camera moves across the bark.
        for(var i=0;i<3;i++){
            let h=textureSampleGrad(city_orm,color_sampler,uv,slot,du,dv).b;
            uv=mix(uv,v.uv+ray*(h-0.61),0.73);
        }
    }
    var wood=textureSampleGrad(city_color,color_sampler,uv,slot,du,dv).rgb;
    let relief=textureSampleGrad(city_normal,color_sampler,uv,slot,du,dv).rg*2.-1.;
    var orm=textureSampleGrad(city_orm,color_sampler,uv,slot,du,dv).rgb;
    // A broader scale follows the same seam. Integral circumferential
    // repeats prevent a hard join at the back of narrow stems.
    let k=vec2f(1.,0.28);
    let stains=textureSampleGrad(city_color,color_sampler,uv*k+vec2f(0.38,0.79),slot,du*k,dv*k).rgb;
    let luma=dot(stains,vec3f(0.26,0.62,0.12));
    var dark=clamp(0.83+0.93*luma,0.78,1.22);
    var slope=t*relief.x-up*relief.y;
    // Height in metres above the fitted root plane. Upper forks without
    // a ground contact carry the maximum value of twelve metres.
    let height=max(0.,v.color.a-1.);
    if material.details.x == -9. && height<5.6 {
        // Split root/trunk atlases have unrelated UV islands. Grow the
        // grain across both before returning to branch-following UVs.
        let x=root_grain(v.world,dx,dy,vec3f(1.,0.,0.),slot);
        let z=root_grain(v.world,dx,dy,vec3f(0.,0.,1.),slot);
        let side=smoothstep(-0.43,0.43,abs(n.x)-abs(n.z));
        let weight=1.-smoothstep(3.65,5.6,height);
        wood=mix(wood,mix(x.rgb,z.rgb,side),weight);
        orm=mix(orm,mix(x.orm,z.orm,side),weight);
        let s=mix(x.slope,z.slope,side);
        slope=mix(slope,s-n*dot(n,s),weight);
        dark=mix(dark,0.95,weight);
    }
    if height<1.5 {
        let mottling=noise(v.world.xz*3.1+v.world.y*vec2f(1.1,0.7));
        let moss=smoothstep(0.39,0.79,mottling+0.37*(orm.b-0.48))*(1.-smoothstep(0.14,1.5,height));
        wood=mix(wood,wood*vec3f(0.51,0.93,0.43)+vec3f(0.013,0.02,0.004),moss);
        dark*=mix(0.39,1.,smoothstep(0.,0.38+0.45*mottling,height));
    }
    let wet=surface_film(v.world+n*0.42);
    let tint=clamp(v.color.rgb,vec3f(0.12),vec3f(1.35));
    let base=wood*tint*dark*(0.87+0.13*orm.r)*(1.-0.35*wet);
    let normal=normalize(n+slope*(0.61+0.32*falloff));
    return CitySample(base,normal,clamp(orm.g-0.27*wet,0.35,0.99),0.,orm.r,0.09*wet);
}

fn weathered_surface(v:Output,tex:vec4f,n:vec3f,dist:f32,slot:i32,old:CitySample)->CitySample {
    let kind=material.params.w;
    let glazed=kind>=31.;
    let cladding=select(kind,kind-10.,glazed);
    let top=abs(n.y)>0.72;
    let x=select(vec3f(1.,0.,0.),vec3f(0.,0.,1.),abs(n.x)>abs(n.z) && !top);
    let y=select(vec3f(0.,-1.,0.),vec3f(0.,0.,1.),top);
    let point=vec2f(dot(v.world,x),dot(v.world,y));
    let width=select(select(1.46,0.96,slot==28),select(1.16,0.82,slot==31),slot>=30);
    let local=material.details.z<0. || cladding==27.;
    let uv=select(point/width,v.uv*1.37,local);
    let du=dpdx(uv);
    let dv=dpdy(uv);
    let close=1.-smoothstep(16.,76.,dist);
    let undercut=textureSampleGrad(city_orm,color_sampler,uv,slot,du,dv).rgb;
    let rgb=textureSampleGrad(city_color,color_sampler,uv,slot,du,dv).rgb;
    let avg=textureSampleLevel(city_color,color_sampler,vec2f(0.5),slot,10.).rgb;
    let gain=clamp(rgb/max(vec3f(0.019),avg),vec3f(0.13),vec3f(2.17));
    let grain=textureSampleGrad(city_normal,color_sampler,uv,slot,du,dv).rg*2.-1.;
    let relief=unit_axis(x-n*dot(n,x))*grain.x-unit_axis(y-n*dot(n,y))*grain.y;
    let scale=vec2f(0.45,0.064);
    let streaks=textureSampleGrad(finish_map,color_sampler,uv*scale,du*scale,dv*scale).a;
    let stain=smoothstep(0.41,0.87,streaks);
    let wet=detail_film(v.world+n*0.42);
    let fine=select(0.63,0.34,cladding==27. || cladding==28.);
    let paint=old.base*mix(vec3f(1.),gain,fine);
    let dirt=vec3f(1.)-stain*vec3f(0.22,0.225,0.25);
    var worn=paint*dirt*(0.87+0.13*undercut.r);
    if slot==31 {
        let oxide=smoothstep(0.022,0.19,rgb.r-rgb.b);
        worn=mix(worn,rgb*0.44,0.58*oxide);
    }
    // Leave the plate behind the glass, lettering and painted trim intact.
    // Only a weak trace of runoff and roughness reaches reflective panes.
    let pane=select(select(0.,smoothstep(0.02,0.25,tex.a),glazed && v.color.a>=0.),1.,material.details.w == -109.);
    let amount=close*(1.-pane);
    let base=mix(old.base,worn,amount)*(1.-close*pane*stain*0.087);
    let normal=normalize(old.normal+relief*amount*select(0.52,0.25,cladding==27.));
    let rough=mix(old.rough,undercut.g*(1.-wet*0.32),amount*0.46)+pane*close*stain*0.07;
    return CitySample(base,normal,min(0.99,rough),old.metal,old.sky*mix(1.,undercut.r,amount*0.72),old.coat);
}
