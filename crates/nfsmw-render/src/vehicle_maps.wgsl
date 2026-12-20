// Upload-time only. The texture and render target perform sRGB decode/encode.
@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var linear: sampler;
struct Quad { @builtin(position) pos:vec4f, @location(0) uv:vec2f }
@vertex fn vs(@builtin(vertex_index) id:u32)->Quad {
    let p=vec2f(f32(id&1u)*2.,f32(id>>1u)*2.);
    return Quad(vec4f(p*vec2f(2.,-2.)+vec2f(-1.,1.),0.,1.),p);
}
fn read(uv:vec2f)->vec4f {return textureSampleLevel(source,linear,uv,0.);}
@fragment fn mip(q:Quad)->@location(0) vec4f {return read(q.uv);}

// Cubic B-spline via four hardware bilinear lookups.
fn cubic(x:f32)->vec4f {
    let s=1.-x;
    let a=s*s*s/6.;
    let b=(4.-6.*x*x+3.*x*x*x)/6.;
    let c=(4.-6.*s*s+3.*s*s*s)/6.;
    let d=x*x*x/6.;
    return vec4f(-1.+b/(a+b),1.+d/(c+d),a+b,c+d);
}
fn spline(uv:vec2f)->vec4f {
    let size=vec2f(textureDimensions(source));
    let p=uv*size-0.5;
    let x=cubic(fract(p.x));
    let y=cubic(fract(p.y));
    let origin=floor(p)+0.5;
    let a=read((origin+vec2f(x.x,y.x))/size);
    let b=read((origin+vec2f(x.y,y.x))/size);
    let c=read((origin+vec2f(x.x,y.y))/size);
    let d=read((origin+vec2f(x.y,y.y))/size);
    return (a*x.z+b*x.w)*y.z+(c*x.z+d*x.w)*y.w;
}

@fragment fn vinyl(q:Quad)->@location(0) vec4f {
    // Estimate the subtexel contour from a locally smoothed color field.
    // Fit only high-contrast transitions between two flat inks. Leave
    // lettering, gradients and corners on their original UVs.
    let uv=q.uv;
    let step=1./vec2f(textureDimensions(source));
    let center=spline(uv);
    let dx=spline(uv+vec2f(step.x*1.55,0.)).rgb-spline(uv-vec2f(step.x*1.55,0.)).rgb;
    let dy=spline(uv+vec2f(0.,step.y*1.55)).rgb-spline(uv-vec2f(0.,step.y*1.55)).rgb;
    let axis=vec3f(0.2126,0.7152,0.0722);
    let g=vec2f(dot(dx,axis),dot(dy,axis));
    let magnitude=length(g);
    if magnitude<0.04 {return read(uv);}
    let n=g/max(magnitude,0.0001);
    let t=vec2f(-n.y,n.x);
    let delta=n*step*3.1;
    let lo=read(uv-delta);
    let hi=read(uv+delta);
    let range=hi.rgb-lo.rgb;
    let contrast=dot(range,axis);
    if contrast<0.24 {return read(uv);}
    // Average along the edge, preserving the axis perpendicular to it.
    // Reject distant taps when they cross another stripe or a decal.
    var weighted=center*2.;
    var total=2.;
    for(var i=1;i<=4;i++){
        let offset=t*step*f32(i);
        let a=spline(uv+offset);
        let b=spline(uv-offset);
        let w=1.-0.16*f32(i);
        let wa=w*(1.-smoothstep(0.24,0.57,abs(dot(a.rgb-center.rgb,axis))));
        let wb=w*(1.-smoothstep(0.24,0.57,abs(dot(b.rgb-center.rgb,axis))));
        weighted+=a*wa+b*wb;
        total+=wa+wb;
    }
    let filtered=weighted/total;
    let coverage=dot(filtered.rgb-lo.rgb,range)/max(dot(range,range),0.0001);
    let error=length(filtered.rgb-mix(lo.rgb,hi.rgb,coverage));
    let confidence=smoothstep(0.04,0.13,magnitude)*(1.-smoothstep(0.06,0.15,error));
    let ink=mix(lo.rgb,hi.rgb,smoothstep(0.41,0.59,coverage));
    return vec4f(mix(read(uv).rgb,ink,confidence),center.a);
}

@fragment fn optic(q:Quad)->@location(0) vec4f {
    // Interpolating cubic kernel with a local range limit for lens ridges.
    let texel=1./vec2f(textureDimensions(source));
    let raw=read(q.uv);
    let a=read(q.uv+texel*vec2f(0.5,0.5));
    let b=read(q.uv+texel*vec2f(0.5,-0.5));
    let c=read(q.uv-texel*vec2f(0.5,0.5));
    let d=read(q.uv-texel*vec2f(0.5,-0.5));
    let interpolated=raw+(raw-spline(q.uv))*0.55;
    return clamp(interpolated,min(min(a,b),min(c,d)),max(max(a,b),max(c,d)));
}
