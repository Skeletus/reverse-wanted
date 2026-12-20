// Cladding channels 21–29. The same finishes at 31–39 carry an opaque
// facade's original reflectivity mask in the primary texture's alpha.
struct WallSample {
    color:vec3f, normal:vec3f, rough:f32, metal:f32, interior:vec3f,
}

// Signed distance to a rectangular reveal in the original atlas, in
// source texels. Filter the edges at the projected pixel footprint.
fn reveal(p:vec2f,center:vec2f,halfSize:vec2f)->f32 {
    let d=abs(p-center)-halfSize;
    return max(d.x,d.y);
}

// Panes retain their original muntins and display artwork. Look through the
// opening at a recessed second layer. Depth and UV orientation come from the
// surface derivatives, so mirrored shops and angled walls work identically.
fn window_light(v:Output,tex:vec4f,n:vec3f,view:vec3f,store:bool,near:f32)->vec3f {
    let dx=dpdx(v.world);
    let dy=dpdy(v.world);
    let a=cross(dy,n);
    let b=cross(n,dx);
    let det=dot(dx,a);
    let scale=sign(det)/max(1e-9,abs(det));
    let du=dpdx(v.uv);
    let dv=dpdy(v.uv);
    let ray=-view*select(0.26,0.52,store)/max(0.4,dot(view,n));
    let offset=(du*dot(ray,a)+dv*dot(ray,b))*scale;
    let rear=textureSampleGrad(color_texture,color_sampler,v.uv+offset,du,dv);
    let recess=mix(tex.rgb,rear.rgb,0.54*near*smoothstep(0.04,0.29,rear.a));
    let dusk=1.-smoothstep(-0.10,0.32,env.sun.y);
    let unit=hash(floor(v.uv)+vec2f(45.2,19.3));
    let occupied=select(smoothstep(0.24,0.63,unit),1.,store);
    let room=select(0.003+0.21*occupied*dusk,0.085+0.31*dusk,store);
    let light=mix(vec3f(1.,0.46,0.19),vec3f(1.,0.76,0.53),select(unit,0.48,store));
    let detail=clamp(recess*22.,vec3f(0.02),vec3f(1.65));
    // Blinds are fixed to the room side, behind the display plane.
    let y=(v.world.y+ray.y*0.54);
    var glow=0.12+detail*1.25;
    if store {
        // The upper display rail, recessed downlights and back wall are at
        // different depths. Keep the original signs visible at the front.
        let along=select(vec2f(1.,0.),vec2f(0.,1.),abs(n.x)>abs(n.z));
        let u=dot(v.world.xz,along);
        let back=u+dot(ray.xz,along);
        let height=fract(v.uv.y+offset.y*0.42);
        let bay=abs(fract(back*0.71)-0.5);
        let beam=exp(-bay*bay/(0.009+0.12*height*height));
        let cone=beam*smoothstep(0.15,0.33,height)*(1.-smoothstep(0.44,1.,height));
        let post=smoothstep(0.473,0.489,bay);
        let lamp=max(0.,1.-length(vec2f(bay*16.,(height-0.30)*95.)));
        let entry=material.details.x==2. && abs(fract(v.uv.x)-0.5)<0.18;
        let shelf=select(1.-smoothstep(0.005,0.015,abs(fract(v.uv.y+offset.y*0.15)-0.72)),0.,entry);
        let display=(0.36+1.24*cone)*(1.-post*0.8)*(1.-shelf*0.74);
        glow=mix(glow,glow*display+vec3f(0.32*cone+lamp*4.),near)*select(1.,0.32,entry);
        if env.weather.y>0. {
            // The display cases sit in front of a separate illuminated back
            // wall. The two ray offsets produce parallax on angled approaches.
            let depth=fract((v.uv+offset*1.65)*vec2f(2.,1.));
            let frame=abs(depth.x-0.5);
            let ceiling=1.-smoothstep(0.24,0.255,depth.y);
            let lampRow=exp(-60.*abs(depth.y-0.227))*smoothstep(0.015,0.08,0.41-frame);
            let rearPanel=mix(vec3f(0.25,0.19,0.14),vec3f(0.16,0.17,0.16),unit);
            let warmWall=rearPanel*(0.55+1.45*cone)*(1.-0.7*ceiling);
            let caseUV=fract((v.uv+offset*0.64)*vec2f(2.,1.));
            let rows=(caseUV.y-0.46)*6.5;
            let slot=caseUV.x*11.;
            let rnd=hash(vec2f(floor(slot),floor(rows))+floor(v.uv)*4.);
            let lip=1.-smoothstep(0.045,0.095,abs(fract(rows)-0.5));
            let item=smoothstep(0.045,0.12,fract(slot))*(1.-smoothstep(0.68,0.81,fract(slot)))
                *smoothstep(0.01+rnd*0.37,0.09+rnd*0.37,fract(rows+0.5));
            let art=mix(vec3f(0.04,0.055,0.038),vec3f(0.64,0.27,0.09),rnd);
            let objects=mix(warmWall,art,item*0.89);
            let counter=smoothstep(0.50,0.51,caseUV.y)*(1.-smoothstep(0.84,0.86,caseUV.y));
            var displayLight=mix(warmWall,objects*(1.-lip*0.91),counter);
            displayLight+=vec3f(1.,0.78,0.47)*lampRow*2.9;
            let mullion=smoothstep(0.465,0.478,frame);
            displayLight*=1.-mullion*0.89;
            glow=mix(glow,displayLight*1.55+glow*0.21,near*select(0.86,0.29,entry));
        }
    } else {
        glow*=1.-0.36*near*smoothstep(0.38,0.63,cos(y*41.));
    }
    let through=1.-fresnel(vec3f(0.04),dot(n,view)).x;
    let original=through*room*light*glow;
    if custom_facades() && near>0. && material.details.x != -5. {
        let depth=facade_backdrop(v,n,view,offset,store,dusk);
        return mix(original,depth,near*0.95);
    }
    return original;
}

fn architecture(v:Output,tex:vec4f,n:vec3f,view:vec3f,dist:f32)->WallSample {
    let params=material.params;
    let glazed=params.w>=31.;
    let kind=select(params.w,params.w-10.,glazed);
    let store=kind==28.;
    let near=1.-smoothstep(22.,74.,dist);
    // Recover color compressed by the authored vertex lighting. Dark recesses
    // retain their occlusion and sunlit plaster retains exposure headroom.
    let tint=material.tint.rgb*sqrt(max(v.color.rgb,vec3f(0.)))*1.35;
    var albedo=tex.rgb*tint;
    var normal=n;
    var rough=params.y;
    var metal=params.x;
    var inside=vec3f(0.);
    if v.color.a<0. {
        return WallSample(v.color.rgb,n,0.83,0.,inside);
    }
    var pane=0.;
    if glazed {
        pane=smoothstep(0.05,0.305,tex.a);
        if pane>0.001 {
            inside=window_light(v,tex,n,view,store,near)*pane;
        }
    }
    if near>0. {
        // Continuous metric sampling across mesh and UV seams. Project the
        // dominant face, including horizontal copings and sloped roofs.
        let axis=abs(n);
        let top=axis.y>max(axis.x,axis.z);
        let t=select(vec3f(1.,0.,0.),vec3f(0.,0.,1.),axis.x>axis.z && !top);
        let b=select(vec3f(0.,1.,0.),vec3f(0.,0.,1.),top);
        let pos=vec2f(dot(v.world,t),dot(v.world,b));
        var period=vec2f(1.4);
        var weight=vec4f(0.,0.,1.,0.);
        var amplitude=0.002;
        if kind==21. {
            period=vec2f(1.90,1.24);
            weight=vec4f(1.,0.,0.,0.);
            amplitude=0.009;
        } else if kind==22. {
            period=vec2f(2.85,2.4);
            weight=vec4f(0.,1.,0.,0.);
            amplitude=0.015;
        } else if kind==24. {
            period=vec2f(2.9,2.45);
            weight=vec4f(0.,0.,0.,1.);
            amplitude=0.014;
        } else if kind==25. {
            period=vec2f(0.94,2.2);
            weight=vec4f(1.,0.,0.,0.);
            amplitude=0.0031;
        } else if kind==26. || store {
            period=vec2f(1.2);
            weight=vec4f(0.,1.,0.,0.);
            amplitude=0.0015;
        } else if kind==27. {
            period=vec2f(0.83,0.88);
            amplitude=0.006;
        } else if kind==29. {
            period=vec2f(2.);
            amplitude=0.004;
        }
        let uv=pos/period;
        let ax=dpdx(uv);
        let ay=dpdy(uv);
        let stepUV=clamp(max(abs(ax),abs(ay)),vec2f(0.0009765625),vec2f(0.06));
        let sx=vec2f(stepUV.x,0.);
        let sy=vec2f(0.,stepUV.y);
        var h:vec3f;
        if kind>=25. && kind<=28. {
            h=vec3f(dot(weight,textureSampleGrad(finish_map,color_sampler,uv,ax,ay)),
                dot(weight,textureSampleGrad(finish_map,color_sampler,uv+sx,ax,ay)),
                dot(weight,textureSampleGrad(finish_map,color_sampler,uv+sy,ax,ay)));
        } else {
            h=vec3f(dot(weight,textureSampleGrad(mineral_map,color_sampler,uv,ax,ay)),
                dot(weight,textureSampleGrad(mineral_map,color_sampler,uv+sx,ax,ay)),
                dot(weight,textureSampleGrad(mineral_map,color_sampler,uv+sy,ax,ay)));
        }
        let wear=textureSampleGrad(finish_map,color_sampler,pos*0.128,ax*period*0.128,ay*period*0.128).a-0.5;
        // Keep the sash and painted dividers free of stone relief. A broader
        // filtered footprint finds the border even on recessed, oblique panes.
        let local=textureSampleLevel(color_texture,color_sampler,v.uv,1.85);
        let frame=select(0.,smoothstep(0.016,0.15,local.a),glazed);
        let strength=near*(1.-max(pane,frame))*select(1.,0.,use_dressed_wall(kind) && kind!=27.);
        let slope=clamp(amplitude*(h.yz-h.xx)/(stepUV*period),vec2f(-0.65),vec2f(0.65));
        let gradient=t*slope.x+b*slope.y;
        normal=normalize(n-(gradient-n*dot(n,gradient))*strength);
        let relief=h.x-0.5;
        rough=clamp(rough+strength*(wear*0.24-relief*0.25),0.34,0.99);
        let low=local.rgb*tint;
        let sharp=clamp(albedo-low,-albedo*0.40,albedo*0.40);
        var finish=albedo+sharp*0.62;
        if kind==21. || kind==22. {
            let joint=1.-smoothstep(0.24,0.51,h.x);
            let brick=kind==21.;
            // Reduce compressed mortar noise underneath the new courses.
            // Keep cornerstones, cornices and dark painted trim legible.
            let red=smoothstep(0.002,0.053,tex.r-tex.g*1.14);
            let body=select(0.78,0.26+red*0.74,brick)*smoothstep(0.004,0.034,local.r);
            let clay=mix(low,vec3f(0.25,0.085,0.051)*tint,red*0.48*select(0.,1.,brick));
            finish=mix(finish,clay,body*0.94);
            let mortar=mix(finish,vec3f(0.28,0.237,0.19)*tint,0.67);
            finish=mix(finish,mortar,body*joint*0.93);
            finish*=1.+max(-0.14,relief)*(0.21+body*0.91);
        } else {
            finish*=1.+relief*select(0.98,1.52,kind==25.);
        }
        albedo=mix(albedo+sharp*near*frame*0.64,finish*(1.+wear*0.55),strength);
        let sheet=material.details.x;
        if sheet>0. {
            let dims=vec2f(textureDimensions(color_texture));
            let at=fract(v.uv)*dims;
            let aa=max(0.16,0.5*length(fwidth(v.uv)*dims));
            let amount=near*(1.-smoothstep(0.6,2.1,aa));
            if sheet==1. {
                // Brick upper storeys have painted sash windows and broad
                // stone string courses in this same image.
                let jamb=min(reveal(at,vec2f(64.,110.),vec2f(22.5,35.)),
                    reveal(at,vec2f(180.,110.),vec2f(23.,35.)));
                let edge=1.-smoothstep(1.25-aa,1.25+aa,abs(jamb));
                let paint=vec3f(0.16,0.176,0.18)*(1.+wear*0.26);
                albedo=mix(albedo,paint,amount*edge);
                let y=at.y;
                let course=min(abs(y-31.)-8.,abs(y-197.)-7.);
                let border=1.-smoothstep(-aa,aa,course);
                let cut=abs(fract(pos.x*0.82+0.1)-0.5);
                let seam=1.-smoothstep(0.001,0.009+0.013*aa,cut);
                let shade=0.73+0.28*wear+0.29*relief-0.21*seam;
                let lip=1.-smoothstep(0.32-aa,0.32+aa,abs(course+1.4));
                albedo=mix(albedo,tint*vec3f(0.14,0.129,0.11)*shade*(1.-0.54*lip),amount*border);
                normal=normalize(normal+vec3f(0.,0.27*lip*amount,0.));
            } else if sheet==2. {
                // Bronze pull handles and meeting stiles at the original
                // double door. Preserve the sign above the hardware.
                let x=abs(at.x-127.6);
                let door=reveal(at,vec2f(127.6,79.),vec2f(45.,47.));
                let joint=min(x,abs(door));
                let stile=1.-smoothstep(0.73-aa,0.73+aa,joint);
                let rail=amount*stile*step(29.,at.y);
                albedo=mix(albedo,vec3f(0.022,0.029,0.037),rail);
                pane*=1.-rail;
                inside*=1.-rail;
                let hardware=reveal(vec2f(x,at.y),vec2f(4.2,77.5),vec2f(0.96,6.8));
                let brass=amount*(1.-smoothstep(-aa,aa,hardware));
                albedo=mix(albedo,vec3f(0.47,0.28,0.092),brass);
                rough=mix(rough,0.34,brass);
                metal=mix(metal,0.83,brass);
                pane*=1.-brass;
                inside*=1.-brass;
            } else if sheet==5. {
                // Oxidised sheet-metal fascia, restrained brass seams and
                // recessed backing in the narrow wrap bands on ARC_LB_WALLPK.
                let y=at.y;
                let band=max(smoothstep(237.,239.,y),1.-smoothstep(12.,14.,y));
                let moulding=min(abs(y-245.5),min(abs(y-253.),abs(y-241.)));
                let groove=1.-smoothstep(0.09-aa,0.23+aa,moulding);
                let rail=smoothstep(245.,246.,y)*(1.-smoothstep(252.,253.,y));
                let course=fract(pos.x/1.46);
                let cut=1.-smoothstep(0.002,0.008,min(course,1.-course));
                let edge=smoothstep(0.2,0.6,moulding);
                let metalColor=mix(vec3f(0.074,0.077,0.069),vec3f(0.042,0.065,0.068),rail);
                let finishBand=metalColor*(0.49+0.51*edge)*(1.-0.66*cut)*(1.+wear*0.4+relief*0.34);
                let amountBand=band*near;
                albedo=mix(albedo,mix(finishBand,vec3f(0.31,0.208,0.115),groove*0.52),amountBand);
                rough=mix(rough,0.50+wear*0.19,amountBand);
                metal=mix(metal,0.43,amountBand);
            } else {
                // Dyed alternating stripes with a stitched valance.
                let stripe=cos((at.x+0.5)*0.294524);
                let dye=select(vec3f(0.167,0.016,0.019),vec3f(0.014,0.049,0.09),sheet==4.);
                let linen=mix(vec3f(0.53,0.444,0.31),dye,smoothstep(-0.13,0.13,stripe));
                let band=smoothstep(51.,56.,at.y);
                let hem=1.-smoothstep(0.4,1.5,abs(at.y-108.));
                let stitch=1.-smoothstep(0.019,0.06+aa*0.14,abs(stripe));
                let fabric=linen*tint*(0.71+0.29*wear+1.06*relief-0.16*hem);
                albedo=mix(albedo,fabric,amount*band*0.69);
                if env.weather.y>0. {
                    let seams=0.94+0.06*sin(3.14159*at.y*0.29)-0.18*stitch;
                    albedo=mix(albedo,fabric*seams,near*band*0.75);
                }
            }
        }
    }
    albedo=mix(albedo,tex.rgb*0.52,pane);
    rough=mix(rough,0.19,pane);
    metal*=1.-pane;
    let original=WallSample(albedo,normal,rough,metal,inside);
    if use_dressed_wall(kind) && dist<182. {
        return dressed_wall(v,tex,n,kind,glazed,dist,original);
    }
    return original;
}
