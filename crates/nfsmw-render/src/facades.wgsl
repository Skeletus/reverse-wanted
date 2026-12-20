// The optional extension is appended in Cladding order. A renderer using
// only the original scan library never addresses the extra layers.
fn custom_facades()->bool {
    return env.weather.y>0. && textureNumLayers(city_color)>=24u;
}

fn use_dressed_wall(kind:f32)->bool {
    // Keep pipework, fences and guardrails on their own metal shader.
    return custom_facades() && kind>=21. && kind<=29. && kind!=28. &&
        (kind!=26. || material.details.w == -8.) && material.details.w<0.;
}

fn facade_backdrop(v:Output, n:vec3f, view:vec3f, offset:vec2f, store:bool, dusk:f32)->vec3f {
    let layoutId=material.details.x;
    let uv=fract(v.uv);
    if layoutId == -6. {
        // The greenhouse panes each span the entire atlas, V pointing up.
        // Project beds behind the glass and leave the condensation on it.
        let axis=normalize(vec3f(n.z,0.,-n.x)+vec3f(0.00001,0.,0.));
        let along=dot(v.world,axis);
        let point=vec2f(along,v.world.y);
        let rear=point-vec2f(dot(view,axis),view.y)*0.57/max(0.36,dot(n,view));
        let light=0.39+0.61*smoothstep(0.,1.,uv.y);
        let shoots=noise(rear*vec2f(3.3,1.65))*0.51+noise(rear*9.)*0.32+noise(rear*28.)*0.17;
        let shade=smoothstep(0.23,0.64,shoots+0.35-0.76*(uv.y+offset.y));
        let foliage=mix(vec3f(0.018,0.023,0.011),vec3f(0.094,0.125,0.043),shoots);
        let sky=vec3f(0.22,0.285,0.29)*light;
        let glass=mix(sky,foliage,shade);
        let border=min(uv,1.-uv);
        let edge=min(border.x,border.y);
        let mist=0.08+0.12*noise(point*vec2f(34.,3.7))+0.27*(1.-smoothstep(0.,0.17,edge));
        let finish=mix(glass,vec3f(0.139,0.175,0.166),mist);
        return finish*(0.54+0.46*smoothstep(0.,0.06,edge))*(1.-0.92*dusk);
    }
    let size=vec2f(textureDimensions(color_texture));
    let grid=max(vec2f(1.),round(size/vec2f(105.,114.)));
    var center=(floor(uv*grid)+0.5)/grid;
    var extent=1./grid;
    if layoutId==1. {
        // A double sash looks into one room, not two copies of its interior.
        center=vec2f(select(64.,180.,uv.x>0.49),111.)/256.;
        extent=vec2f(47.,68.)/256.;
    } else if layoutId==2. {
        let door=abs(uv.x-0.5)<0.18;
        center=vec2f(select(select(40.,216.,uv.x>0.5),128.,door),select(73.,78.,door))/size;
        extent=select(vec2f(68.,70.),vec2f(88.,88.),door)/size;
    }
    let unit=hash(floor(v.uv)+floor(center*size)+vec2f(41.,19.));
    let industrial=layoutId == -3.;
    let home=layoutId == -2. || layoutId==1.;
    let row=select(select(1.,2.,industrial || (!home && unit>0.53)),0.,store);
    var col=floor(hash(center+floor(v.uv)*vec2f(3.1,5.7))*3.);
    if industrial {col=1.;}
    if store {
        // Keep the merchandise consistent within a storefront. Map a pair of
        // joined shop windows to complementary views instead of repeating it.
        // This mixed blue-awning atlas also tiles across pairs of adjacent
        // quads. Its UV integer changes in the middle of a display.
        col=select(floor(hash(floor(v.uv)+vec2f(0.42,7.37))*3.),1.,layoutId==2.);
    }
    let window=(uv-center)/extent;
    // Project the rear wall into the opening. Outside the rear rectangle
    // the ray meets the dimmer left/right reveal, ceiling or floor.
    var behind=(window+offset*select(1.38,1.06,store)/extent)*0.74;
    if layoutId==2. {
        let panel=select(-1.,1.,uv.x>0.5);
        behind.x=behind.x*0.58+panel*select(0.212,0.,abs(uv.x-0.5)<0.18);
    }
    let edge=max(abs(behind.x),abs(behind.y));
    let side=smoothstep(0.435,0.49,edge);
    let wall=clamp(behind+0.5,vec2f(0.043),vec2f(0.957));
    let coord=(vec2f(col,row)+wall)/3.;
    let ddx=dpdx(v.uv)*0.74/(3.*extent);
    let ddy=dpdy(v.uv)*0.74/(3.*extent);
    let room=textureSampleGrad(city_color,color_sampler,coord,21,ddx,ddy).rgb;
    let ceiling=select(vec3f(0.21,0.135,0.086),vec3f(0.041,0.032,0.021),behind.y>0.);
    let reveal=mix(room,ceiling,0.63)*0.43;
    let light=select(mix(0.021,0.15+0.47*dusk,smoothstep(0.20,0.60,unit)),0.39+0.53*dusk,store)
             *select(1.,0.36,industrial || (layoutId==2. && abs(uv.x-0.5)<0.18));
    let transmission=1.-fresnel(vec3f(0.058),max(0.,dot(n,view))).x;
    let cover=select(1.-0.26*smoothstep(0.26,0.61,cos((window.y+offset.y)*104.)),1.,store);
    return mix(room,reveal,side)*light*transmission*cover;
}

fn dressed_wall(v:Output, tex:vec4f, n:vec3f, kind:f32, glazed:bool, dist:f32, old:WallSample)->WallSample {
    let index=i32(kind)-7;
    // Each span is in metres and matches tools/environment-facades.json.
    var periods=array<vec2f,9>(vec2f(2.24,2.08),vec2f(3.84,2.88),vec2f(3.6),vec2f(2.72,2.4),
        vec2f(3.6,2.16),vec2f(2.4,3.2),vec2f(0.76),vec2f(3.),vec2f(4.8,2.4));
    let span=periods[index-14];
    let top=abs(n.y)>0.75;
    let width=select(vec3f(0.,0.,1.),vec3f(1.,0.,0.),abs(n.z)>abs(n.x) || top);
    let down=select(vec3f(0.,-1.,0.),vec3f(0.,0.,1.),top);
    // Smooth normals vary across walls. Only use them for lighting, since
    // multiplying them by a large world coordinate distorts the pattern.
    let across=normalize(width-n*dot(n,width));
    let along=normalize(down-n*dot(n,down));
    let point=vec2f(dot(v.world,width),dot(v.world,down));
    let uv=select(point/span,v.uv*1.65,kind==24.);
    let dx=dpdx(uv);
    let dy=dpdy(uv);
    let pigment=textureSampleGrad(city_color,color_sampler,uv,index,dx,dy).rgb;
    let relief=textureSampleGrad(city_normal,color_sampler,uv,index,dx,dy).rg*2.-1.;
    let orm=textureSampleGrad(city_orm,color_sampler,uv,index,dx,dy).rgb;
    let source=textureSampleLevel(color_texture,color_sampler,v.uv,2.75);
    let near=1.-smoothstep(72.,182.,dist);
    let light=vec3f(0.2126,0.7152,0.0722);
    let local=dot(tex.rgb,light);
    let nearbyGlass=textureSampleLevel(color_texture,color_sampler,v.uv,1.55).a;
    let mask=select(0.,max(smoothstep(0.045,0.25,tex.a),smoothstep(0.065,0.29,nearbyGlass)),glazed);
    let trim=1.-smoothstep(0.003,0.016,local);
    let wet=detail_film(v.world+n*0.42);
    let variation=0.97+0.13*noise(point*vec2f(0.39,0.14))+0.075*noise(point*0.19);
    let tint=clamp(sqrt(v.color.rgb*1.7),vec3f(0.29),vec3f(1.24));
    let detail=clamp(pigment/max(vec3f(0.016),textureSampleLevel(city_color,color_sampler,vec2f(0.5),index,9.).rgb),vec3f(0.14),vec3f(3.1));
    var paint=source.rgb*tint*detail;
    var weight=0.72;
    var depth=0.64;
    if kind==21. {
        let red=smoothstep(0.002,0.038,source.r-source.g*1.07);
        let fire=mix(source.rgb*detail,pigment,red*0.88);
        paint=fire*tint;
        weight=0.63+red*0.37;
        depth=0.95;
    } else if kind==22. {
        paint=mix(source.rgb*detail,pigment,0.39)*tint;
        weight=0.91;
    } else if kind==23. {
        // Painted sheets may also contain doors and decorative artwork.
        paint=mix(old.color,paint,0.42)*mix(vec3f(1.),detail,0.65);
        weight=0.76;
        depth=0.46;
    } else if kind==24. {
        paint=mix(pigment,source.rgb*detail,0.42)*tint;
        weight=0.95;
    } else if kind==25. {
        paint=mix(old.color,source.rgb*tint,0.42)*detail;
        weight=0.82;
    } else if kind==26. {
        paint=mix(paint,pigment*tint,0.30);
        weight=0.87;
    } else if kind==27. {
        paint=old.color*detail;
        weight=0.90;
        depth=0.33;
    } else if kind==29. {
        paint=mix(old.color,paint,0.64)*mix(vec3f(1.),detail,0.34);
        weight=0.79;
    }
    let layoutId=material.details.x;
    if layoutId==1. {
        paint=mix(paint,pigment*tint*vec3f(0.78,0.92,0.98),0.88);
        weight=1.;
        let y=fract(v.uv.y)*256.;
        weight*=smoothstep(7.,10.,min(abs(y-31.),abs(y-197.)));
        let x=fract(v.uv.x)*256.;
        let frame=min(reveal(vec2f(x,y),vec2f(64.,110.),vec2f(24.,38.)),
                      reveal(vec2f(x,y),vec2f(180.,110.),vec2f(25.,38.)));
        weight*=smoothstep(-1.,1.,frame);
        // The three basement lights on this sheet have no glass alpha.
        // Preserve their recessed grilles plus the roof and foundation bands.
        let cell=abs(fract((x-1.)/85.)-0.5)*85.;
        let grille=max(cell-22.,abs(y-224.)-15.);
        weight*=smoothstep(-1.,1.5,grille)*smoothstep(40.,46.,y)*(1.-smoothstep(236.,241.,y));
    }
    if layoutId==5. {
        let y=fract(v.uv.y)*256.;
        weight*=smoothstep(12.,18.,y)*(1.-smoothstep(231.,238.,y));
    }
    let amount=near*weight*(1.-max(mask,0.94*trim));
    let grain=across*relief.x-along*relief.y;
    let normal=normalize(mix(old.normal,n+grain*depth,amount));
    let base=paint*variation*orm.r*(1.-0.18*wet);
    let rough=clamp(orm.g*(1.-0.32*wet),0.23,0.99);
    return WallSample(mix(old.color,base,amount),normal,mix(old.rough,rough,amount),mix(old.metal,orm.b,amount),old.interior);
}
