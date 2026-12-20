// Shared by the world and studio passes. Both sample the same material binding.
@group(1) @binding(0) var color_texture: texture_2d<f32>;
@group(1) @binding(1) var color_sampler: sampler;
struct Material { tint:vec4f, params:vec4f, details:vec4f, stream:vec4f }
@group(1) @binding(2) var<uniform> material: Material;
fn fresnel(f0:vec3f,x:f32)->vec3f {return f0+(1.-f0)*pow(1.-clamp(x,0.,1.),5.);}
fn ggx(r:f32,nh:f32,nv:f32,nl:f32)->f32{
    let a2=r*r*r*r;
    let d=nh*nh*(a2-1.)+1.;
    let k=(r+1.)*(r+1.)*0.125;
    return a2/max(0.000001,12.56637*d*d*(nv*(1.-k)+k)*(nl*(1.-k)+k));
}
// Analytic split-sum approximation of integrated GGX visibility and Fresnel.
fn integrated_ggx(f0:vec3f,rough:f32,nv:f32)->vec3f {
    let q=vec4f(-1.,-0.0275,-0.572,0.022)*rough+vec4f(1.,0.0425,1.04,-0.04);
    let a=min(q.x*q.x,exp2(-9.28*nv))*q.x+q.y;
    let ab=vec2f(-1.04,1.04)*a+q.zw;
    return clamp(f0*ab.x+ab.y,vec3f(0.),vec3f(1.));
}
struct Finish {
    diffuse:vec3f, f0:vec3f, rough:f32, coat:f32, coatRough:f32, coatF0:f32
}
// Fresnel attenuates both transmission paths through the outer interface.
fn layered_brdf(m:Finish,n:vec3f,v:vec3f,l:vec3f,spread:f32)->vec3f {
    let h=normalize(v+l);
    let nl=max(0.,dot(n,l));
    let nv=max(0.015,dot(n,v));
    let nh=max(0.,dot(n,h));
    let vh=max(0.,dot(v,h));
    let f=fresnel(m.f0,vh);
    let paving=material.params.w>=3. && material.params.w<=5.;
    let outer=vec3f(m.coatF0);
    let fc=m.coat*fresnel(outer,vh).x;
    let fv=m.coat*fresnel(outer,nv).x;
    let fl=m.coat*fresnel(outer,nl).x;
    // A dry, porous stone bed hides most of the reflected sun between its
    // grains at grazing incidence. The water film still has its full lobe.
    let exposed=select(1.,mix(0.19,0.76,smoothstep(0.02,0.65,nv)),paving);
    let under=m.diffuse*(1.-f)+ggx(max(m.rough,spread),nh,nv,nl)*f*exposed;
    return nl*(under*(1.-fv)*(1.-fl)+fc*ggx(max(m.coatRough,spread),nh,nv,nl));
}
fn projector_flux(tex:vec4f, uv:vec2f)->f32 {
    let clear=min(tex.g,tex.b);
    let centers=material.details;
    var flux=0.18+1.7*sqrt(clear);
    if centers.z>0. {
        // Separate the two bulbs from the amber indicator. Preserve the
        // atlas ribs and recesses as modulation of the reflector bowl.
        let scale=vec2f(5.5,2.06);
        let inner=length((uv-centers.xy)*scale);
        let outer=length((uv-centers.zw)*scale);
        let radius=min(inner,outer);
        let aperture=1.-smoothstep(0.87,1.03,radius);
        let ring=1.-smoothstep(0.018,0.12,abs(radius-0.73));
        let core=exp(-radius*radius*8.);
        let response=0.21+2.1*sqrt(clear)+0.42*ring+4.7*core;
        flux=aperture*response*mix(0.64,1.,smoothstep(-0.2,0.2,inner-outer));
    }
    return flux;
}
