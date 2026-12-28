// Depth-aware final pass. Inputs and contrast-sensitive filtering are display-referred.
struct Frame {
    vp: mat4x4f,
    inv: mat4x4f,
    light: mat4x4f,
    eye_time: vec4f,
    sun: vec4f,
    params: vec4f,
    camera: vec4f,
    reproject:mat4x4f,
    season:vec4f,
    weather:vec4f,
    air:vec4f,
    fall:vec4f,
    lens:vec4f,    // distance scale, planning altitude, focal length, far plane
}
@group(0) @binding(0) var<uniform> frame:Frame;
@group(0) @binding(1) var world:texture_2d<f32>;
@group(0) @binding(2) var linear_clamp:sampler;
@group(0) @binding(3) var zbuffer:texture_depth_2d;
@group(0) @binding(4) var previous:texture_2d<f32>;

@vertex fn fullscreen(@builtin(vertex_index) id:u32)->@builtin(position) vec4f {
    return vec4f(array<vec2f,3>(vec2f(-1,-1),vec2f(3,-1),vec2f(-1,3))[id],0.,1.);
}

fn sample_scene(uv:vec2f)->vec3f {
    return textureSampleLevel(world,linear_clamp,uv,0.).rgb;
}

fn luma(c:vec3f)->f32 { return dot(c,vec3f(0.22,0.69,0.09)); }

// Edge-directed reconstruction. The short axis preserves thin lane markings
// and avoids dragging a foreground colour across a different depth plane.
fn filter_edge(center:vec3f,uv:vec2f,px:vec2f)->vec3f{
    let a=luma(sample_scene(uv+px*vec2f(-1,-1)));
    let b=luma(sample_scene(uv+px*vec2f( 1,-1)));
    let c=luma(sample_scene(uv+px*vec2f(-1, 1)));
    let d=luma(sample_scene(uv+px*vec2f( 1, 1)));
    let base=luma(center);
    let lo=min(base,min(min(a,b),min(c,d)));
    let hi=max(base,max(max(a,b),max(c,d)));
    let span=hi-lo;
    if span<max(0.026,hi*0.098) {return center;}
    let edge=vec2f(c+d-a-b,a+c-b-d);
    let radius=clamp(edge/(min(abs(edge.x),abs(edge.y))+0.024+0.032*(a+b+c+d)),vec2f(-6.),vec2f(6.))*px;
    let short=0.5*(sample_scene(uv-radius*0.16667)+sample_scene(uv+radius*0.16667));
    let long=short*0.5+0.25*(sample_scene(uv-radius*0.5)+sample_scene(uv+radius*0.5));
    let m=luma(long);
    let along=select(long,short,m<lo || m>hi);
    let surround=0.25*(a+b+c+d);
    let point=smoothstep(0.52,0.97,abs(surround-base)/span);
    let soft=0.25*(sample_scene(uv+px*vec2f(0.5,0.5))+sample_scene(uv+px*vec2f(-0.5,0.5))
        +sample_scene(uv+px*vec2f(0.5,-0.5))+sample_scene(uv-px*0.5));
    return mix(center,mix(along,soft,point*0.71),smoothstep(0.022,0.14,span)*0.88);
}

// Eye space is centred on the camera. This avoids precision loss around
// the far side of a 10 km region while measuring metre-scale occlusion.
fn view_pos(at:vec2f,size:vec2f,focal:f32)->vec3f {
    let q=clamp(floor(at),vec2f(0.),size-1.);
    let z=textureLoad(zbuffer,vec2i(q),0);
    let near=frame.camera.x;
    let dist=near/(1.-z*(1.-near/frame.lens.w));
    return vec3f((q+0.5-size*0.5)/focal,1.)*dist;
}
// Prefer the smaller depth step across a silhouette. At a viewport edge
// the clamped neighbour is the centre itself, so use the inward tangent.
fn tangent(forward:vec3f,backward:vec3f,at:f32,extent:f32)->vec3f {
    let use_back=at+1.>=extent || (at>=1. && abs(forward.z)>abs(backward.z));
    return select(forward,backward,use_back);
}
fn occlusion(at:vec2f,size:vec2f)->f32 {
    let focal=size.y*frame.lens.z;
    let center=view_pos(at,size,focal);
    let range=center.z*frame.lens.x;
    if range>4200. {return 1.;}
    let u=vec2f(1,0);
    let v=vec2f(0,1);
    let dx=tangent(view_pos(at+u,size,focal)-center,center-view_pos(at-u,size,focal),at.x,size.x);
    let dy=tangent(view_pos(at+v,size,focal)-center,center-view_pos(at-v,size,focal),at.y,size.y);
    let normal=normalize(cross(dy,dx)+vec3f(0.,0.,-0.0000001));
    let pixels=clamp((1.6+range*0.019)*focal/center.z,10.,80.);
    let radius=pixels*center.z/focal*2.6;
    var total=0.;
    let angle=fract(52.982*fract(dot(at+frame.camera.y*5.588,vec2f(0.06711,0.00584))))*1.2;
    var dir=vec2f(cos(angle),sin(angle));
    for(var k=0;k<16;k++){
        let t=(f32(k)+0.5)/16.;
        let delta=view_pos(at+dir*(1.+pixels*t*t),size,focal)-center;
        let len2=dot(delta,delta)+0.000001;
        let tilt=dot(normal,delta)*inverseSqrt(len2);
        total+=max(0.,tilt-0.063)*max(0.,1.-len2/(radius*radius));
        dir=vec2f(-0.73736888*dir.x-0.67549029*dir.y,0.67549029*dir.x-0.73736888*dir.y);
    }
    let fade=1.-smoothstep(1250.,4200.,range);
    return clamp(1.-total*(2.25/16.)*fade,0.53,1.);
}
fn scatter(uv:vec2f,px:vec2f)->vec3f {
    var glow=vec3f(0.);
    var direction=vec2f(0.,1.);
    for(var i=0;i<14;i++){
        let ray=direction*(1.1+f32(i*i)*0.053);
        let c=sample_scene(uv+ray*px);
        glow+=max(c-vec3f(0.41),vec3f(0.))*smoothstep(0.40,0.87,max(c.g,c.r));
        direction=vec2f(-0.73736888*direction.x-0.67549029*direction.y,0.67549029*direction.x-0.73736888*direction.y);
    }
    return glow/14.;
}

fn reflection_color(c:vec3f,uv:vec2f,size:vec2f,material:f32)->vec3f {
    // Water stores wave pitch in [0.01, 0.49]. Near wet asphalt stores
    // the strength of the film in [0.56, 1). Both reuse the same depth
    // march and retain their sky lighting when the ray leaves the image.
    let eye=frame.eye_time.xyz;
    if frame.lens.y>940. || eye.y<0.08 || frame.params.y>0.5 {return c;}
    let road=material>0.5;
    let p=frame.inv*vec4f((uv-0.5)*vec2f(2.,-2.),0.5,1.);
    let ray=normalize(p.xyz/p.w-eye);
    if ray.y>=-0.038 {return c;}
    var start=eye+ray*(-eye.y/ray.y);
    // Reuse the water normal that formed the highlights. A second, unrelated
    // wave here produces regular gaps in reflections at shallow angles.
    var pitch=clamp((material-0.25)/1.6,ray.y*0.63,0.15);
    var visibility=0.83*pow(1.-abs(ray.y),1.85)*(1.-smoothstep(360.,940.,frame.lens.y))*smoothstep(0.038,0.087,-ray.y);
    var step=0.45+0.01*eye.y;
    let film=saturate((1.-material)/0.44);
    if road {
        let z=textureLoad(zbuffer,vec2i(uv*size),0);
        let h=frame.inv*vec4f((uv-0.5)*vec2f(2.,-2.),z,1.);
        start=h.xyz/h.w;
        pitch=0.032*(0.61-film);
        visibility=film*(0.125+0.72*pow(1.-abs(ray.y),2.1))*smoothstep(0.038,0.098,-ray.y);
        if visibility<0.018 {return c;}
        step=0.27+0.009*distance(start,eye);
    }
    let dir=normalize(vec3f(ray.x,-ray.y+pitch,ray.z));
    var distance=step;
    var prior=0.;
    for(var i=0;i<select(26,19,road);i++){
        let q=frame.vp*vec4f(start+dir*distance,1.);
        if q.w<0. {break;}
        let st=q.xy/q.w*vec2f(0.5,-0.5)+0.5;
        if any(st<vec2f(0.)) || any(st>=vec2f(1.)){break;}
        let delta=q.w-view_pos(st*size,size,1.).z;
        if delta>0. && delta<(2.4*step+3.) {
            var lo=prior;
            var hi=distance;
            var hit=st;
            for(var j=0;j<4;j++){
                let m=0.5*(lo+hi);
                let clip=frame.vp*vec4f(start+dir*m,1.);
                let coord=clip.xy/clip.w*vec2f(0.5,-0.5)+0.5;
                if clip.w>view_pos(coord*size,size,1.).z {hi=m;hit=coord;}else{lo=m;}
            }
            let surface=textureSampleLevel(world,linear_clamp,hit,0.);
            // Keep the original water cutoff to reject bilinearly filtered
            // shoreline pixels. A puddle must hit a fully opaque object.
            if surface.a>select(0.66,0.995,road) {
                let edge=min(min(hit.x,hit.y),min(1.-hit.x,1.-hit.y));
                let amount=visibility*smoothstep(0.,0.08,edge)*(1.-smoothstep(105.,345.,hi));
                if road {
                    // Rough tar broadens a headlight more than a pool does.
                    // Never write reflections back into the source texture.
                    let blur=vec2f(0.39,1.57)*(2.26-1.93*film)/size;
                    let color=surface.rgb*0.5+0.25*(sample_scene(hit+blur)+sample_scene(hit-blur));
                    return mix(c,color*vec3f(0.92,0.971,1.),amount);
                }
                return mix(c,surface.rgb*vec3f(0.86,0.94,0.98),amount);
            }
        }
        prior=distance;
        step*=select(1.195,1.254,road);
        distance+=step;
    }
    return c;
}
struct Output {
    @location(0) final_color:vec4f,
    @location(1) history:vec4f,
}
// Separable cubic reconstruction with five bilinear taps. Sampling the
// history repeatedly with a linear kernel alone erases fine facade details.
fn history_color(uv:vec2f,px:vec2f)->vec3f{
    let st=uv/px;
    let a=floor(st-0.5)+0.5;
    let f=st-a;
    let w0=f*(-0.5+f*(1.-0.5*f));
    let w1=1.+f*f*(-2.5+1.5*f);
    let w2=f*(0.5+f*(2.-1.5*f));
    let w3=f*f*(-0.5+0.5*f);
    let mid=w1+w2;
    let m=(a+w2/mid)*px;
    let lo=(a-1.)*px;
    let hi=(a+2.)*px;
    let total=mid.x*mid.y+(w0.x+w3.x)*mid.y+(w0.y+w3.y)*mid.x;
    let color=textureSampleLevel(previous,linear_clamp,m,0.).rgb*mid.x*mid.y
        +textureSampleLevel(previous,linear_clamp,vec2f(lo.x,m.y),0.).rgb*w0.x*mid.y
        +textureSampleLevel(previous,linear_clamp,vec2f(hi.x,m.y),0.).rgb*w3.x*mid.y
        +textureSampleLevel(previous,linear_clamp,vec2f(m.x,lo.y),0.).rgb*w0.y*mid.x
        +textureSampleLevel(previous,linear_clamp,vec2f(m.x,hi.y),0.).rgb*w3.y*mid.x;
    return color/total;
}
fn resolve(at:vec2f,uv:vec2f,px:vec2f,c:vec3f)->vec4f {
    let z=textureLoad(zbuffer,vec2i(at),0);
    let dist=frame.camera.x/(1.-z*(1.-frame.camera.x/frame.lens.w));
    let now=vec4f(c,dist);
    if frame.camera.z<0.5 {return now;}
    let hp=frame.reproject*vec4f((uv-0.5)*vec2f(2.,-2.),z,1.);
    // Reject positions outside the old viewport, including w <= 0, before dividing.
    if any(abs(hp.xy)>=vec2f(hp.w)){return now;}
    let old_uv=hp.xy/hp.w*vec2f(0.5,-0.5)+0.5;
    let prev=textureSampleLevel(previous,linear_clamp,old_uv,0.);
    // Measure both depths in the previous camera's space. Reject history
    // at a 10% depth mismatch to limit trails on newly visible surfaces.
    let expected=dist*hp.w;
    let error=abs(prev.a-expected)/max(3.,expected);
    let confidence=1.-smoothstep(0.018,0.10,error);
    // Restrict the previous colour to the current neighbourhood. This rejects
    // disocclusions, passing vehicles, new construction and changing data views.
    let h=px*0.88;
    let a=sample_scene(uv+vec2f(h.x,0.));
    let b=sample_scene(uv-vec2f(h.x,0.));
    let d=sample_scene(uv+vec2f(0.,h.y));
    let e=sample_scene(uv-vec2f(0.,h.y));
    let lo=min(c,min(min(a,b),min(d,e)))-0.022;
    let hi=max(c,max(max(a,b),max(d,e)))+0.022;
    let motion=length((old_uv-uv)/px);
    // At rest the history tap above is already at the pixel centre. Allow
    // for roundoff in the clip-space round trip and skip five cubic taps.
    var history=prev.rgb;
    if motion>1./1024. {history=history_color(old_uv,px);}
    let old=clamp(history,lo,hi);
    // Traffic can move under a still camera. Keep at least 30% new colour.
    let weight=mix(0.70,0.56,smoothstep(0.75,8.,motion));
    return vec4f(mix(c,old,weight*confidence),dist);
}

@fragment fn composite(@builtin(position) pos:vec4f)->Output {
    let size=vec2f(textureDimensions(world));
    let px=1./size;
    let uv=pos.xy*px;
    let current=textureLoad(world,vec2i(pos.xy),0);
    let input=current.rgb;
    var c=mix(input,filter_edge(input,uv,px),0.42);
    if current.a<0.999 {c=reflection_color(c,uv,size,current.a);}
    if frame.params.y<0.5{
        let dark=1.-smoothstep(-0.13,0.29,frame.sun.y);
        let ao=occlusion(pos.xy,size);
        c*=mix(vec3f(0.96,0.97,1.00)*ao,vec3f(1.),smoothstep(0.05,0.66,luma(c))*0.34);
        if dark>0.0 {c+=scatter(uv,px)*dark*0.66;}
        // Gentle toe and highlight roll-off, with a little warm-cool separation.
        let lum=luma(c);
        c=mix(vec3f(lum),c,1.095);
        c+=c*(1.-c)*(c-0.37)*0.38;
        let vignette=dot(uv-0.5,uv-0.5);
        c*=1.-vignette*vignette*0.21;
    }
    // Accumulate the bounded detail from this sample along with its colour.
    // Adding it after the resolve would reintroduce the current jitter.
    let wide=px*1.15;
    let soft=0.25*(sample_scene(uv+wide)+sample_scene(uv-wide)
        +sample_scene(uv+wide*vec2f(1.,-1.))+sample_scene(uv+wide*vec2f(-1.,1.)));
    let edge=clamp(input-soft,vec3f(-0.14),vec3f(0.14));
    // A wider pass separates volumes, as studio renders do. Bound it on
    // luminance so that bright trim never grows a halo.
    let broad=px*size.y*0.0062;
    let mass=0.25*(luma(sample_scene(uv+broad))+luma(sample_scene(uv-broad))
        +luma(sample_scene(uv+broad*vec2f(1.,-1.)))+luma(sample_scene(uv+broad*vec2f(-1.,1.))));
    let relief=clamp(luma(input)-mass,-0.16,0.16)*select(0.17,0.,frame.params.y>0.5);
    let accumulated=resolve(pos.xy,uv,px,clamp(c*(1.+relief)+edge*0.27,vec3f(0.),vec3f(1.)));
    let resolved=clamp(accumulated.rgb,vec3f(0.),vec3f(1.));
    let linear=select(pow((resolved+0.055)/1.055,vec3f(2.4)),resolved/12.92,resolved<=vec3f(0.04045));
    return Output(vec4f(select(resolved,linear,frame.params.w>0.5),1.),accumulated);
}
