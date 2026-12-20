
// The blade silhouette is mesh geometry in both views. The attachment
// follows the parent shoot and wind amplitude increases towards the tip.
struct TreeVertex {
    @location(0) p:vec3f,
    @location(1) normal:vec3f,
    @location(2) uv:vec2f,
    @location(3) color:vec4f,
    @location(4) center:vec4f,
    @location(5) x:vec4f,
    @location(6) y:vec4f,
    @location(7) z:vec4f,
    @location(8) base:vec4f,
}
fn twig_offset(t:TreeVertex)->vec3f {
    let bend=1.-smoothstep(-1.,0.35,t.p.y);
    return t.x.xyz*t.p.x+t.y.xyz*t.p.y+t.z.xyz*t.p.z+t.base.xyz*bend;
}
fn twig_wind(t:TreeVertex,offset:vec3f)->vec3f {
    let phase=dot(t.center.xz,vec2f(0.33,0.18))+1.54*camera.wind.w;
    let drift=sin(phase)+0.42*sin(phase*1.63+offset.y*0.82);
    let flutter=sin(4.3*phase+dot(offset,vec3f(3.9,1.21,1.7)))*t.uv.y*t.color.a;
    let sway=(0.041*drift*(1.+t.p.y)+0.016*flutter)*camera.weather.x;
    return vec3f(0.97,0.13,0.36)*sway;
}
struct TreeDepth {
    @builtin(position) clip:vec4f,
    @location(0) rest_tag:vec4f,
}
@vertex fn vs_tree_shadow(t:TreeVertex)->TreeDepth {
    let offset=twig_offset(t);
    let rest=t.center.xyz+offset;
    return TreeDepth(camera.view_projection*vec4f(rest+twig_wind(t,offset),1.),vec4f(rest,t.base.w));
}
@fragment fn fs_tree_shadow(v:TreeDepth) {
    if tree_uses_card(v.rest_tag.xyz,v.rest_tag.w>2.5) {discard;}
}
struct TreeView {
    @builtin(position) clip:vec4f,
    @location(0) normal:vec3f,
    @location(1) uv:vec2f,
    @location(2) world:vec3f,
    @location(3) color:vec4f,
    @location(4) @interpolate(flat) kind:f32,
    @location(5) @interpolate(flat) mask:f32,
    @location(6) rest:vec3f,
}
@vertex fn vs_tree(t:TreeVertex)->TreeView{
    let branch=twig_offset(t);
    let offset=branch+twig_wind(t,branch);
    // The footprint scales the rotated axes, which need not be orthogonal.
    let normals=mat3x3f(cross(t.y.xyz,t.z.xyz),cross(t.z.xyz,t.x.xyz),cross(t.x.xyz,t.y.xyz));
    var o:TreeView;
    o.clip=camera.view_projection*vec4f((t.center.xyz-camera.eye.xyz)+offset,1.);
    o.world=t.center.xyz+offset;
    o.rest=t.center.xyz+branch;
    o.normal=normalize(normals*t.normal);
    o.uv=t.uv;
    o.color=vec4f(t.color.rgb*vec3f(t.x.w,t.y.w,t.z.w),t.color.a);
    o.kind=t.base.w;
    o.mask=t.center.w;
    return o;
}
@fragment fn fs_tree(v:TreeView)->Shaded{
    let delta=env.eye.xyz-v.world;
    let distance=length(delta);
    let view=delta/max(0.0001,distance);
    let sun=env.sun.xyz;
    let day=daylight(sun.y);
    let light=sun_color(sun.y)*env.sun.w*smoothstep(0.,0.32,sun.y)*scenery_gain(env.grading,false);
    let leaf=v.color.a>0.5;
    var n=normalize(v.normal)*select(-1.,1.,dot(v.normal,view)>=0.);
    let width=fwidth(v.uv.x);
    let du=dpdx(v.uv);
    let dv=dpdy(v.uv);
    let tangent=cross(dpdy(v.world),n)*du.x+cross(n,dpdx(v.world))*dv.x;
    if tree_uses_card(v.rest,v.kind>2.5) || !lod_visible(v.clip.xy,v.mask) {discard;}
    let visible=sun_visibility(v.world,n,false);
    var base=v.color.rgb;
    if !leaf {
        let scale=vec2f(1.,0.66);
        let bark=textureSampleGrad(bark_map,color_sampler,v.uv*scale,du*scale,dv*scale);
        let t=tangent*inverseSqrt(max(1e-12,dot(tangent,tangent)));
        n=normalize(n+1.25*(t*(bark.r-0.5)+cross(n,t)*(bark.g-0.5)));
        base*=vec3f(0.78,0.89,1.)*(0.38+1.17*bark.b);
    }
    var spec=vec3f(0.);
    var transmitted=0.;
    let direct=dot(n,sun);
    if leaf {
        let tint=noise(v.world.xz*0.68+v.world.y*0.18);
        base=mix(base,vec3f(dot(base,vec3f(0.31,0.60,0.09))),0.115);
        base*=mix(vec3f(0.79,0.86,0.77),vec3f(1.01,1.13,1.05),tint);
        if v.kind<1.5 && distance<19. {
            let x=abs(v.uv.x-0.5);
            let vein=1.-smoothstep(0.011,0.028+width,x);
            let lateral=abs(fract(v.uv.y*6.4-x*3.5)-0.5);
            let rib=1.-smoothstep(0.01,0.069+width,lateral);
            let fleck=noise(v.uv*17.);
            base*=1.+(vein*0.39+rib*0.115+(fleck-0.5)*0.38)*(1.-smoothstep(0.02,0.14,width))*(1.-smoothstep(14.,19.,distance));
        }
        base=autumn_leaf(base,env.grading);
        let forward=pow(max(0.,dot(-view,sun)),3.);
        transmitted=(0.13+max(0.,-direct)*0.92+0.57*forward)*mix(0.14,1.,visible);
        spec=light*visible*pow(max(0.,dot(n,normalize(view+sun))),20.)*mix(0.035,0.102,env.effects.w);
    }else{
        let grain=noise(v.uv*vec2f(23.,13.));
        base*=0.67+grain*0.68;
    }
    let sky=mix(vec3f(0.43,0.37,0.29),vec3f(0.76,0.92,1.13),n.y*0.5+0.5);
    let ambient=sky*mix(vec3f(0.18,0.25,0.39),vec3f(0.91),day)*env.control.x;
    let wrapped=max(0.,(direct+0.25)/1.25);
    var color=base*(ambient+1.68*light*wrapped*visible+light*vec3f(1.,0.79,0.46)*transmitted)+spec;
    color+=local_lighting(v.world,n,view,Finish(base*0.31831,vec3f(0.03),0.8,0.,0.2,0.04));
    let haze=1.-exp(-max(0.,distance-18.)*0.00094);
    color=mix(color,atmosphere(-view,sun)*0.42,haze*env.ranges.w);
    return Shaded(vec4f(color,1.),vec4f(n,0.));
}
