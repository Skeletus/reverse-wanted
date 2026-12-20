// Bedrock and exposed formations share the same world-space fields, even
// across split UVs, sector boundaries and changes in geometric detail.
@group(3) @binding(9) var rock_map:texture_2d<f32>;

struct RockField { slope:vec3f, sky:f32, tone:f32 }
struct RockSample { normal:vec3f, color:vec3f, rough:f32, occlusion:f32 }

// Blend derivatives in world space, not tangent-space normals. A flat
// sample must not rotate the geometric normal near a projection crossover.
fn rock_field(p:vec3f,dx:vec3f,dy:vec3f,w:vec3f)->RockField {
    let x=textureSampleGrad(rock_map,color_sampler,p.zy,dx.zy,dy.zy);
    let y=textureSampleGrad(rock_map,color_sampler,p.xz,dx.xz,dy.xz);
    let z=textureSampleGrad(rock_map,color_sampler,p.xy,dx.xy,dy.xy);
    let slope=vec3f(0.,x.g-0.5,x.r-0.5)*w.x
        +vec3f(y.r-0.5,0.,y.g-0.5)*w.y+vec3f(z.r-0.5,z.g-0.5,0.)*w.z;
    let fields=x.ba*w.x+y.ba*w.y+z.ba*w.z;
    return RockField(slope,fields.x,fields.y);
}

// The source atlas locates existing grass pockets and mineral staining.
// A generated outcrop has no atlas, only its vertex tint and cavity shade.
fn rock_atlas(tex:vec3f)->vec2f {
    let light=dot(tex,vec3f(0.21,0.72,0.07));
    let transition=material.details.x==3.;
    let green=(tex.g-max(tex.r*select(1.02,0.9,transition),tex.b*1.12))/max(light,0.03);
    let tone=mix(0.77,1.26,smoothstep(0.005,0.27,light));
    let grass=smoothstep(0.035,0.23,green)*select(1.,1.45,transition);
    return select(vec2f(tone,grass),vec2f(1.,0.),material.details.x==1.);
}

// Only tagged terrain can expose bedrock. Leave shallow turf, planters
// and artificial embankments with their original grass treatment.
fn rock_weight(n:vec3f)->f32 {
    if material.params.w==30. {return 1.;}
    if material.params.w==20. && material.details.x==2. {
        return 1.-smoothstep(0.34,0.71,abs(n.y));
    }
    return 0.;
}

fn rock_tint(vertex:vec3f)->vec3f {
    let source=clamp(sqrt(max(vec3f(0.),vertex*material.tint.rgb)),vec3f(0.35),vec3f(1.1));
    return select(vertex*material.tint.rgb,source,material.params.w==20.);
}

// Reflection captures have no lighting bind group. Evaluate their
// low-frequency color without the detail maps used by the forward pass.
fn rock_probe(tex:vec3f,n:vec3f)->vec3f {
    let atlas=rock_atlas(tex);
    let green=smoothstep(0.49,0.93,n.y+atlas.y*0.43);
    return mix(vec3f(0.177,0.169,0.154),vec3f(0.068,0.082,0.024),green)*atlas.x;
}

fn rock_surface(p:vec3f,n:vec3f,tex:vec3f,dist:f32)->RockSample {
    let atlas=rock_atlas(tex);
    let weights=n*n*n*n;
    let w=weights/dot(weights,vec3f(1.));
    // Tilt the beds and break long repeats with a gradual change of dip.
    // The offset depends only on position, never the camera or instance.
    let bend=sin(p.yzx*vec3f(0.43,0.25,0.37)+p.zxy*vec3f(0.16,0.22,-0.17));
    let q=(p+0.47*bend+vec3f(0.,dot(p.xz,vec2f(0.11,-0.055)),0.))*0.093;
    let coarse=rock_field(q,dpdx(q),dpdy(q),w);
    let dx=dpdx(p);
    let dy=dpdy(p);
    let scale=0.423;
    let near=1.-smoothstep(32.,104.,dist);
    var fine=RockField(vec3f(0.),0.86,0.525);
    if near>0. {
        fine=rock_field(p*scale+vec3f(0.47,0.19,0.62),dx*scale,dy*scale,w);
    }
    let slope=coarse.slope*2.46+fine.slope*(1.56*near);
    let fracture=1.-smoothstep(0.38,0.89,coarse.sky);
    let tone=(coarse.tone-0.525)*1.97+(fine.tone-0.525)*1.37*near;
    let sky=clamp(coarse.sky+(fine.sky-0.86)*0.58*near,0.05,1.);
    let ao=mix(0.18,1.,sky*sky);
    let mass=p.xz*0.014+vec2f(0.013,-0.021)*p.y;
    let age=textureSampleGrad(finish_map,color_sampler,mass,dpdx(mass),dpdy(mass)).a;
    let oxide=smoothstep(0.37,0.74,age+0.12*tone+0.09*bend.z);
    let stone=mix(vec3f(0.172,0.181,0.192),vec3f(0.258,0.215,0.151),oxide);
    let exposed=stone*atlas.x*clamp(1.+tone-0.25*fracture,0.24,1.78);

    // Soil collects on shelves. Moisture and fissures let moss extend
    // down a face, while convex, sun-exposed edges remain bare stone.
    let shelf=n.y+0.45*coarse.slope.y+0.32*fracture-0.22*tone;
    let moisture=0.5+0.73*(0.5-age)+0.19*bend.x+0.13*bend.y+0.36*atlas.y;
    let soil=smoothstep(0.52,0.87,shelf+0.24*atlas.y);
    let moss=smoothstep(0.72,0.94,moisture+shelf*0.39)*smoothstep(-0.12,0.4,shelf);
    let cover=max(soil,moss);
    let mat=textureSampleGrad(turf_map,color_sampler,p.xz*0.32,dx.xz*0.32,dy.xz*0.32);
    let straw=0.5+0.26*sin(p.x*0.53+p.z*0.24)+0.21*cos(p.z*0.63);
    let meadow=mix(vec3f(0.042,0.076,0.013),vec3f(0.14,0.112,0.034),straw);
    let grass=mix(vec3f(0.051,0.068,0.024),meadow,soil)*(0.41+1.21*mat.b);
    let earth=vec3f(0.096,0.061,0.031)*(1.+0.51*tone);
    let organic=mix(earth,grass,max(moss,smoothstep(0.31,0.65,moisture)));
    // Let chips break through thin moss even on nearly vertical faces,
    // where the ground-cover projection alone would stretch into stripes.
    let color=mix(exposed,organic,cover*(0.81+0.19*soil))*(1.+0.54*cover*tone);
    let rough=mix(clamp(0.81+0.11*fracture-0.11*tone,0.69,0.97),mat.a,cover);
    let gradient=mix(slope,vec3f(mat.r-0.5,0.,mat.g-0.5),cover*0.78);
    let normal=normalize(n+gradient-n*dot(gradient,n));
    return RockSample(normal,color,rough,ao);
}
