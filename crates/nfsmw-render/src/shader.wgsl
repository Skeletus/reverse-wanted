struct Camera { view_projection: mat4x4<f32>, eye: vec4<f32>, wind:vec4f, weather:vec4f }
@group(0) @binding(0) var<uniform> camera: Camera;
struct Model { signals: vec4f, matrix: mat4x4<f32>, normal: mat4x4<f32> }
@group(2) @binding(0) var<uniform> model: Model;
struct Output {
    @builtin(position) clip:vec4f, @location(0) normal:vec3f, @location(1) uv:vec2f,
    @location(2) world:vec3f, @location(3) color:vec4f, @location(4) brake:f32,
    @location(5) rest:vec3f,
    @location(6) @interpolate(flat) coverage:u32,
}
@vertex fn vs_main(@location(0) p: vec3<f32>, @location(1) n: vec3<f32>, @location(2) uv: vec2<f32>, @location(3) color: vec4<f32>, @builtin(instance_index) coverage:u32) -> Output {
    var o=vertex_data(p,n,uv,color,camera.eye.xyz);
    o.coverage=coverage;
    return o;
}
@vertex fn vs_world(@location(0) p: vec3<f32>, @location(1) n: vec3<f32>, @location(2) uv: vec2<f32>, @location(3) color: vec4<f32>) -> Output {
    return vertex_data(p,n,uv,color,vec3f(0.));
}
fn vertex_data(p:vec3f,n:vec3f,uv:vec2f,color:vec4f,origin:vec3f)->Output {
    var o: Output;
    var position=p;
    var tint=color;
    if industrial_surface() {
        // Distance to the sidewalk/road in metres. Keep coverage opaque in
        // the lighting, probe and shadow passes, including at distance zero.
        o.rest.x=color.a;
        tint.a=1.;
    }
    // Emergency banks encode mounting direction in vertex alpha.
    if material.params.w==16.75 {tint.a=1.;}
    if (material.params.w==30. || material.params.w==20.) && color.a<0. {
        // Same viewer distance in the main, sun and reflected views.
        let bits=u32(-color.a-1.);
        let xyz=vec3u(bits,bits>>7u,bits>>14u)&vec3u(127u);
        let delta=(vec3f(xyz)-63.)*f32(1u<<(bits>>21u))*(1./128.);
        position+=delta*smoothstep(72.,110.,length(p-camera.wind.xyz));
        tint.a=1.;
    }
    if material.params.w>=31. && color.a<0. {
        // Collapse the bevel into the wall. Moving individual vertices out
        // of the clip volume can stretch a triangle across the screen.
        let fade=smoothstep(56.,88.,length(p-camera.wind.xyz));
        position-=vec3f(uv.x,0.,uv.y)*fade;
    }
    if material.params.w==17. || material.params.w==19. {
        // Sample the distance mask before wind moves the leaves through it.
        o.rest=(model.matrix*vec4f(p,1.)).xyz;
        let dist=length(o.rest-camera.wind.xyz);
        let near=1.-smoothstep(30.,72.,dist);
        let phase=dot(p.xz,vec2f(0.31,0.18))+camera.wind.w*1.45;
        let bend=sin(phase)+0.4*sin(phase*2.7+p.y);
        position+=vec3f(0.043,0.009,0.018)*bend*near*(1.-clamp(uv.y,0.,1.))*camera.weather.x;
        let tone=sin(dot(p,vec3f(0.73,0.24,0.47)));
        tint=vec4f(tint.rgb*vec3f(1.+0.16*tone,1.-0.06*tone,1.-0.12*tone),tint.a);
    }
    let world = model.matrix * vec4<f32>(position, 1.0);
    // Subtract the camera before adding sub-metre panel detail. At city
    // coordinates rounding the world point first can invert nearby depths.
    let offset=model.matrix[3].xyz-origin;
    let relative=(model.matrix*vec4f(position,0.)).xyz+offset;
    o.clip = camera.view_projection * vec4f(relative,1.);
    o.normal = (model.normal * vec4<f32>(n, 0.0)).xyz; o.uv = uv; o.world = world.xyz; o.color = tint; o.brake=model.signals.x;
    return o;
}

@group(3) @binding(0) var<uniform> env:Lighting;
@group(3) @binding(1) var shadow_map:texture_depth_2d;
@group(3) @binding(10) var far_shadow:texture_depth_2d;
@group(3) @binding(2) var shadow_filter:sampler_comparison;
@group(3) @binding(3) var detail_map:texture_2d<f32>;

@group(3) @binding(4) var probe:texture_cube<f32>;
@group(3) @binding(5) var bark_map:texture_2d<f32>;
@group(3) @binding(6) var turf_map:texture_2d<f32>;
@group(3) @binding(7) var mineral_map:texture_2d<f32>;
@group(3) @binding(8) var finish_map:texture_2d<f32>;

// Keep the atlas cutout independent of the distance blend. Multiplying
// opacity by the blend made all opaque texels pass the 0.42 test at once.
fn tree_uses_card(world:vec3f,tall:bool)->bool {
    let d=length(world-camera.wind.xyz);
    let coverage=select(smoothstep(30.,54.,d),smoothstep(100.,146.,d),tall);
    if coverage<=0. || coverage>=1. {return coverage>=1.;}
    // Break up the silhouette in leaf-sized patches anchored to the tree.
    // A regular screen-door pattern is particularly visible against sky.
    let cell=floor(world*select(9.,4.,tall));
    return hash(cell.xy+cell.z*vec2f(0.73,-0.46))<coverage;
}
fn foliage_alpha(v:Output)->f32 {
    let tag=v.color.a;
    if material.params.w==17. || material.params.w==19. {
        if tag>1.5 {
            // Reflections and the cached sun have no instanced crowns.
            return select(0.,1.,camera.weather.y<0.5 || tree_uses_card(v.rest,tag>2.5));
        }
        if tag<0. {
            let fade=smoothstep(30.,72.,length(v.rest-camera.wind.xyz));
            return select(0.,1.,lod_sample(v.clip.xy)>=fade);
        }
    }
    return tag;
}
// OBJ_ETHNICSTREETLIGHT has a four-pixel frame and an opaque lower collar.
// Use UVs as well as luminance so mip filtering cannot light the trim.
fn park_glass(v:Output,red:f32,day:f32)->vec3f {
    let edge=min(v.uv.x-floor(v.uv.x),1.-fract(v.uv.x));
    let glass=smoothstep(0.056,0.085,edge)*smoothstep(0.06,0.09,v.uv.y)
        *(1.-smoothstep(0.66,0.69,v.uv.y));
    return vec3f(4.5,3.15,1.52)*glass*(1.-day)*(1.-v.brake)*smoothstep(0.025,0.42,red);
}
@fragment fn fs_probe(v:Output)->@location(0) vec4f {
    let atlas=textureSample(color_texture,color_sampler,v.uv);
    let tex=atlas*material.tint*vec4f(v.color.rgb,foliage_alpha(v));
    if material.params.w<31. && !fitted_trunk() && tex.a<select(0.4,0.42,material.params.w==17. || material.params.w==19.) {discard;}
    let light=camera.eye.xyz;
    let n=v.normal*inverseSqrt(max(1e-6,dot(v.normal,v.normal)));
    let day=daylight(light.y);
    let sky=mix(vec3f(0.38,0.34,0.31),vec3f(0.78,0.92,1.15),0.5+0.5*n.y);
    let ambient=sky*mix(vec3f(0.235,0.33,0.5),vec3f(0.86),day);
    let sunlight=sun_color(light.y)*max(dot(n,light),0.)*camera.eye.w
        *1.655*smoothstep(0.,0.32,light.y);
    var color=tex.rgb*(ambient+sunlight);
    let rock=rock_weight(n);
    if rock>0. {
        let stone=rock_probe(atlas.rgb,n)*rock_tint(v.color.rgb);
        color=mix(tex.rgb,stone,rock)*(ambient+sunlight);
    } else if material.params.w>=21. {
        color=select(tex.rgb*1.65,v.color.rgb,v.color.a<0.)*(ambient+sunlight);
        if material.params.w>=31. && v.color.a>=0. {
            color+=vec3f(0.22,0.108,0.041)*(1.-day)*smoothstep(0.08,0.35,tex.a);
        }
    }
    if material.params.w==17. || material.params.w==19. {color=tex.rgb*2.1*(ambient+sunlight*0.75);}
    if material.params.w==8. {color+=vec3f(6.,3.6,1.4)*(1.-day)*smoothstep(0.05,0.45,tex.r);}
    if material.params.w==8.5 {color+=park_glass(v,atlas.r,day);}
    if material.params.w==9. {color+=tex.rgb*3.2*(1.-day);}
    if material.params.w==16. {color=vec3f(9.,7.6,5.8);}
    if material.params.w==16.5 {color=vec3f(0.08)*ambient;}
    return vec4f(color,1.);
}

struct Shaded { @location(0) radiance:vec4f, @location(1) surface:vec4f }
@fragment fn fs_shadow(v:Output){
    if textureSample(color_texture,color_sampler,v.uv).a*material.tint.a*foliage_alpha(v)<0.42 && material.params.w<31. && !fitted_trunk() { discard; }
}

fn headlights()->f32 {return max(env.effects.y,1.-smoothstep(-0.04,0.31,env.sun.y));}
fn local_lighting(p:vec3f,n:vec3f,v:vec3f,m:Finish)->vec3f{
    var sum=vec3f(0.);
    for(var i=0u;i<u32(env.effects.z);i++){
        let lamp=env.lamps[i];
        let diff=lamp.position.xyz-p;
        let d2=max(0.01,dot(diff,diff));
        let dir=diff*inverseSqrt(d2);
        let cone=dot(-dir,lamp.direction.xyz);
        var energy=vec3f(0.);
        if lamp.position.w<1.5 {
            energy=vec3f(1.,1.11,1.25)*headlights()*smoothstep(0.67,0.995,cone)*84.*(1.-smoothstep(600.,1800.,d2));
        }else{
            energy=vec3f(1.,0.022,0.005)*(headlights()+lamp.direction.w*3.)*smoothstep(-0.4,0.5,cone)*3.*(1.-smoothstep(4.,24.,d2));
        }
        if energy.x>0. && dot(n,dir)>0. {
            // Approximate a finite emitter to avoid point highlights on lacquer.
            let spread=clamp(0.68*inverseSqrt(1.+sqrt(d2)),0.26,0.55);
            var reflected=energy*layered_brdf(m,n,v,dir,spread)*(3.14159/(10.+d2));
            if lamp.position.w==1. && lamp.direction.w>0. {
                // A pursuit car's dipped beam cuts off just above the axis.
                // Keep the near white hotspot from clipping the entire rear
                // panel when two cars close to bumper distance.
                let rise=-dir.y-lamp.direction.y;
                reflected*=1.-0.94*smoothstep(0.034,0.16,rise);
                let hotspot=max(reflected.r,max(reflected.g,reflected.b));
                reflected/=1.+hotspot*mix(0.8,6.,smoothstep(0.12,0.52,dot(n,dir)));
            }
            sum+=reflected;
        }
    }
    let cells=street_mask(p);
    for(var word=0u;word<u32(env.ranges.y);word++){
        var bits=cells[word];
        while bits!=0u {
            let bulb=env.streets[word*32u+firstTrailingBit(bits)];
            bits &= bits-1u;
            let delta=bulb.position.xyz-p;
            let d2=max(0.01,dot(delta,delta));
            if d2>=480. || dot(n,delta)<=0. {continue;}
            let dir=delta*inverseSqrt(d2);
            let energy=street_energy(bulb,dir,d2);
            if energy.x<=0. {continue;}
            let spread=clamp(0.68*inverseSqrt(1.+sqrt(d2)),0.26,0.55);
            sum+=energy*layered_brdf(m,n,v,dir,spread)*(3.14159/(10.+d2));
        }
    }
    let channel=material.params.w;
    let foliage=channel==17. || channel==19.;
    let polished=channel==1. || channel==2. || channel==15. || channel==13.;
    var emergency=vec3f(0.);
    var mask=traffic_mask(p);
    while mask!=0u {
        let b=env.traffic.lights[firstTrailingBit(mask)];
        mask=mask & (mask-1u);
        let delta=p-b.origin.xyz;
        let d2=dot(delta,delta);
        if d2>=b.origin.w*b.origin.w || (dot(n,delta)>=0. && !(foliage && b.axis.w<0.)) {continue;}
        let irradiance=traffic_irradiance(b,delta,d2);
        if all(irradiance<=vec3f(0.)) {continue;}
        let l=-delta*inverseSqrt(max(0.0001,d2));
        if b.axis.w<0. {
            if foliage && dot(n,l)<0. {
                emergency+=irradiance*m.diffuse*(-dot(n,l)*1.85);
                continue;
            }
            // Reflect the finite width of the live LED bank. Evaluate the
            // closest point to the reflection ray on the same frame as the
            // flash, even if the source is behind the chase camera.
            var dir=l;
            if polished {
                let ray=reflect(-v,n);
                let nearest=delta+ray*max(0.,dot(ray,-delta));
                let offset=clamp(dot(nearest,b.right.xyz),-b.right.w,b.right.w);
                let toBank=-delta+b.right.xyz*offset;
                dir=toBank*inverseSqrt(max(0.0001,dot(toBank,toBank)));
                // Broad return from the illuminated road below the source.
                // Approximate its solid angle at the clear/glass interface
                // without baking a short pulse into a multi-frame cubemap.
                let toRoad=-delta-vec3f(0.,1.45,0.);
                let road=toRoad*inverseSqrt(max(0.0001,dot(toRoad,toRoad)));
                let width=0.86-0.52/(1.+0.08*d2);
                let area=smoothstep(width,1.,dot(road,ray));
                let interfaceF=fresnel(vec3f(0.04),max(0.,dot(v,n))).x;
                let weight=select(m.coat,1.,channel==2. || channel==15.);
                emergency+=irradiance*(area*interfaceF*weight*env.control.y*0.48);
            }
            let spread=clamp(0.62*inverseSqrt(1.+sqrt(d2)),0.22,0.48);
            emergency+=irradiance*layered_brdf(m,n,v,dir,spread)*3.14159;
        } else {
            let spread=clamp(0.64*inverseSqrt(1.+sqrt(d2)),0.32,0.57);
            sum+=irradiance*layered_brdf(m,n,v,l,spread)*3.14159;
        }
    }
    // Compress overlapping flashes together, keeping their chromaticity.
    let peak=max(emergency.r,max(emergency.g,emergency.b));
    return sum+emergency/(1.+0.58*peak);
}

fn emergency_lens(v:Output, facing:f32)->vec3f {
    // Integrate the diode pattern to its mean as the modules go subpixel.
    let grid=v.uv*vec2f(10.,2.);
    let footprint=fwidth(grid);
    let cell=fract(grid)-0.5;
    let r2=dot(cell,cell);
    let emitter=0.28*exp2(-9.*r2)+0.72*exp2(-32.*r2);
    let blurred=smoothstep(0.12,0.64,max(footprint.x,footprint.y));
    let led=mix(emitter,0.22,blurred);
    let focus=0.60+0.40*smoothstep(0.10,0.91,facing);
    let intensity=focus*(0.73+20.*led)*(1.-0.24*daylight(env.sun.y));
    // Cooler, brighter diode centres with a coloured lens between them.
    let core=0.19*exp2(-57.*r2)*(1.-blurred);
    return v.color.rgb*intensity+vec3f(core);
}

// The optical circuits are clipped to the original panel triangles. Their
// UVs describe one physical aperture, independent of camera and vehicle yaw.
struct LensResponse { pigment:vec3f, emission:vec3f, metal:f32 }
fn civilian_lens(v:Output, facing:f32, distance:f32)->LensResponse {
    let circuit=u32(round(v.color.x));
    let head=circuit==1u;
    let tail=circuit==2u;
    let amber=circuit==3u || circuit==4u;
    let reverse=circuit==5u;
    let s=model.signals;
    let failed=s.y>=2. && v.color.y<0.;
    let blink=abs(s.z-v.color.y)<0.25;
    let detail=1.-smoothstep(5.,19.,distance);
    let uv=v.uv*2.-1.;
    let aspect=v.color.z;
    // A second reflector in wide headlamp clusters. A small lamp uses a
    // single bowl and a ridged fresnel backing behind the cover.
    let twin=head && aspect>1.82;
    let x=select(uv.x,abs(uv.x)*2.-1.,twin);
    let bowl=vec2f(x*clamp(select(aspect,aspect*0.5,twin),0.70,1.45),uv.y);
    let r2=dot(bowl,bowl);
    let rim=1.-smoothstep(0.025,0.18,abs(r2-0.64));
    let bulb=exp2(-10.*r2);
    let edge=1.-smoothstep(0.81,1.02,max(abs(uv.x),abs(uv.y)));
    let prismatic=0.5+0.18*cos(uv.x*71.)+0.32*sin(uv.y*34.+0.9*x*x);
    let ribs=mix(1.,0.78+0.41*prismatic,detail);
    let dyed=tail || amber;
    let reflector=mix(0.39,0.12+0.27*rim+0.48*bulb+0.19*edge,detail)*ribs;
    var tint=vec3f(0.87,0.91,0.98);
    if tail { tint=vec3f(0.66,0.009,0.007); }
    if amber { tint=vec3f(0.83,0.19,0.012); }
    let pigment=tint*reflector*(0.44+0.56*edge);
    let lens=mix(0.81,1.,smoothstep(0.27,0.82,facing));
    let focus=mix(0.86,0.115+2.1*bulb+0.34*rim+0.23*edge,detail);
    let facets=0.5+0.5*cos(uv.y*14.+0.65*uv.x*uv.x);
    let backing=mix(0.84,0.26+0.41*facets+0.65*bulb+0.19*rim,detail);
    var flux=vec3f(0.);
    if head {
        let on_axis=smoothstep(0.32,0.91,facing);
        flux=material.tint.rgb*(s.w*(1.1+1.38*on_axis)*focus);
    } else if tail {
        flux=vec3f(1.,0.010,0.002)*(0.50*s.w+3.0*smoothstep(0.014,0.22,s.x))*backing;
    } else if reverse && (s.y==1. || s.y==3.) {
        flux=vec3f(1.,0.87,0.69)*(2.05*focus);
    } else if amber && blink {
        flux=vec3f(1.,0.23,0.005)*3.45*backing;
    }
    let intensity=lens*ribs*(0.44+0.56*edge)*(1.-smoothstep(145.,190.,distance));
    return LensResponse(pigment,select(flux*intensity,vec3f(0.),failed),select(0.69,0.12,dyed));
}

@group(1) @binding(3) var previous_texture:texture_2d<f32>;
@fragment fn fs_main(v:Output)->Shaded{
    var tex=textureSampleBias(color_texture,color_sampler,v.uv,env.ranges.z);
    // Both views are fully populated and use the same anisotropic filtering.
    // Only the short transition after a mip promotion needs the second tap.
    if env.weather.w < material.stream.y {
        let previous=textureSampleBias(previous_texture,color_sampler,v.uv,env.ranges.z);
        tex=mix(previous,tex,smoothstep(material.stream.x,material.stream.y,env.weather.w));
    }
    let base=tex*material.tint*vec4f(v.color.rgb,foliage_alpha(v));
    let p=material.params;
    let eye=env.eye.xyz-v.world;
    let view=normalize(eye);
    let distance=length(eye);
    if v.coverage!=0u {
        let sample=u32(255.*lod_sample(v.clip.xy));
        if sample<(v.coverage&255u) || sample>=(v.coverage>>8u) {discard;}
    }
    let face=cross(dpdy(v.world),dpdx(v.world));
    var normal=select(face,v.normal,dot(v.normal,v.normal)>0.0001);
    normal=normalize(select(-normal,normal,dot(normal,view)>=0.));
    let geometric=normal;
    if p.w==16.75 {
        return Shaded(vec4f(emergency_lens(v,dot(normal,view)),1.),vec4f(normal,0.));
    }
    let rock=rock_weight(geometric);
    var skyVisibility=1.;
    let paving=p.w>=3. && p.w<=5.;
    let glass=p.w==2. || p.w==15.;
    var filmMask=1.;
    let plane=v.world.xz;
    let dx=dpdx(plane);
    let dy=dpdy(plane);
    let curvature=max(dot(dpdx(normal),dpdx(normal)),dot(dpdy(normal),dpdy(normal)));
    let leaves=p.w==17. || p.w==19.;
    let glazed=p.w>=31.;
    let detailed=surface_layer();
    if !glazed && !fitted_trunk() && base.a<select(0.025,0.42,leaves) {discard;}
    var albedo=base.rgb;
    var rough=p.y;
    var metal=p.x;
    var coat=p.z;
    let automotive=p.w==1.;
    var opacity=select(base.a,1.,fitted_trunk());
    var interior=vec3f(0.);
    if p.w==16.5 {
        let optics=civilian_lens(v,abs(dot(normal,view)),distance);
        albedo=optics.pigment;
        metal=optics.metal;
        interior=optics.emission;
    }
    if p.w>=21. && p.w!=30. {
        let facade=architecture(v,tex,normal,view,distance);
        normal=facade.normal;
        albedo=facade.color;
        metal=facade.metal;
        rough=facade.rough;
        interior=facade.interior;
        if glazed {opacity=1.;}
    }
    if leaves {
        // Authored vertex color already contains baked occlusion. Retain the
        // gradient but recover midtones before applying dynamic shadows.
        opacity=1.;
        albedo=autumn_leaf(albedo,env.grading)*select(2.35,1.85,p.w==19.);
        normal=normalize(normal+vec3f(0.,0.32,0.));
    } else if p.w==20. {
        // The original atlas retains its static autumn leaves, baked light
        // and transitions. Replace the low-frequency grass between them.
        let mat=textureSampleGrad(turf_map,color_sampler,plane*0.32,dx*0.32,dy*0.32);
        let turn=mat2x2f(0.8,0.6,-0.6,0.8);
        let coarse=textureSampleGrad(turf_map,color_sampler,turn*plane*0.117,turn*dx*0.117,turn*dy*0.117);
        let green=smoothstep(-0.028,0.018,tex.g-max(tex.r*0.84,tex.b*1.04));
        let keep=smoothstep(0.014,0.065,tex.r-1.29*tex.g);
        let weight=smoothstep(0.46,0.80,abs(normal.y))*green*(1.-keep);
        let tone=0.5+0.26*sin(plane.x*0.53+plane.y*0.24)+0.21*cos(plane.y*0.63);
        let meadow=mix(vec3f(0.042,0.076,0.013),vec3f(0.14,0.112,0.034),tone);
        let shade=clamp(dot(tex.rgb,vec3f(1.5,2.1,0.5))+0.42,0.48,1.24);
        albedo=mix(albedo,meadow*shade*(0.24+1.21*mat.b+0.47*coarse.b)*v.color.rgb*material.tint.rgb,weight*0.91);
        let slope=mat.xy-0.5+transpose(turn)*(coarse.xy-0.5)*0.46;
        normal=normalize(normal+vec3f(slope.x,0.,slope.y)*weight*0.84);
        rough=mix(rough,mat.w,weight);
    } else if p.w==18. && detailed==0 {
        let relief=textureSample(bark_map,color_sampler,v.uv*vec2f(1.6,2.4));
        let u=dpdx(v.uv);
        let w=dpdy(v.uv);
        let a=cross(dpdy(v.world),normal);
        let b=cross(normal,dpdx(v.world));
        let t=a*u.x+b*w.x;
        let bit=a*u.y+b*w.y;
        let slope=(relief.rg-0.5)*1.65;
        normal=normalize(normal+(t*slope.x+bit*slope.y)*inverseSqrt(max(1e-12,max(dot(t,t),dot(bit,bit)))));
        albedo*=1.65*clamp(0.32+relief.b*0.93+relief.a*0.31,0.3,1.45);
        rough=0.98-relief.b*0.19;
    }
    if rock>0. {
        let stone=rock_surface(v.world,geometric,tex.rgb,distance);
        normal=normalize(mix(normal,stone.normal,rock));
        albedo=mix(albedo,stone.color*rock_tint(v.color.rgb),rock);
        rough=mix(rough,stone.rough,rock);
        skyVisibility=mix(1.,stone.occlusion,rock);
    }
    if paving {
        // Top faces share one world-space projection across all road meshes.
        // On vertical curb returns project along the dominant face axis,
        // otherwise the height of the curb would sample a single texel row.
        let concrete=p.w==4.;
        let side=concrete && max(abs(face.x),abs(face.z))>abs(face.y);
        let alongZ=abs(face.x)>abs(face.z);
        let across=select(vec3f(1.,0.,0.),vec3f(0.,0.,1.),side && alongZ);
        let down=select(vec3f(0.,0.,1.),vec3f(0.,1.,0.),side);
        let uv=vec2f(dot(v.world,across),dot(v.world,down));
        let ux=vec2f(dot(dpdx(v.world),across),dot(dpdx(v.world),down));
        let uy=vec2f(dot(dpdy(v.world),across),dot(dpdy(v.world),down));
        let turn=mat2x2f(0.8,0.6,-0.6,0.8);
        let scale=select(0.31,0.45,concrete);
        let fine=textureSampleGrad(detail_map,color_sampler,uv*scale,ux*scale,uy*scale);
        let stone=textureSampleGrad(detail_map,color_sampler,turn*uv*0.136,turn*ux*0.136,turn*uy*0.136);
        // Distort the large repair outlines independently of the gravel.
        // A second, rotated weather field breaks up the long repeat on highways.
        let wear=textureSampleGrad(detail_map,color_sampler,
            uv*0.043+0.029*sin(uv.yx*0.197),ux*0.043,uy*0.043);
        let weather=wear.b;
        let age=0.64*weather+0.36*max(0.46,stone.b);
        let grain=(fine.a-0.5)*1.41+(stone.a-0.5)*0.85+(wear.a-0.5)*0.24;
        let cracks=max(1.-smoothstep(0.14,0.56,weather),
            (1.-smoothstep(0.10,0.51,stone.b))*smoothstep(0.58,0.78,weather));
        let patching=1.-smoothstep(0.53,0.71,age);
        let dust=smoothstep(0.755,0.865,age);
        // Lanes and crosswalks bake their pigment into the diffuse sheet.
        // Recover yellow and white separately from fallen rust-coloured leaves.
        let leaf=smoothstep(0.012,0.09,tex.r-1.78*tex.g);
        let paint=smoothstep(0.063,0.225,min(tex.r,tex.g))*(1.-leaf);
        let slope=(fine.rg-0.5)*0.68+transpose(turn)*(stone.rg-0.5)*0.39;
        let strength=select(1.-paint*0.45,0.54,concrete)*(1.-0.78*leaf);
        normal=normalize(normal+(across*slope.x+down*slope.y)*strength);
        filmMask=(1.-0.72*leaf)*(1.-0.56*cracks);
        if concrete {
            // Leave original slab borders and stains in place. Fine pitting and
            // embedded gravel read more strongly on the exposed curb faces.
            let pores=smoothstep(0.20,0.48,-grain);
            filmMask*=1.-0.63*pores;
            let mortar=1.+grain*0.47-0.19*pores-0.32*cracks-0.12*patching;
            albedo*=mix(mortar,1.,leaf)*(1.+vec3f(0.10,0.065,0.017)*dust);
            rough=clamp(0.917-grain*0.055+0.043*pores,0.865,0.98);
        } else {
            // In the native lane strips U spans a lane, with paint at the seam.
            // Intersections use wider sheets and have no preferred track axis.
            let dims=textureDimensions(color_texture);
            let lane=dims.y==8u*dims.x && p.w==3.;
            let trackDist=abs(abs(fract(v.uv.x)-0.5)-0.20);
            let tire=select(0.,1.-smoothstep(0.012,0.092,trackDist),lane)
                *(1.-paint)*(1.-smoothstep(28.,66.,distance))*(0.72+grain*0.34-0.38*patching);
            let binder=vec3f(0.060,0.059,0.057)*material.tint.rgb*v.color.rgb;
            let chips=smoothstep(0.195,0.52,-grain);
            // Draw the same asphalt beneath the longitudinal lane sheets and
            // the differently oriented junction sheets, keeping baked lighting.
            let pavement=mix(albedo,binder,0.54);
            let pigment=mix(albedo,pavement,0.05+0.72*chips);
            albedo=mix(pavement,pigment,paint);
            albedo*=max(0.18,1.+grain*strength)*(1.-0.74*cracks);
            albedo*=1.-0.32*patching-0.16*tire;
            albedo*=1.+vec3f(0.22,0.15,0.074)*dust*strength;
            albedo=mix(albedo,base.rgb,leaf);
            // Small changes in roughness cause large reflection differences at
            // grazing angles. Limit dry wheel polishing and patch gloss.
            rough=clamp(0.922+0.12*(max(age,0.50)-0.76)-0.043*paint-0.012*tire-0.072*grain,0.84,0.98);
            rough=mix(rough,0.98,cracks);
        }
    } else if automotive {
        // Preserve the livery's hue and coverage. Neutral flake paint carries
        // more conductor response than strongly pigmented base coats.
        let peak=max(max(albedo.r,albedo.g),albedo.b);
        let chroma=(peak-min(min(albedo.r,albedo.g),albedo.b))/max(peak,0.001);
        let pigment=smoothstep(0.18,0.85,chroma);
        // The atlas is opaque sRGB color, already decoded on sampling.
        // Estimate flake coverage separately from absorption by the dye.
        metal=mix(p.x,0.32,pigment);
        rough=mix(p.y,0.31,pigment);
        albedo=mix(albedo,vec3f(dot(albedo,vec3f(0.2126,0.7152,0.0722))),0.09*pigment);
        albedo*=mix(0.76,0.155,pigment);
    } else if glass {
        albedo=vec3f(0.009,0.014,0.017);
    } else if p.w==6. {
        // The source atlas contains reflector bowls, projector cores and
        // amber indicator facets. Separate them by transmittance and hue.
        let silver=smoothstep(0.03,0.48,min(tex.g,tex.b));
        metal=mix(0.22,0.88,silver);
        rough=mix(0.38,0.19,silver);
        albedo=mix(albedo,sqrt(albedo),silver*0.52);
    } else if p.w==7. {
        let ruby=saturate(tex.r-tex.g);
        metal=0.08;
        rough=mix(0.36,0.22,ruby);
        coat=0.92;
    } else if p.w==10. {
        albedo=clamp(albedo*0.42,vec3f(0.009),vec3f(0.058));
    } else if p.w==11. || p.w==14. {
        albedo*=select(0.58,0.055,p.w==14.);
    } else if p.w==12. {
        albedo=min(albedo*0.45,vec3f(0.055));
    } else if p.w==13. {
        albedo=mix(vec3f(0.12),vec3f(0.89,0.90,0.91),sqrt(saturate(albedo)));
    }

    if env.weather.y>0. && material.details.w<0. && p.w!=6. && p.w!=16.5 {
        if p.w==18. && detailed>=24 {
            let wood=fitted_wood(v,geometric,view,distance,detailed);
            albedo=wood.base;
            normal=wood.normal;
            rough=wood.rough;
            coat=wood.coat;
            skyVisibility=wood.sky;
            opacity=1.;
        } else if material.details.w == -102. {
            let water=water_surface(v,distance);
            normal=water.normal;
            rough=water.rough;
            coat=water.coat;
            metal=water.metal;
            albedo=water.base;
        } else if material.details.w == -101. {
            // Retroreflective lettering responds to the observer's headlamps.
            let white=smoothstep(0.21,0.62,min(tex.r,min(tex.g,tex.b)));
            let front=pow(max(0.,dot(normal,view)),6.);
            let reflect=front*headlights()*(1.-smoothstep(32.,125.,distance));
            interior+=tex.rgb*reflect*(0.25+white*0.93);
            rough=0.69;
        } else if material.details.w == -105. {
            // Preserve coloured signal artwork and the lamp's physical beam.
            let lens=smoothstep(0.10,0.61,max(max(tex.r,tex.g),tex.b));
            rough=mix(0.62,0.22,lens);
            if p.w==0. { interior+=tex.rgb*lens*(1.-daylight(env.sun.y))*1.65; }
        } else if material.details.w == -106. {
            let local=textureSampleLevel(color_texture,color_sampler,v.uv,1.).rgb;
            albedo+=clamp(tex.rgb-local,-tex.rgb*0.32,tex.rgb*0.32)*0.52;
            rough=0.46;
        } else if material.details.w == -107. {
            // Use object UVs to keep scuffs attached to a displaced prop.
            let uv=v.uv*2.4;
            let flecks=textureSampleGrad(finish_map,color_sampler,uv,dpdx(uv),dpdy(uv));
            albedo*=0.79+0.41*flecks.a;
            rough=clamp(rough+0.4*(flecks.b-0.5),0.42,0.96);
        } else if material.details.w == -108. {
            let uv=v.uv*2.;
            let cloth=textureSampleGrad(finish_map,color_sampler,uv,dpdx(uv),dpdy(uv));
            albedo*=0.79+0.43*cloth.b;
            rough=0.84;
            interior+=albedo*0.12*max(0.,dot(-normal,env.sun.xyz))*daylight(env.sun.y);
        } else if material.details.w == -109. {
            albedo=mix(albedo*0.52,vec3f(0.012,0.025,0.034),0.39);
            rough=0.17;
            coat=0.65;
        } else if material.details.w == -110. {
            let wrapped=smoothstep(-0.86,0.74,dot(-normal,env.sun.xyz));
            albedo*=vec3f(1.18,1.08,0.94);
            rough=0.87;
            interior+=albedo*wrapped*0.25*daylight(env.sun.y);
        } else if material.details.w == -111. {
            let emissive=smoothstep(0.16,0.56,min(tex.r,tex.g));
            interior+=vec3f(0.16,0.103,0.055)*emissive*(1.-daylight(env.sun.y));
        } else if material.details.w == -112. {
            let axis=select(v.world.x,v.world.z,abs(geometric.x)>abs(geometric.z));
            let uv=vec2f(axis,v.world.y)*0.67;
            let grain=textureSampleGrad(finish_map,color_sampler,uv,dpdx(uv),dpdy(uv));
            albedo*=0.82+0.35*grain.a;
            rough=clamp(rough+0.39*(grain.b-0.5),0.37,0.95);
        } else if material.details.w == -113. {
            // The same cutout carries shaded undersides and sunlit tips.
            // Derive a curled normal from the atlas so it moves with the branch.
            let uv=v.uv*3.5;
            let fold=textureSampleGrad(finish_map,color_sampler,uv,dpdx(uv),dpdy(uv));
            let close=1.-smoothstep(12.,53.,distance);
            let warmth=smoothstep(-0.02,0.055,tex.r-tex.g*1.08);
            let canopy=noise(v.world.xz*0.39+v.world.y*vec2f(0.13,-0.19));
            let sunlit=mix(vec3f(0.87,1.02,0.86),vec3f(1.41,1.06,0.66),warmth);
            albedo*=sunlit*mix(0.76,1.29,canopy)*(1.+close*(fold.a-0.5)*0.52);
            if material.details.x <= -7. {
                // The original cards had dark baked lighting. The new
                // sprays already contain sunlit tips and shaded stems.
                albedo*=vec3f(0.51,0.63,0.72);
                if material.details.x == -8. {
                    // Patchy overstory shade spans neighbouring boughs.
                    let gap=noise(v.world.xz*0.116+v.world.y*vec2f(0.023,-0.047));
                    albedo*=vec3f(1.,0.93,0.89)*mix(0.64,1.12,gap);
                    skyVisibility*=mix(0.73,1.,gap);
                }
            }
            let curl=vec3f(fold.r-0.5,fold.b-0.5,fold.g-0.5);
            normal=normalize(normal+close*0.68*(curl-normal*dot(normal,curl)));
            rough=mix(0.79,0.49,env.effects.w);
        } else if material.details.w == -114. {
            // Keep shoreline silhouettes and foam opacity from the source.
            let drift=env.wind.w*vec2f(0.067,-0.044);
            let streak=v.uv*vec2f(4.,2.)+drift;
            let bubbles=textureSampleGrad(detail_map,color_sampler,streak,dpdx(streak),dpdy(streak));
            let foam=smoothstep(0.32,0.83,bubbles.a);
            albedo*=vec3f(0.88,0.98,1.03)*(0.72+0.57*foam);
            rough=mix(0.24,0.61,foam);
            coat=0.48*(1.-foam);
        } else if material.details.w == -115. {
            // Distant towers share tiny source maps. Give their curtain
            // walls a consistent floor height and filter down to a tint
            // as a bay approaches one pixel on the horizon.
            let axis=select(v.world.x,v.world.z,abs(geometric.x)>abs(geometric.z));
            let bay=vec2f(axis/3.2,v.world.y/3.68);
            let width=clamp(fwidth(bay),vec2f(0.015),vec2f(1.));
            let visible=(1.-smoothstep(0.27,0.92,max(width.x,width.y)))
                        *(1.-smoothstep(0.16,0.45,abs(geometric.y)));
            let extent=vec2f(0.391,0.31);
            let pane=1.-smoothstep(extent-width*0.5,extent+width*0.5,abs(fract(bay)-0.5));
            let room=hash(floor(bay));
            let glazing=visible*pane.x*pane.y;
            let light=smoothstep(0.81,0.89,room)*(1.-daylight(env.sun.y));
            albedo=mix(albedo,albedo*vec3f(0.32,0.42,0.53)+vec3f(0.016,0.023,0.035),glazing);
            rough=mix(0.81,0.36,glazing);
            interior+=vec3f(0.40,0.272,0.139)*glazing*light;
        } else if (material.details.w>=-14. || industrial_surface()) && distance<155. && env.weather.z>0. {
            let city=surface_scan(v,tex,geometric,distance,CitySample(albedo,normal,rough,metal,skyVisibility,coat));
            albedo=city.base;
            normal=city.normal;
            rough=city.rough;
            metal=city.metal;
            skyVisibility=city.sky;
            coat=city.coat;
        }
    }
    if detailed>=28 && distance<76. {
        let wall=weathered_surface(v,tex,geometric,distance,detailed,CitySample(albedo,normal,rough,metal,skyVisibility,coat));
        albedo=wall.base;
        normal=wall.normal;
        rough=wall.rough;
        skyVisibility=wall.sky;
    }
    var coatWidth=select(0.19,0.12,automotive);
    var water=0.;
    var pool=0.;
    var droplet=0.;
    let retention=material.stream.w;
    if material.stream.z>0. && env.effects.w>0. {
        let facing=clamp(0.42+0.58*geometric.y-dot(geometric.xz,env.rain.wind.xy)*0.033,0.,1.);
        let samplePoint=select(v.world+geometric*0.42,v.world,retention>0.);
        var damp=surface_film(samplePoint)*facing;
        if damp>0. {
            if retention>0. {
                // Interpolated curb normals can point up on a vertical riser.
                // Test the face too, before applying either detail normal map.
                let up=min(geometric.y,abs(face.y)*inverseSqrt(max(dot(face,face),1e-16)));
                pool=standing_water(v.world,up,min(damp,env.rain.state.z)*retention);
                damp*=0.69+0.31*noise(plane*1.68);
            }
            water=max(damp,pool);
            let rail=select(0.,saturate(metal/0.62),material.details.w==RAIL_BED);
            let layer=wet_layer(material.stream.z,rough,damp,filmMask*skyVisibility,pool,rail);
            albedo*=layer.tint;
            rough=layer.rough;
            coatWidth=mix(coatWidth,layer.width,select(1.,smoothstep(0.,0.22,water),coat>0.));
            coat=max(coat,layer.coat);
            // Preserve grain and scanned normals outside actual pools.
            if pool>0. {normal=normalize(mix(normal,geometric,pool*0.90));}
            if retention>0. && distance<23. && env.rain.state.x>0. && geometric.y>0.8 {
                let rings=ripples(plane*1.85);
                let amp=(0.013*layer.coat+0.059*pool)*(1.-smoothstep(9.,23.,distance));
                normal=normalize(normal+vec3f(rings.x,0.,rings.y)*amp);
            }
        }
    } else if (automotive || glass) && env.rain.drops.x>0. {
        let film=env.rain.drops.x;
        coatWidth*=1.-0.23*film;
        rough*=1.-0.16*film;
        if distance<12. {
            let beads=beaded_panel(v.world,normal,glass,film*(1.-smoothstep(4.,12.,distance)));
            normal=beads.xyz;
            droplet=beads.w;
        }
    } else if env.effects.w>0. && (p.w==0. || p.w>=17.) && material.details.w != -102. {
        let facing=clamp(0.42+0.58*geometric.y-dot(geometric.xz,env.rain.wind.xy)*0.033,0.,1.);
        let damp=surface_film(v.world+geometric*0.42)*facing;
        rough*=1.-0.23*damp;
        albedo*=1.-0.16*damp;
        coat=max(coat,damp*0.22);
    }
    let sun=env.sun.xyz;
    let day=daylight(sun.y);
    let nv=max(0.015,dot(normal,view));
    let f0=mix(vec3f(select(0.04,0.035,paving)),albedo,metal);
    // Broaden the NDF when the pixel spans a large range of normals.
    let variance=min(0.045,curvature*0.12);
    let r=sqrt(rough*rough+variance);
    let rc=sqrt(coatWidth*coatWidth+variance);
    // The thin water-air interface has its own Fresnel response. Retain
    // the original base F0, including the coloured return of bare metal.
    let filmBlend=smoothstep(0.,0.22,water);
    let outerF0=mix(0.04,0.0204,select(filmBlend,1.,paving));
    let finish=Finish(albedo*(1.-metal)/3.14159,f0,r,coat,rc,outerF0);
    var fv=coat*fresnel(vec3f(outerF0),nv).x;
    if water>0. {
        fv=mix(fv,coat*integrated_ggx(vec3f(outerF0),rc,nv).x,filmBlend);
    }
    let visibility=sun_visibility(v.world,normal,false);
    var sunlight=sun_color(sun.y)*env.sun.w*smoothstep(0.,0.32,sun.y);
    if paving || p.w>=17. {
        var gain=scenery_gain(env.grading,paving);
        // Classic's dry pavement boost can overwhelm the water film at
        // grazing angles. Let the underlying wet BRDF carry the glints.
        if paving && water>0. && env.grading.y>0. {
            let grazing=smoothstep(0.,0.78,env.grading.w);
            gain=mix(gain,vec3f(1.),grazing*smoothstep(0.,0.42,water));
        }
        sunlight*=gain;
    }
    let direct=layered_brdf(finish,normal,view,sun,0.)*sunlight*5.2*visibility;
    let hemi=mix(vec3f(0.38,0.34,0.31),vec3f(0.78,0.92,1.15),normal.y*0.5+0.5);
    let ambient=hemi*mix(vec3f(0.235,0.33,0.5),vec3f(0.86),day)*env.control.x;
    let reflected=reflect(-view,normal);
    // The analytic sun disk is already integrated by the direct GGX lobe.
    let sky=mix(vec3f(0.08,0.066,0.06)*(0.12+day),min(atmosphere(reflected,sun),vec3f(1.55)),smoothstep(-0.14,0.25,reflected.y));
    let gloss=(1.-r)*(1.-r);
    var environment=sky;
    var baseRadiance=sky;
    let captured=env.effects.x>0.5 && env.control.y>0.;
    var irradiance=ambient;
    if automotive && captured {
        environment=painted_radiance(probe,color_sampler,reflected,sun,env.eye.xz,rc);
        // Convolve the flake lobe over a wider cone than the lacquer.
        let dominant=normalize(mix(reflected,normal,r*r));
        baseRadiance=painted_radiance(probe,color_sampler,dominant,sun,env.eye.xz,r);
        let bounce=painted_radiance(probe,color_sampler,normal,sun,env.eye.xz,0.92);
        irradiance=mix(ambient,bounce*env.control.x,0.32);
    } else if env.effects.x>0.5 && (gloss>0.10 || coat>0.1) && env.control.y>0. {
        let mip=filmBlend*log2(max(1.,0.5*f32(textureDimensions(probe,0).x)*rc*rc));
        let local=textureSampleLevel(probe,color_sampler,reflected,mip);
        // The filtered cube stores premultiplied radiance and sky coverage.
        environment=mix(mix(sky,local.rgb,local.a),local.rgb+sky*(1.-local.a),filmBlend);
        baseRadiance=environment;
        // Integrate the broader base lobe separately. The lacquer keeps
        // the sharp silhouette of buildings and the horizon.
        if metal>0.18 && !glass {
            let axis=select(vec3f(0.,1.,0.),vec3f(1.,0.,0.),abs(reflected.y)>0.96);
            let tangent=normalize(cross(axis,reflected));
            let bitangent=cross(reflected,tangent);
            let spread=r*r*0.86;
            var taps=vec4f(0.);
            for(var i=0;i<4;i++){
                let d=select(tangent,bitangent,i>1)*select(-spread,spread,i%2==0);
                taps+=textureSampleLevel(probe,color_sampler,reflected+d,mip);
            }
            baseRadiance=(environment*2.+taps.rgb+sky*(4.-taps.a))/6.;
        }
    }
    if glazed && rough<0.56 {
        // Camera-centred probes miss part of the opposite street at a
        // vertical pane. Approximate that missing diffuse sky reflection.
        let horizon=smoothstep(-0.26,0.34,reflected.y);
        let fill=mix(vec3f(0.085,0.092,0.11),vec3f(0.52,0.73,0.94),horizon);
        baseRadiance=mix(baseRadiance,fill*day,day*(1.-smoothstep(0.2,0.56,rough))*0.43);
    }
    if env.rain.state.y>0. {
        let overcast=storm_horizon(sun);
        let strength=env.rain.state.y*smoothstep(-0.04,0.36,reflected.y);
        environment=mix(environment,overcast,0.60*strength);
        baseRadiance=mix(baseRadiance,overcast,0.31*strength);
    }
    let viewF=f0+(max(vec3f(1.-r),f0)-f0)*pow(1.-nv,5.);
    let outerReflection=fv*mix(1.-rc,1.,filmBlend);
    let specWeight=(viewF*gloss*(1.-fv)+outerReflection)*env.control.y;
    let indirect=(baseRadiance*viewF*gloss*(1.-fv)+environment*outerReflection)*env.control.y;
    var color=direct+(ambient*albedo*(1.-metal*0.80)*(1.-fv)+indirect)*skyVisibility;
    if leaves {
        if material.details.w == -113. && material.details.x <= -7. {
            // A spray represents hundreds of differently oriented leaves.
            // A coherent GGX highlight across it reads as a sheet of glass.
            let wrap=clamp((dot(normal,sun)+0.27)/1.27,0.,1.);
            let broad=albedo*sunlight*(1.49*wrap*visibility);
            let sheen=mix(0.08,0.29,env.effects.w)*smoothstep(0.02,0.54,nv);
            color=mix(broad,direct,sheen)+(ambient*albedo+indirect*sheen)*skyVisibility;
        }
        // Thin leaf transmission plus wrapped diffuse from adjacent leaves.
        let back=max(0.,-dot(normal,sun));
        let forward=pow(max(0.,dot(-view,sun)),4.);
        let transmitted=(0.28+0.84*back+0.94*forward)*mix(0.16,1.,visibility);
        color+=albedo*sunlight*vec3f(1.,0.84,0.55)*transmitted;
    }
    var reflectionWeight=dot(specWeight,vec3f(0.2126,0.7152,0.0722));
    if material.details.w == -113. && material.details.x <= -7. {
        reflectionWeight*=0.1;
    }
    if automotive {
        let lacquer=coat*integrated_ggx(vec3f(0.04),rc,nv).x;
        let flakes=integrated_ggx(f0,r,nv);
        // View transmission and a hemispherical average on the incoming path.
        let transmission=(1.-lacquer)*(1.-0.09*coat);
        let pigment=albedo*(1.-metal)*irradiance*(1.-flakes);
        color=direct+transmission*(pigment+baseRadiance*flakes*env.control.y)
            +environment*lacquer*env.control.y;
        // Negative tags the clear coat for differential SSR in the resolve.
        reflectionWeight=-lacquer*env.control.y;
        // Preserve the paint mask even with reflections disabled (negative zero
        // compares equal to zero). The resolve skips SSR in that case.
        if env.grading.x>0. && env.control.y==0. {reflectionWeight=-1.;}
    }
    let lamps=local_lighting(v.world,normal,view,finish);
    color+=lamps+interior;
    if glass {
        // Blend an absorbing pane over the actual interior, retaining the
        // full front-surface reflection in a straight-alpha pass.
        let reflectance=fresnel(vec3f(0.042),nv).x;
        let absorption=select(0.82,0.08,p.w==15.);
        opacity=1.-(1.-reflectance)*pow(1.-absorption,1./max(0.5,nv));
        color=albedo*ambient+(environment*reflectance*env.control.y+direct+lamps)/opacity;
    }
    if p.w>=3. && p.w<=5. {
        for(var i=0;i<4;i++) {
            let center=env.contact[2*i];
            if center.w==0. {break;}
            let axis=env.contact[2*i+1];
            let delta=v.world-center.xyz;
            let local=vec2f(dot(delta.xz,axis.zx*vec2f(1.,-1.)),dot(delta.xz,axis.xz));
            let margins=abs(local)-vec2f(center.w*0.82,axis.w*0.79);
            let d=length(max(margins,vec2f(0.)))+min(max(margins.x,margins.y),0.);
            color*=1.-0.84*(1.-smoothstep(-0.07,0.58,d))*(1.-smoothstep(0.8,1.8,abs(delta.y)));
        }
        if distance<26. {
            for(var i=0;i<16;i++) {
                let tire=env.tires[i];
                if tire.w==0. {break;}
                let offset=(v.world-tire.xyz)/tire.w;
                let occlusion=(1.-smoothstep(0.1,1.4,length(offset.xz)))
                    *(1.-smoothstep(0.8,1.65,abs(offset.y)));
                color*=1.-0.88*occlusion;
            }
        }
    }
    if p.w==6. {
        let flux=projector_flux(tex,v.uv);
        color+=vec3f(0.86,0.96,1.05)*headlights()*flux;
    }
    if p.w==7. {
        // Keep the clear reverse-light strip and black partitions unlit.
        let red=smoothstep(0.015,0.26,tex.r-max(tex.g,tex.b));
        let flux=red*(0.16+tex.r*0.92);
        color+=vec3f(1.,0.018,0.004)*flux*(headlights()*0.64+v.brake*2.4);
    }
    if p.w==8. {color+=vec3f(6.,3.6,1.4)*(1.-day)*smoothstep(0.05,0.45,tex.r);}
    if p.w==8.5 {color+=park_glass(v,tex.r,day);}
    if p.w==9. {color+=base.rgb*3.2*(1.-day);}
    if p.w==16. {color=vec3f(9.,7.6,5.8);}
    var haze=1.-exp(-max(0.,distance-18.)*0.00094);
    var scatter=atmosphere(-view,sun)*0.42;
    if env.weather.y>0. && distance>28. {
        let horizon=1.-smoothstep(0.,0.42,abs(view.y));
        let backlit=pow(max(0.,dot(-view,sun)),5.);
        let mist=(0.0008+0.00056*horizon);
        haze=mix(haze,1.-exp(-max(0.,distance-28.)*mist),smoothstep(28.,120.,distance));
        scatter+=vec3f(0.067,0.049,0.024)*day*horizon*(0.56+backlit);
    }
    color=mix(color,scatter,haze*env.ranges.w);
    // Reserve a distinct tag for the film so its SSR budget can be tuned
    // independently and reflected light doesn't erase road markings.
    if water>0. && env.control.y>0. {
        if retention>0. {
            reflectionWeight=2.+outerReflection*water_ray(pool,rc)*env.control.y;
        } else {
            reflectionWeight*=1.-filmBlend*smoothstep(0.18,0.47,min(r,rc));
        }
    }
    if droplet>0. {
        color+=droplet*(0.014+0.038*day)*vec3f(0.78,0.91,1.);
    }
    return Shaded(vec4f(color,opacity),vec4f(normal,reflectionWeight));
}

@fragment fn fs_particle(v:Output)->Shaded{
    var uv=v.uv;
    // Native track barrier texture phase (6bc660/6bc6a0 -> 4fd2c0).
    // The sampler repeats, including for negative signed U increments.
    let anim=material.details;
    if anim.w==2. && anim.z>0. {
        uv+=floor(env.wind.w/anim.z)*anim.xy;
    } else if anim.w==1. && anim.z>0. {
        uv+=env.wind.w*anim.xy;
    }
    return Shaded(textureSample(color_texture,color_sampler,uv)*material.tint*v.color,vec4f(0.));
}
