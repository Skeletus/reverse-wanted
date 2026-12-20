@group(0) @binding(0) var<uniform> env:Lighting;
@group(0) @binding(1) var radiance:texture_2d<f32>;
@group(0) @binding(2) var depth:texture_depth_2d;
@group(0) @binding(3) var normals:texture_2d<f32>;

@group(0) @binding(4) var local_probe:texture_cube<f32>;
@group(0) @binding(5) var probe_sampler:sampler;

@vertex fn vs_full(@builtin(vertex_index) id:u32)->@builtin(position) vec4f{
    return vec4f(f32(id&1u)*4.-1.,f32(id>>1u)*4.-1.,0.,1.);
}
fn point(pixel:vec2i,z:f32)->vec3f{
    let uv=(vec2f(pixel)+0.5)/vec2f(textureDimensions(depth));
    let h=env.inverse_vp*vec4f(uv*vec2f(2.,-2.)+vec2f(-1.,1.),z,1.);
    return h.xyz/max(h.w,0.0000001);
}
fn occlusion(pixel:vec2i,p:vec3f,n:vec3f)->f32{
    let samples=select(6,12,env.effects.x>1.5);
    let radius=clamp(0.62*f32(textureDimensions(depth).y)/length(p),3.,48.);
    var occ=0.;
    var dir=vec2f(0.866,0.5);
    for(var i=0;i<samples;i++){
        dir=mat2x2f(-0.737,0.675,-0.675,-0.737)*dir;
        let tap=pixel+vec2i(round(dir*(1.5+radius*f32(i)/f32(samples))));
        let d=point(tap,textureLoad(depth,tap,0))-p;
        let r=max(0.001,length(d));
        occ+=max(dot(n,d)/r-0.1,0.)*(1.-smoothstep(0.12,1.25,r));
    }
    return 1.-min(0.65,occ*env.control.w*2.3/f32(samples));
}
fn reflected(p:vec3f,n:vec3f,film:bool)->vec4f{
    let dir=reflect(normalize(p),n);
    var t=0.12;
    let steps=select(select(12,24,env.effects.x>1.5),select(14,26,env.rain.quality.x>1.5),film);
    var previous=0.;
    for(var i=0;i<steps;i++){
        let probe=p+n*0.06+dir*t;
        let h=env.vp*vec4f(probe,1.);
        if h.w<=0. || any(abs(h.xy)>vec2f(h.w)){break;}
        let uv=h.xy/h.w*vec2f(0.5,-0.5)+0.5;
        var tap=vec2i(uv*vec2f(textureDimensions(depth)));
        let z=textureLoad(depth,tap,0);
        if z<h.z/h.w {
            let gap=length(probe)-length(point(tap,z));
            if gap>0. && gap<0.14+0.22*t{
                if film && env.rain.quality.x>1.5 {
                    // Find the surface crossing before sampling narrow windows
                    // and signal lenses that are smaller than the last step.
                    var lo=previous;
                    var hi=t;
                    for(var j=0;j<4;j++) {
                        let mid=(lo+hi)*0.5;
                        let test=env.vp*vec4f(p+n*0.06+dir*mid,1.);
                        let xy=test.xy/test.w*vec2f(0.5,-0.5)+0.5;
                        let q=vec2i(xy*vec2f(textureDimensions(depth)));
                        if textureLoad(depth,q,0)<test.z/test.w {hi=mid;tap=q;}
                        else {lo=mid;}
                    }
                }
                let edge=abs(uv-0.5);
                return vec4f(textureLoad(radiance,tap,0).rgb,1.-smoothstep(0.32,0.5,max(edge.x,edge.y)));
            }
        }
        previous=t;
        t=t*select(1.42,1.19,steps>14)+0.11;
    }
    return vec4f(0.);
}
fn bloom(pixel:vec2i)->vec4f{
    var sum=vec3f(0.);
    var sky=0.;
    var dir=vec2f(1.,0.);
    for(var i=0;i<16;i++){
        dir=mat2x2f(-0.737,0.675,-0.675,-0.737)*dir;
        let tap=pixel+vec2i(round(dir*(1.+f32(i*i)*0.055)));
        let bright=textureLoad(radiance,tap,0);
        sum+=clamp(bright.rgb-1.05,vec3f(0.),vec3f(5.));
        // The sky is composited later. Reuse these taps' coverage to
        // soften backlit edges around gaps in the canopy.
        // Exclude transparent props and off-screen loads (also zero).
        let open_sky=bright.a==0. && all(vec2u(tap)<textureDimensions(radiance));
        sky+=select(0.,1.,open_sky);
    }
    return vec4f(sum*(env.control.z/16.),sky/16.);
}
// Estimate subpixel coverage along a contrast edge. Compare compressed
// luminance so small HDR hotspots do not drag long streaks into dark trim.
fn luminance(c:vec4f)->f32 {
    let y=max(0.,dot(c.rgb,vec3f(0.2126,0.7152,0.0722)));
    return sqrt(y/(1.+y));
}
fn edge_span(p:vec2i,along:vec2i,across:vec2i,mid:f32,threshold:f32)->vec2f {
    for(var i=1;i<=6;i++){
        let pos=p+along*i;
        let a=luminance(textureLoad(radiance,pos,0));
        let b=luminance(textureLoad(radiance,pos+across,0));
        let delta=(a+b)*0.5-mid;
        if abs(delta)>threshold {return vec2f(f32(i),delta);}
    }
    return vec2f(7.,0.);
}
fn smooth_edges(pixel:vec2i,src:vec4f)->vec4f{
    let x=vec2i(1,0);
    let y=vec2i(0,1);
    let a=textureLoad(radiance,pixel+x,0);
    let b=textureLoad(radiance,pixel-x,0);
    let c=textureLoad(radiance,pixel+y,0);
    let d=textureLoad(radiance,pixel-y,0);
    let center=luminance(src);
    let values=vec4f(luminance(a),luminance(b),luminance(c),luminance(d));
    let diff=abs(values-center);
    let peak=max(max(diff.x,diff.y),max(diff.z,diff.w));
    if peak<max(0.045,center*0.15) {return src;}
    let vertical=max(diff.x,diff.y)>max(diff.z,diff.w);
    let across=select(select(-y,y,diff.z>diff.w),select(-x,x,diff.x>diff.y),vertical);
    let along=select(x,y,vertical);
    let other=textureLoad(radiance,pixel+across,0);
    if other.a<0.01 {return src;}
    let mid=(center+luminance(other))*0.5;
    let left=edge_span(pixel,-along,across,mid,peak*0.25);
    let right=edge_span(pixel,along,across,mid,peak*0.25);
    let near=select(left,right,right.x<left.x);
    let blend=select(0.,0.5-near.x/(left.x+right.x),near.y*(center-mid)<0.);
    let subpixel=abs(center-dot(values,vec4f(0.25)))/peak;
    let amount=max(blend,0.28*smoothstep(0.24,0.86,subpixel));
    return mix(src,other,amount);
}
// Sparse, peripheral beads. Refract the HDR image before tone mapping and
// before the HUD. Airflow shortens the lifetime and sweeps them upward.
fn wet_lens(c:vec3f,uv:vec2f)->vec3f {
    let wet=env.rain.drops.y;
    let dims=vec2f(textureDimensions(depth));
    let aspect=vec2f(dims.x/dims.y,1.);
    let edge=smoothstep(0.18,0.53,length((uv-0.5)*aspect));
    if wet<0.005 || edge<0.01 {return c;}
    let flow=env.rain.drops.z;
    let q=uv*aspect*8.5;
    let cell=floor(q);
    let s=hash(cell);
    if s>0.32*wet {return c;}
    let age=fract(flow*(0.27+s)+hash(cell+8.));
    let slide=age*age*age;
    let drift=vec2f(0.055*env.rain.wind.x,clamp(0.34-env.rain.drops.w*0.018,-0.48,0.34));
    let center=0.32+0.36*vec2f(hash(cell+39.),hash(cell-20.));
    let radius=0.032+hash(cell-1.)*0.069;
    let delta=(fract(q)-center-clamp(drift,vec2f(-0.23),vec2f(0.23))*slide)/radius;
    let r2=dot(delta,delta);
    if r2>1.3 {return c;}
    let mask=edge*smoothstep(0.,0.1,age)*(1.-smoothstep(0.81,1.,age))
             *(1.-smoothstep(0.76,1.3,r2));
    let ray=clamp(uv+delta*0.009/aspect,vec2f(0.001),vec2f(0.999));
    let src=textureSampleLevel(radiance,probe_sampler,ray,0.);
    let glint=0.22*exp2(-24.*dot(delta+vec2f(0.25,0.51),delta+vec2f(0.25,0.51)));
    let bead=mix(c,src.rgb,0.38*src.a)*(1.-0.41*r2)+glint;
    return mix(c,bead,0.64*mask);
}
// Keep the original display transform intact for Modern, zero intensity,
// and as the reference white for coated vehicle panels.
fn modern_curve(c:vec3f)->vec3f {
    let curve=(c*(2.51*c+0.03))/(c*(2.43*c+0.59)+0.14);
    let l=dot(curve,vec3f(0.2126,0.7152,0.0722));
    let grade=mix(vec3f(l),curve,1.055)*mix(vec3f(0.95,1.,1.05),vec3f(1.025,1.,0.965),l);
    return clamp(grade,vec3f(0.),vec3f(1.));
}

// Forward scattering follows the view, the light and the length of the air
// column. The near field and covered roads stay clear, even into a low sun.
fn amber_air(c:vec3f,ray:vec3f,path:f32,sky:bool)->vec3f {
    let classic=env.grading.y;
    let light=env.grading.z;
    let low=env.grading.w;
    let mu=max(dot(ray,env.sun.xyz),0.);
    let mu4=mu*mu*mu*mu;
    let forward=mu4*mu4;
    let distance_fade=path/(path+180.);
    let scatter=light*clamp(env.sun.w,0.,1.5)*(0.75+0.25*low);
    let haze=distance_fade*scatter*mix(0.09,0.15,classic)*(0.37+1.8*forward);
    let mist=mix(vec3f(1.12,0.71,0.29),vec3f(1.31,0.65,0.12),low)*(0.52+forward);
    let halo=forward*forward*forward*scatter*(0.5+low);
    // Near the solar disc, backlit branches pick up the same scattering
    // as the surrounding sky. Fade it out before reaching the chase car.
    // Limit glare near the horizon to keep road markings readable.
    let aureole=low*halo*halo*mix(0.32,0.74,classic)/(1.+1.5*low*low*low*low);
    let glare=halo*select(distance_fade*0.14,1.,sky)+aureole*path/(path+42.);
    return mix(c,mist,haze)+mix(vec3f(1.,0.69,0.23),vec3f(1.,0.56,0.10),low)*glare;
}

// Keep the sun bright, but give its reflection a much softer shoulder.
// Compress incident luminance before the display curve so the channels
// don't all clip to white across wet pavement.
fn classic_exposure(c:vec3f,wet:bool,dusk:f32)->vec3f {
    let y=dot(c,vec3f(0.2126,0.7152,0.0722));
    let shoulder=select(0.28,1.08,wet);
    return c/(1.+dusk*(0.54+shoulder*y));
}

// Analytic split-tone transform in linear display RGB. Use the track's
// 219:206:87 daylight tint as a highlight ratio, easing back to white for
// the sun core. Shadow contrast has a nonzero slope all the way to black.
fn film_color(rgb:vec3f,uv:vec2f,sky:bool,print_strength:f32)->vec3f {
    let classic=env.grading.y;
    let light=env.grading.z;
    let low=env.grading.w;
    let l=dot(rgb,vec3f(0.2126,0.7152,0.0722));
    let mid=smoothstep(0.012,0.24,l);
    let high=smoothstep(0.29,0.94,l);
    let day_tint=vec3f(219.,206.,87.)/219.;
    let sun_tint=mix(day_tint,vec3f(1.,0.72,0.29),low);
    let shadow=mix(vec3f(1.10,1.,0.87),vec3f(1.55,1.,0.45),low);
    let amber=mix(shadow,vec3f(1.27,1.06,0.58),mid);
    let tint=mix(amber,sun_tint*1.17,high);
    // Retain the cooler, pale sky seen in the daytime footage. Bring the
    // horizon into the amber range as the sun approaches the treeline.
    let sky_weight=select(1.,0.39+0.61*low,sky);
    let strength=mix(0.61,1.,classic)*(0.06+0.94*light)*(1.+0.22*low)*sky_weight;
    let saturation=mix(0.12,0.29,classic)+select(0.,0.38,sky);
    let color=mix(rgb,vec3f(l),saturation*(0.22+0.78*light));
    let contrast=mix(0.12,0.26,classic)*(0.25+0.75*light);
    let toe=0.18*classic*light*(1.-smoothstep(0.015,0.13,l));
    let curve=1.-toe+contrast*(2.*smoothstep(0.,0.46,l)-1.)*(1.-high);
    let corner=uv-0.5;
    let vignette=1.-mix(0.09,0.32,classic)*smoothstep(0.06,0.52,dot(corner,corner))*(0.42+0.58*light);
    let white=smoothstep(0.54+0.38*low,1.,l);
    var graded=color*curve*mix(vec3f(1.),tint,strength*(1.-0.84*white));
    if print_strength>0. {
        // Umber in shade, amber through the midtones. Let the deepest
        // shadows pick up warm bounce instead of flattening them to black.
        let density=mix(vec3f(1.02,0.79,0.22),vec3f(0.80,0.68,0.41),high);
        let bounce=vec3f(0.015,0.005,0.00045)*(1.-mid);
        graded=mix(graded,graded*density+bounce,print_strength);
    }
    // Soft shoulder to keep detail in the warm channel on bright concrete.
    let excess=max(graded-0.87,vec3f(0.));
    return (min(graded,vec3f(0.87))+excess/(1.+excess*4.))*vignette;
}

// Project the fixed exposure along the direction of travel. Keep a clear
// corridor ahead and protect the car in world space even in a slide.
fn scenery_motion(c:vec3f,pos:vec2f,p:vec3f,z:f32)->vec3f {
    let size=vec2f(textureDimensions(radiance));
    let uv=pos/size;
    let edge=smoothstep(0.16,0.68,length((pos-0.5*size)/size.y));
    let mask=edge*smoothstep(3.2,4.2,distance(p,env.player.xyz));
    let ndc=(uv-0.5)*vec2f(2.,-2.);
    let clip_w=max(1.,dot(vec3f(env.vp[0].w,env.vp[1].w,env.vp[2].w),p));
    let flow=(env.motion.xy-ndc*env.motion.w)*vec2f(0.5,-0.5)/clip_w;
    let span=length(flow*size);
    let strength=env.player.w*mask*smoothstep(0.6,2.4,span);
    if strength<0.003 {return c;}

    // Integrate both sides of the shutter. Keep the spacing under two
    // pixels so thin poles and lane markings don't split into copies.
    let pairs=3+2*i32(env.effects.x);
    let radius=min(0.015*size.y,2.*f32(pairs))*mix(0.45,1.,env.player.w);
    let delta=flow*min(1.,radius/span);
    let lo=0.5/size;
    var sum=vec4f(c,1.);
    for(var i=-pairs;i<=pairs;i++){
        if i==0 {continue;}
        let t=f32(i)/f32(pairs);
        let tap=clamp(uv+delta*t,lo,1.-lo);
        // Depth approaches one at distance. Reject large relative changes
        // in inverse depth at silhouettes and normalize by sky coverage.
        let d=textureLoad(depth,vec2i(tap*size),0);
        let gap=abs(d-z)/max(0.000001,1.-z);
        let weight=(1.-0.7*t*t)*(1.-smoothstep(0.08,0.25,gap));
        sum+=weight*textureSampleLevel(radiance,probe_sampler,tap,0.);
    }
    return mix(c,sum.rgb/sum.a,strength);
}

@fragment fn fs_resolve(@builtin(position) pos:vec4f)->@location(0) vec4f{
    let pixel=vec2i(pos.xy);
    let z=textureLoad(depth,pixel,0);
    var src=textureLoad(radiance,pixel,0);
    if env.effects.x>0.5 && z<1. {src=smooth_edges(pixel,src);}
    let surface=textureLoad(normals,pixel,0);
    let paint=surface.w<0.;
    let amount=env.grading.x*select(1.,0.12,paint);
    var solar_glow=0.;
    var c=src.rgb;
    if z>=1. {
        let ray=normalize(point(pixel,0.5));
        let sun=env.sun.xyz;
        var sky=cloud_sky(ray,sun,env.eye.xz,0.);
        if env.weather.y>0. {
            let day=daylight(sun.y);
            let alignment=max(0.,dot(ray,sun));
            let uv=ray.xz/max(0.05,ray.y+0.09)*vec2f(1.7,2.5)+env.eye.xz*0.00045;
            let base=noise(uv)*0.54+noise(uv*2.09)*0.27+noise(uv*4.31)*0.13;
            let shape=base+noise(uv*8.57)*0.069+noise(uv*17.3)*0.04+noise(uv*34.62)*0.019;
            let layer=smoothstep(0.49,0.67,shape)*smoothstep(-0.01,0.16,ray.y);
            let sunward=noise(uv+sun.xz*0.22);
            let shade=clamp(0.50+2.16*(shape-sunward),0.25,1.);
            let cloud=mix(vec3f(0.034,0.047,0.10),vec3f(1.64,1.71,1.78),day)
                     *mix(vec3f(0.51,0.63,0.77),vec3f(1.),shade)
                     +sun_color(sun.y)*(pow(alignment,8.)*2.+warmth(sun.y)*0.32);
            sky=mix(mix(atmosphere(ray,sun),sky,0.27),cloud,layer);
        }
        let coverage=env.rain.state.y;
        if coverage>0. {
            let uv=ray.xz/max(0.08,ray.y+0.14)*1.23+(env.eye.xz-env.rain.wind.zw)*0.0014;
            let layer=noise(uv)*0.54+noise(uv*2.13)*0.28+noise(uv*4.46)*0.13+noise(uv*9.1)*0.05;
            let shadow=1.+smoothstep(0.,0.32,ray.y)*(0.92*layer-0.83);
            let dense=smoothstep(0.36-0.48*coverage,0.78-0.61*coverage,layer);
            let cloud=storm_horizon(sun)*shadow+sun_color(sun.y)*pow(max(0.,dot(sun,ray)),8.)*0.17*daylight(sun.y);
            sky=mix(sky,cloud,clamp(coverage*(0.64+0.55*dense),0.,1.));
        }
        if amount>0. {
            sky=mix(sky,amber_air(sky,ray,600.,true),amount);
        }
        c+=sky*(1.-src.a);
    }else{
        let p=point(pixel,z);
        if env.player.w>0. {c=scenery_motion(c,pos.xy,p,z);}
        if env.effects.x>0.5 && env.control.w>0. && length(p)<85. {
            c*=occlusion(pixel,p,surface.xyz);
        }
        if env.effects.x>0.5 && paint && env.control.y>0. {
            // Replace only the reflected incident radiance of the outer layer.
            let n=normalize(surface.xyz);
            let hit=reflected(p,n,false);
            if hit.a>0. {
                let ray=reflect(normalize(p),n);
                let fallback=painted_radiance(local_probe,probe_sampler,ray,env.sun.xyz,env.eye.xz,0.12);
                c+=min(0.65,-surface.w*hit.a*0.72)*(hit.rgb-fallback);
            }
        }else if surface.w>=2. {
            let weight=surface.w-2.;
            if length(p)<85. && weight>0.025 && env.rain.quality.x>0.5 && env.effects.x>0.5 {
                let hit=reflected(p,normalize(surface.xyz),true);
                let w=min(0.72,weight*hit.a)*(1.-smoothstep(44.,85.,length(p)));
                c=mix(c,hit.rgb,w);
            }
        }else if env.effects.x>0.5 && surface.w>0.05 {
            let r=reflected(p,surface.xyz,false);
            c=mix(c,r.rgb,min(0.55,r.a*surface.w));
        }
        // Regional atmospheric extinction. Leave the near chase view clear.
        let rain=env.rain.state.x;
        let fog=max(env.rain.state.y/3.,rain)*env.ranges.w;
        if fog>0. {
            let range=clamp(env.rain.fog.w,40.,380.);
            let tint=clamp(env.rain.fog.rgb/vec3f(111.,128.,137.),vec3f(0.72),vec3f(1.25));
            let path=max(0.,length(p)-8.);
            let haze=1.-exp(-path*0.62*fog*env.rain.screen.w/range);
            c=mix(c,storm_horizon(env.sun.xyz)*0.77*tint,haze);
        }
        if amount>0. {
            let ray=normalize(p);
            c=mix(c,amber_air(c,ray,max(length(p)-12.,0.),false),amount);
            let mu=dot(ray,env.sun.xyz);
            let core=smoothstep(0.976,1.,mu);
            solar_glow=smoothstep(0.90,1.,mu)*(0.28+0.72*core)*smoothstep(5.,20.,length(p));
        }
    }
    if env.control.z>0. && env.effects.x>0.5 {
        let glow=bloom(pixel);
        c+=glow.rgb+glow.rgb*vec3f(0.85,0.53,0.12)*amount*env.grading.z;
        solar_glow*=env.control.z*(0.60+8.*sqrt(glow.a));
    }else{
        solar_glow=0.;
    }
    let uv=pos.xy/vec2f(textureDimensions(depth));
    if env.rain.drops.y>0. {c=wet_lens(c,uv);}
    c=max(c*env.eye.w,vec3f(0.));
    // Only Classic scenery follows this exposure response. The clear coat
    // keeps its existing neutral highlight roll-off, even at full intensity.
    let scenery=select(0.,env.grading.y*env.grading.z,!paint && z<1.);
    let dusk=scenery*smoothstep(0.,0.88,env.grading.w);
    if dusk>0. {
        c=mix(c,classic_exposure(c,surface.w>=2.,dusk),amount);
    }
    let neutral=modern_curve(c);
    if amount==0. {return vec4f(neutral,1.);}
    var film=film_color(neutral,uv,z>=1.,0.24*scenery+0.76*dusk);
    if dusk>0. {
        film+=vec3f(1.,0.76,0.33)*solar_glow*dusk*clamp(env.sun.w,0.,1.5);
        // Fine monochrome grain in the print. A fixed sample per pixel
        // avoids flicker and leaves the silver and blue clear coat clean.
        film+=sqrt(max(film,vec3f(0.)))*(hash(pos.xy)-0.5)*0.048*dusk;
    }
    return vec4f(mix(neutral,clamp(film,vec3f(0.),vec3f(1.)),amount),1.);
}

