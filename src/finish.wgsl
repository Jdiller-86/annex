// Two passes over the finished scene, both display-referred. The first merges
// the raw picture with its own past. The second grades the steady result, so
// that no filter ever amplifies the jitter of a single frame.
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
    raster:vec4f,  // jitter in screen pixels, block range, detail scale
    previous_light:mat4x4f,
    shadow_blend:vec4f,  // previous light extent and contribution
}
@group(0) @binding(0) var<uniform> frame:Frame;
@group(0) @binding(1) var world:texture_2d<f32>;
@group(0) @binding(2) var linear_clamp:sampler;
@group(0) @binding(3) var zbuffer:texture_depth_2d;
@group(0) @binding(4) var previous:texture_2d<f32>;
// Contact shadow, and the number of frames behind the colour.
@group(0) @binding(5) var backing:texture_2d<f32>;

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
    let dist=near/(z+(1.-z)*(near/frame.lens.w));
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
    return clamp(1.-total*(2.76/16.)*fade,0.465,1.);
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

// Whether the surface at a point is wider than a few pixels.
fn solidity(at:vec2f,size:vec2f)->f32 {
    let z=view_pos(at,size,1.).z;
    var near=0;
    for(var i=0;i<4;i++) {
        let step=vec2f(f32(i%2)*2.-1.,f32(i/2)*2.-1.)*vec2f(3.,2.2);
        if abs(view_pos(clamp(at+step,vec2f(0.5),size-0.5),size,1.).z-z)<2.+0.03*z {near++;}
    }
    return smoothstep(1.,4.,f32(near));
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
    if ray.y>=-0.012 {return c;}
    var start=eye+ray*(-eye.y/ray.y);
    // Reuse the water normal that formed the highlights. A second, unrelated
    // wave here produces regular gaps in reflections at shallow angles.
    var pitch=clamp((material-0.25)/1.6,ray.y*0.63,0.15);
    var visibility=0.83*pow(1.-abs(ray.y),1.85)*(1.-smoothstep(360.,940.,frame.lens.y))*smoothstep(0.012,0.040,-ray.y);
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
    // A ripple tips the reflected ray sideways too. Reuse the slope
    // across the nearest texels rather than introducing a second wave.
    var slide=vec2f(0.);
    if !road {
        let left=max(vec2i(uv*size)-vec2i(1,0),vec2i(0));
        let right=min(vec2i(uv*size)+vec2i(1,0),vec2i(size)-1);
        let a=textureLoad(world,left,0).a;
        let b=textureLoad(world,right,0).a;
        let yaw=select(clamp(b-a,-0.07,0.07)*0.28,0.,a>=0.5 || b>=0.5);
        slide=vec2f(-ray.z,ray.x)*yaw;
    }
    let dir=normalize(vec3f(ray.x+slide.x,-ray.y+pitch,ray.z+slide.y));
    // Start each frame at another depth. The gaps between the steps then
    // even out over a few frames, instead of leaving holes in a thin bridge.
    if !road {step*=0.939+0.123*fract(frame.camera.y*0.618+dot(uv*size,vec2f(0.004,0.007)));}
    // Project the origin and direction once. A point at distance d has
    // homogeneous coordinates origin + d * stride. The visibility fade
    // ends at 345 m, including the near end of a possible hit interval.
    let origin=frame.vp*vec4f(start,1.);
    let stride=frame.vp*vec4f(dir,0.);
    var distance=step;
    var prior=0.;
    for(var i=0;i<select(38,19,road);i++){
        let q=origin+stride*distance;
        if q.w<=0. || prior>=345. {break;}
        let st=q.xy/q.w*vec2f(0.5,-0.5)+0.5;
        if any(st<vec2f(0.)) || any(st>=vec2f(1.)){break;}
        let delta=q.w-depth_at(textureLoad(zbuffer,vec2i(st*size),0));
        if delta>0. && delta<(2.4*step+3.) {
            var lo=prior;
            var hi=distance;
            var hit=st;
            for(var j=0;j<4;j++){
                let m=0.5*(lo+hi);
                let clip=origin+stride*m;
                let coord=clip.xy/clip.w*vec2f(0.5,-0.5)+0.5;
                if clip.w>view_pos(coord*size,size,1.).z {hi=m;hit=coord;}else{lo=m;}
            }
            let surface=textureSampleLevel(world,linear_clamp,hit,0.);
            // Keep the original water cutoff to reject bilinearly filtered
            // shoreline pixels. A puddle must hit a fully opaque object.
            // A cable is too fine to mirror and would only leave sparks.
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
                let drag=vec2f(0.,2.3)/size;
                let color=surface.rgb*0.4+0.3*(sample_scene(hit+drag)+sample_scene(hit-drag));
                return mix(c,color*vec3f(0.86,0.94,0.98),amount*0.9*solidity(hit*size,size));
            }
        }
        prior=distance;
        step*=select(1.128,1.254,road);
        distance+=step;
    }
    return c;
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
fn depth_at(z:f32)->f32 {
    return frame.camera.x/(z+(1.-z)*(frame.camera.x/frame.lens.w));
}
struct Memory {
    @location(0) color:vec4f,      // colour and distance
    @location(1) backing:vec4f,
}
// Frames in the running mean. Two rounds of the jitter leave no visible beat.
const REST:f32=22.;
const MOVING:f32=6.;
// Water is never at rest. A long mean would wash its waves away.
const LIQUID:f32=7.;
// People move while the camera rests. A long mean would leave the last smile
// on a face. Reserve bytes 126..141 between wave slopes and wet roads.
const LIVING:f32=9.;

@fragment fn accumulate(@builtin(position) pos:vec4f)->Memory {
    let at=vec2i(pos.xy);
    let extent=vec2i(textureDimensions(world));
    let size=vec2f(extent);
    let px=1./size;
    let uv=pos.xy*px;
    let current=textureLoad(world,at,0);
    var c=current.rgb;
    let tag=current.a*255.;
    let alive=tag>125.5 && tag<141.5;
    let gesture=saturate((tag-126.)/15.);
    let animated=select(0.,gesture*gesture,alive);
    let matter=select(current.a,1.,alive);
    // Colours and distances which this pixel may show at another jitter.
    var lo=c;
    var hi=c;
    var sum=vec3f(0.);
    var square=vec3f(0.);
    let z=textureLoad(zbuffer,at,0);
    var front=z;
    var back=z;
    for(var y=-1;y<=1;y++){
        for(var x=-1;x<=1;x++){
            let q=clamp(at+vec2i(x,y),vec2i(0),extent-1);
            let s=textureLoad(world,q,0).rgb;
            let d=textureLoad(zbuffer,q,0);
            lo=min(lo,s);
            hi=max(hi,s);
            sum+=s;
            square+=s*s;
            front=max(front,d);
            back=min(back,d);
        }
    }
    // Store distance in eight-metre units. The longest lens puts
    // the far plane well beyond the 65,504 limit of half floats.
    let dist=depth_at(z)*0.125;
    var shade=1.;
    if frame.params.y<0.5 && matter>=0.5 {shade=occlusion(pos.xy,size);}
    // Reflections are not in the neighbours. Shift their range instead.
    var shift=vec3f(0.);
    if matter<0.999 {
        let seen=reflection_color(c,uv,size,matter);
        shift=seen-c;
        c=seen;
    }
    // Follow the nearest surface, so that an edge moves with its object.
    let hp=frame.reproject*vec4f((uv-0.5)*vec2f(2.,-2.),front,1.);
    if frame.camera.z<0.5 || any(abs(hp.xy)>=vec2f(hp.w)) {
        return Memory(vec4f(filter_edge(c,uv,px),dist),vec4f(shade,1.,0.,0.));
    }
    let old_uv=hp.xy/hp.w*vec2f(0.5,-0.5)+0.5;
    let motion=length((old_uv-uv)/px);
    let still=motion<1./256.;
    let prev=textureSampleLevel(previous,linear_clamp,old_uv,0.);
    let memory=textureSampleLevel(backing,linear_clamp,old_uv,0.).rg;
    // The past is valid when it lies between the distances around this pixel,
    // seen from the previous camera. That keeps silhouettes, and still drops
    // whatever a passing object has uncovered.
    let a=depth_at(front)*hp.w;
    let b=depth_at(back)*hp.w;
    let prior_depth=prev.a*8.;
    let miss=max(max(a-prior_depth,prior_depth-b),0.)/max(3.,a);
    // At a fixed camera a needle can cover a different fraction of a
    // pixel at every sample. Crossing that depth edge alone should not
    // replace the running average with a single bright patch of sky.
    // The colour bounds below still release newly exposed surfaces.
    let valid=1.-smoothstep(0.02,0.10,miss)*select(1.,0.12,still && matter>=0.999);
    var history=prev.rgb;
    if !still {history=history_color(old_uv,px);}
    // Clip toward the mean of the surroundings. At rest the full range is
    // allowed, or thin rails and window bars would blink with the jitter.
    let mean=sum/9.;
    let spread=sqrt(max(square/9.-mean*mean,vec3f(0.)));
    let reach=mix(1.9,1.25,smoothstep(0.,1.5,motion));
    let low=max(lo,mean-spread*reach)-0.012+shift;
    let high=min(hi,mean+spread*reach)+0.012+shift;
    // Screen reflections exist only at this pixel. One miss must not
    // evict the last few hits, especially under a bridge or a tree.
    let tolerance=select(0.,0.165,matter<0.5);
    let bounded=clamp(history,select(low,lo-0.02+shift,still&&!alive)-tolerance,
        select(high,hi+0.02+shift,still&&!alive)+tolerance);
    // Something new passed by. Forget most of what stood here before.
    let changed=smoothstep(0.03,0.22,length(bounded-history));
    // The point under a zoom anchor barely moves in screen space. Its
    // neighbours still expand or contract, so a long stationary history
    // smears roofs towards the anchor. Track the change of scale as well.
    // For a variable lens, a change in focal length also scales the
    // image. Measure magnification on the surface being followed.
    let magnification=length(frame.reproject[0].xy)/hp.w;
    let zoom=smoothstep(0.0008,0.009,abs(magnification-1.));
    let travel=max(motion,zoom);
    let limit=mix(select(select(REST,LIQUID,matter<0.5),LIVING,alive),MOVING,smoothstep(0.02,1.,travel));
    // Looking across a planning view, a slim column can be less than
    // one pixel wide. Carry it through more of the sample sequence than
    // on a street where a zoom reveals entirely new surfaces.
    let planning=smoothstep(0.5,0.86,1.-frame.lens.x);
    // In a region view a single farm or a tower can fit in a few
    // pixels. On a fast change of scale favour the current footprint.
    let regional=smoothstep(1850.,3650.,depth_at(front)*frame.lens.x);
    let advance=mix(2.86,mix(1.15,2.35,regional),planning);
    let frames=min(memory.g*valid*(1.-0.85*changed)*(1.-animated)+1.,limit-advance*zoom);
    // Reconstruct the current sample at the unjittered centre during
    // zoom. Keep the full subpixel sequence when the lens settles.
    if zoom>0. {
        c=mix(c,sample_scene(uv+frame.raster.xy*px)+shift,zoom*0.91);
    }
    // Centre samples carry a little more weight while a facade changes
    // scale. A disocclusion still has no history, even at a corner sample.
    let weight=1.+zoom*valid*(0.2-1.2*dot(frame.raster.xy,frame.raster.xy));
    let blend=min(1.,weight/frames);
    if frames<2. {c=filter_edge(c,uv,px);}
    // A twig over a distant wall can move several pixels further than
    // its background. One history sample cannot follow both velocities.
    // At such edges include a little more of the current spatial support,
    // leaving aligned surfaces and a settled camera completely untouched.
    let rear=hp+frame.reproject[2]*(back-front);
    let slip=length(0.5*size*(hp.xy/hp.w-rear.xy/max(0.0001,rear.w)));
    let crossing=smoothstep(0.54,2.35,slip);
    c=mix(c,mean+shift,0.32*crossing);
    return Memory(vec4f(mix(bounded,c,blend),dist),
                  vec4f(mix(memory.r,shade,select(blend,max(blend,0.34),alive)),frames,0.,0.));
}

@fragment fn composite(@builtin(position) pos:vec4f)->@location(0) vec4f {
    let size=vec2f(textureDimensions(world));
    let px=1./size;
    let uv=pos.xy*px;
    let input=textureLoad(world,vec2i(pos.xy),0).rgb;
    let memory=textureLoad(backing,vec2i(pos.xy),0).rg;
    var c=input;
    if frame.params.y<0.5{
        let dark=1.-smoothstep(-0.13,0.29,frame.sun.y);
        let ao=memory.r;
        c*=mix(vec3f(0.96,0.97,1.00)*ao,vec3f(1.),smoothstep(0.05,0.66,luma(c))*0.34);
        if dark>0.0 {c+=scatter(uv,px)*dark*0.66;}
        // Gentle toe and highlight roll-off, with a little warm-cool separation.
        let lum=luma(c);
        c=mix(vec3f(lum),c,1.062);
        c+=c*(1.-c)*(c-0.397)*0.49;
        let vignette=dot(uv-0.5,uv-0.5);
        c*=1.-vignette*vignette*0.21;
    }
    // Averaging the jitter softens the picture by about half a pixel, and a
    // move by a little more. Even that out, or every stop would snap sharp.
    let gain=mix(0.86,0.45,smoothstep(MOVING,REST,memory.g))*smoothstep(1.,MOVING,memory.g);
    let wide=px*1.05;
    let soft=0.25*(sample_scene(uv+wide)+sample_scene(uv-wide)
        +sample_scene(uv+wide*vec2f(1.,-1.))+sample_scene(uv+wide*vec2f(-1.,1.)));
    // Most perceived edge detail is luminance. Temper the chroma
    // correction to avoid flashing gold fins and window frames.
    let residual=input-soft;
    let edge=clamp(mix(vec3f(luma(residual)),residual,0.56),vec3f(-0.11),vec3f(0.11));
    // A wider pass separates volumes, as studio renders do. Bound it on
    // luminance so that bright trim never grows a halo.
    let broad=px*size.y*0.0062;
    let mass=0.25*(luma(sample_scene(uv+broad))+luma(sample_scene(uv-broad))
        +luma(sample_scene(uv+broad*vec2f(1.,-1.)))+luma(sample_scene(uv+broad*vec2f(-1.,1.))));
    let relief=clamp(luma(input)-mass,-0.16,0.16)*select(0.265,0.,frame.params.y>0.5);
    let resolved=clamp(c*(1.+relief)+edge*gain,vec3f(0.),vec3f(1.));
    let linear=select(pow((resolved+0.055)/1.055,vec3f(2.4)),resolved/12.92,resolved<=vec3f(0.04045));
    return vec4f(select(resolved,linear,frame.params.w>0.5),1.);
}
