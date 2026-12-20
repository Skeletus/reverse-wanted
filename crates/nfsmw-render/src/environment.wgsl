// Shared 2K surface scans. Keep original atlas art, masks and markings in UV space.
// The scans use physical metres so neighbouring faces keep the same texel density.
@group(3) @binding(11) var city_color:texture_2d_array<f32>;
@group(3) @binding(12) var city_normal:texture_2d_array<f32>;
@group(3) @binding(13) var city_orm:texture_2d_array<f32>;

struct CitySample {
    base:vec3f, normal:vec3f, rough:f32, metal:f32, sky:f32, coat:f32,
}

const YARD:f32 = -116.;
const RAIL_BED:f32 = -117.;
fn industrial_surface()->bool {
    return material.details.w==YARD || material.details.w==RAIL_BED;
}

// Project individual dry leaves into the original patches of leaf litter.
// A cell is 28 cm wide. Its maximum offset plus leaf radius stays inside
// the cell, so cut edges never cross a grid seam. Fade below a few pixels.
fn litter(pos:vec2f, pigment:vec3f, footprint:f32, density:f32, wet:f32)->vec3f {
    let coord=pos/0.28;
    let id=floor(coord);
    let random=hash(id+vec2f(73.,29.));
    if random>=density || footprint>0.058 {return pigment;}
    let seed=vec2f(hash(id),hash(id.yx+vec2f(5.,79.)));
    let angle=hash(id+vec2f(0.,65.))*6.283185;
    let axis=vec2f(sin(angle),cos(angle));
    let q=(fract(coord)-0.5-(seed-0.5)*0.38)*0.28;
    let scale=0.047+0.022*seed.x;
    let p=vec2f(dot(q,vec2f(axis.y,-axis.x)),dot(q,axis))/scale;
    let width=max(0.025,footprint/scale*0.55);
    let side=abs(p.x);
    let r=length(p);
    let a=atan2(side,max(0.0001,r+p.y))*2.;
    let lobe=pow(0.5+0.5*cos(7.*a),2.);
    let radius=(0.62+0.34*lobe+0.04*cos(29.*a))*(1.-smoothstep(1.81,2.82,a));
    let blade=r-radius;
    let stem=max(side-0.023,abs(p.y+0.45)-0.57);
    let edge=min(blade,stem);
    let fade=(1.-smoothstep(0.016,0.058,footprint))*smoothstep(0.,0.038,density-random);
    let opacity=fade*(1.-smoothstep(-width,width,edge));
    let contact=1.-smoothstep(0.,0.24+width,edge);
    let midrib=1.-smoothstep(0.012,0.035+width,side);
    let veins=1.-smoothstep(0.008,0.031+width,abs(fract((p.y-side*0.49)*4.)-0.5));
    let rust=mix(vec3f(0.21,0.041,0.008),vec3f(0.65,0.295,0.039),seed.y);
    let dry=rust*(0.82+0.21*p.x+0.32*midrib+0.18*veins-0.28*wet);
    return mix(pigment*(1.-fade*contact*0.52),dry,opacity);
}

fn surface_scan(v:Output,tex:vec4f,g:vec3f,dist:f32,m:CitySample)->CitySample {
    let kind=material.params.w;
    let glazed=kind>=31.;
    let building=kind>=21. && kind!=30.;
    if building && use_dressed_wall(select(kind,kind-10.,glazed)) {
        return m;
    }
    let furrow=custom_facades() && kind==18.;
    let yard=industrial_surface();
    let slot=select(select(i32(-material.details.w)-1,23,furrow),i32(material.details.x),yard);
    let road=kind>=3. && kind<=5.;
    let w=abs(g);
    let top=w.y>max(w.x,w.z);
    let t=select(vec3f(1.,0.,0.),vec3f(0.,0.,1.),w.x>w.z && !top);
    let b=select(vec3f(0.,-1.,0.),vec3f(0.,0.,1.),top);
    let pos=vec2f(dot(t,v.world),dot(b,v.world));
    var span=material.details.yz;
    if span.x<0. {
        span.x=fract(-span.x/8.)*8.;
        if span.y<0. {span.y= -span.y-1.;}
    }
    let metres=select(max(span,vec2f(0.01)),vec2f(0.96,1.45),furrow);
    var uv=pos/metres;
    // Rotate the repeating aggregate against the world-aligned paving grain.
    // The slow phase drift is continuous across the original UV seams.
    let turn=mat2x2f(0.8,0.6,-0.6,0.8);
    if yard {
        uv=turn*uv+0.17*sin(pos.yx*vec2f(0.39,0.51));
    }
    // Animated and breakable props keep the detail locked to their atlas.
    if kind==0. && material.details.x == -1. { uv=v.uv; }
    // Keep fine grain in the near field with the existing trilinear sampler.
    let footprint=select(1.,mix(0.69,1.,smoothstep(5.,18.,dist)),yard);
    let dx=dpdx(uv)*footprint;
    let dy=dpdy(uv)*footprint;
    let fade=1.-smoothstep(62.,155.,dist);
    let scanRgb=textureSampleGrad(city_color,color_sampler,uv,slot,dx,dy).rgb;
    let tangent=textureSampleGrad(city_normal,color_sampler,uv,slot,dx,dy).rg*2.-1.;
    let orm=textureSampleGrad(city_orm,color_sampler,uv,slot,dx,dy).rgb;
    if yard {
        // The 2005 sheet locates the broken slabs, cracks, paper and soil.
        // Use only the relief and relative luminance of the red gravel scan.
        // Keep the source pigment and its vertex occlusion in every layer.
        let light=vec3f(0.2126,0.7152,0.0722);
        let value=dot(tex.rgb,light);
        let grit=clamp(dot(scanRgb,light)/0.17,0.24,2.35);
        let fine=textureSampleGrad(detail_map,color_sampler,pos*0.45,dpdx(pos)*0.45,dpdy(pos)*0.45);
        let dust=fine.a-0.45;
        let rim=1.-smoothstep(0.04,0.38,v.rest.x+0.24*dust+0.11*(grit-1.));
        // Two polished rail heads at columns 29 and 98 of the 128px sheet.
        // Attenuate with the filtered source so ties and ballast stay matte.
        var rail=0.;
        if material.details.w==RAIL_BED {
            let across=abs(fract(v.uv.x)-0.5)*128.;
            rail=(1.-smoothstep(1.4,3.1,abs(across-34.5)))*smoothstep(0.065,0.18,value)*fade;
        }
        let intact=max(rail,smoothstep(0.07,0.122,value));
        let chips=1.-smoothstep(0.14,0.62,fine.b);
        let loose=clamp(0.12+0.58*(1.-smoothstep(0.022,0.066,value))+0.42*rim+
            0.44*(1.-smoothstep(0.703,0.81,fine.b)),0.,1.);
        let relief=fade*(1.-0.83*intact);
        let stone=mix(0.44,1.,loose);
        let grain=1.+relief*(stone*(grit-1.)+dust-0.27*chips);
        let color=m.base*max(0.22,grain)*mix(vec3f(1.),vec3f(0.83,0.85,0.88),rim*relief);
        // NormalGL points up the image. Flip its Y before undoing the UV
        // rotation. Paving slopes already follow increasing world axes.
        let slope=transpose(turn)*vec2f(tangent.x,-tangent.y)*stone*0.65+(fine.rg-0.5)*0.61;
        let bump=t*slope.x+b*slope.y;
        let n=normalize(g+relief*(bump-g*dot(g,bump)));
        let rough=clamp(0.73+0.17*loose+(orm.g-0.66)*0.54-0.14*dust,0.65,0.98);
        let ao=mix(1.,orm.r,relief*stone*0.72);
        return CitySample(color,n,mix(mix(m.rough,rough,relief),0.41,rail),0.62*rail,ao,0.);
    }
    var alpha=fade;
    var strength=0.48;
    var normalWeight=0.63;
    var pigment=scanRgb;
    let light=vec3f(0.2126,0.7152,0.0722);
    let tone=dot(m.base,light);
    let average=textureSampleLevel(city_color,color_sampler,vec2f(0.5),slot,9.).rgb;
    let grain=clamp(scanRgb/max(average,vec3f(0.014)),vec3f(0.19),vec3f(2.75));
    var targetColor=m.base*grain;
    if road {
        let paint=max(smoothstep(0.085,0.24,min(tex.r,tex.g)),smoothstep(0.055,0.17,tex.r-tex.b));
        let leaf=smoothstep(0.025,0.11,tex.r-tex.g*1.4);
        let protect=max(paint,leaf);
        let rotation=mat2x2f(0.753,0.658,-0.658,0.753);
        let uv2=rotation*uv*0.43;
        let extra=textureSampleGrad(city_color,color_sampler,uv2,slot,rotation*dx*0.43,rotation*dy*0.43).rgb;
        let blend=clamp(extra/max(average,vec3f(0.014)),vec3f(0.35),vec3f(1.9));
        // Keep the substrate, including its normal map, intact here. A
        // single water layer follows both the native and scanned finishes.
        strength=mix(0.79,0.12,protect);
        normalWeight=0.46;
        let bed=mix(vec3f(0.055,0.054,0.052),vec3f(0.185,0.175,0.16),select(0.,1.,kind==4.));
        let worn=mix(m.base,bed*sqrt(clamp(v.color.rgb*1.65,vec3f(0.12),vec3f(1.4))),0.29);
        let aggregate=mix(grain,blend,0.32);
        // Iron in the scan reads red along the fissures. Keep the stone
        // variation and recover neutral bitumen away from paint and leaves.
        let binder=mix(aggregate,vec3f(dot(aggregate,light)),select(0.78,0.22,kind==4.));
        targetColor=worn*binder;
    } else if building {
        let pane=select(0.,smoothstep(0.004,0.08,tex.a),glazed);
        let cladding=select(kind,kind-10.,glazed);
        let trim=1.-smoothstep(0.009,0.044,tone);
        alpha*=1.-max(pane,trim*0.90);
        // A red brick portion of a mixed sheet can share UV space with
        // white lintels and window frames. Retain the painted colour breaks.
        if cladding==21. {
            let red=smoothstep(0.005,0.042,tex.r-tex.g*1.08);
            let clay=mix(vec3f(0.20,0.065,0.032),vec3f(0.31,0.125,0.072),smoothstep(0.02,0.21,tone));
            let tint=clamp(sqrt(v.color.rgb*1.75),vec3f(0.38),vec3f(1.14));
            targetColor=mix(m.base*grain,mix(clay*grain,pigment,0.41)*tint,red);
            strength=0.24+red*0.72;
            normalWeight=0.47+red*0.52;
        } else if cladding==22. || cladding==25. || cladding==24. {
            targetColor=mix(m.base*grain,pigment*sqrt(v.color.rgb*1.6),0.26);
            strength=0.80;
        } else if cladding==26. {
            strength=0.64;
            normalWeight=0.50;
        } else {
            strength=0.65;
            normalWeight=0.48;
        }
        if material.details.x==1. {
            let y=fract(v.uv.y)*256.;
            alpha*=smoothstep(7.,10.,min(abs(y-31.),abs(y-197.)));
        }
    } else if kind==20. || kind==30. {
        let grass=kind==20.;
        let green=smoothstep(-0.015,0.029,tex.g-max(tex.r*0.84,tex.b*1.03));
        strength=select(0.61,0.64*green,grass);
        normalWeight=0.46;
        targetColor=mix(m.base*grain,scanRgb*vec3f(0.82,0.76,0.64),select(0.13,0.18,grass));
    } else if kind==18. {
        strength=0.92;
        targetColor=mix(m.base*grain,pigment*vec3f(0.54,0.48,0.39),0.43);
    } else {
        strength=select(0.46,0.85,slot>=12);
        targetColor=mix(m.base*grain,scanRgb,select(0.,0.34,slot>=12));
    }
    let slope=t*tangent.x-b*tangent.y;
    let n=normalize(m.normal+normalWeight*alpha*(slope-g*dot(slope,g)));
    var base=mix(m.base,targetColor,alpha*strength);
    if road && top && dist<36. {
        let film=surface_film(v.world);
        let footprint=max(length(dx*metres),length(dy*metres));
        let amber=smoothstep(0.01,0.075,tex.r-1.56*tex.g);
        let sheltered=smoothstep(0.51,0.83,noise(pos*0.41));
        let chance=select(0.008,0.081,kind==4.)*sheltered+amber*0.68;
        var scattered=litter(pos,base,footprint,chance,film);
        if amber>0. {
            scattered=litter(vec2f(-pos.y,pos.x)+vec2f(0.085,0.147),scattered,footprint,amber*0.46,film);
        }
        base=mix(scattered,base,smoothstep(21.,36.,dist));
    }
    let rough=mix(m.rough,clamp(orm.g,0.28,0.98),alpha*strength*0.54);
    let metal=mix(m.metal,orm.b,alpha*strength*0.48);
    let ao=m.sky*mix(1.,orm.r,alpha*0.74);
    return CitySample(base,n,rough,metal,ao,m.coat);
}

fn water_surface(v:Output, dist:f32)->CitySample {
    let uv=v.world.xz;
    let time=env.wind.w;
    let uv1=uv*0.14+vec2f(0.018,0.007)*time;
    let uv2=uv*vec2f(0.046,-0.065)+vec2f(-0.009,0.006)*time;
    let a=textureSampleGrad(detail_map,color_sampler,uv1,dpdx(uv1),dpdy(uv1)).rg-0.5;
    let b=textureSampleGrad(detail_map,color_sampler,uv2,dpdx(uv2),dpdy(uv2)).rg-0.5;
    let ripple=0.034*vec2f(sin(uv.x*0.73+uv.y*1.1+time*0.72),sin(uv.y*1.6-uv.x*0.24+time*0.89));
    let wave=(a*0.26+b*0.36+ripple)*(1.-0.9*smoothstep(26.,170.,dist));
    let normal=normalize(vec3f(wave.x,1.,wave.y));
    let depth=0.5+0.5*sin(uv.x*0.035+uv.y*0.096);
    return CitySample(mix(vec3f(0.012,0.037,0.044),vec3f(0.027,0.072,0.059),depth),normal,0.135,0.,1.,0.75);
}
