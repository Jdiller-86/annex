// Annex world materials. Distances in metres, colours authored in display space.
struct Frame {
    vp: mat4x4f,
    inv: mat4x4f,
    light: mat4x4f,
    eye_time: vec4f,
    sun: vec4f,
    params: vec4f,
}
@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var heights: texture_2d<f32>;
@group(0) @binding(2) var grain: texture_2d<f32>;
@group(0) @binding(3) var linear_repeat: sampler;
@group(0) @binding(4) var district: texture_2d<f32>;
@group(0) @binding(5) var crowns: texture_2d<f32>;
@group(1) @binding(0) var shade_map: texture_depth_2d;
@group(1) @binding(1) var shade_sampler: sampler_comparison;

struct In {
    @location(0) pos: vec3f,
    @location(1) norm: vec3f,
    @location(2) base: vec4f,
    @location(3) size: vec4f,
    @location(4) tint: vec4f,
}
struct Out {
    @builtin(position) clip: vec4f,
    @location(0) world: vec3f,
    @location(1) normal: vec3f,
    @location(2) tint: vec4f,
    @location(3) local: vec3f,
    @location(4) @interpolate(flat) size: vec4f,
    @location(5) face: vec3f,
}
struct Sky {
    @builtin(position) clip: vec4f,
    @location(0) dir: vec3f,
}

fn rotate(v:vec3f, a:f32)->vec3f {
    let c=cos(a);
    let s=sin(a);
    return vec3f(c*v.x-s*v.z,v.y,v.x*s+v.z*c);
}
fn place(i:In)->vec3f {
    let p=rotate(i.pos*i.size.xyz,i.base.w)+i.base.xyz;
    let sloped=i.size.w==7. || i.size.w==7.1 || i.size.w==13.;
    return p+vec3f(0.,select(0.,i.tint.w*i.pos.x*i.size.x,sloped),0.);
}

fn lattice(i:In)->vec2i {
    return vec2i((i.base.xz+5120.0)*0.125+i.pos.xz);
}

@vertex fn terrain_vertex(i:In)->Out {
    let grid=lattice(i);
    let h=textureLoad(heights,grid,0);
    let xz=vec2f(grid)*8.0-5120.0;
    let pos=vec3f(xz.x,h.x,xz.y);
    let n=vec3f(h.y,sqrt(max(0.0,1.0-dot(h.yz,h.yz))),h.z);
    return Out(frame.vp*vec4f(pos,1.0),pos,n,h,vec3f(0),i.size,n);
}
@vertex fn object_vertex(i:In)->Out {
    let p=place(i);
    var n=normalize(rotate(i.norm/i.size.xyz,i.base.w)+vec3f(0.,0.000001,0.));
    if i.size.w>=1. && i.size.w<1.3 {
        n=rotate(i.pos-vec3f(0.,0.46,0.),i.base.w);
    }
    return Out(frame.vp*vec4f(p,1.0),p,n,i.tint,i.pos*i.size.xyz,i.size,i.norm);
}
@vertex fn shadow_terrain(i:In)->@builtin(position) vec4f {
    let grid=lattice(i);
    let h=textureLoad(heights,grid,0).x;
    let xz=vec2f(grid)*8.0-5120.0;
    return frame.light*vec4f(xz.x,h,xz.y,1.0);
}
@vertex fn shadow_object(i:In)->@builtin(position) vec4f {
    return frame.light*vec4f(place(i),1.0);
}
@vertex fn sky_vertex(@builtin(vertex_index) id:u32)->Sky {
    let xy=array<vec2f,3>(vec2f(-1,-1),vec2f(3,-1),vec2f(-1,3))[id];
    let p=frame.inv*vec4f(xy,0.5,1.0);
    return Sky(vec4f(xy,1.0,1.0),p.xyz/p.w-frame.eye_time.xyz);
}

fn brightness()->f32 {
    return smoothstep(-0.19,0.17,frame.sun.y);
}
fn horizon()->vec3f {
    let warmth=1.0-smoothstep(0.0,0.41,abs(frame.sun.y));
    return mix(vec3f(0.022,0.042,0.090),mix(vec3f(0.60,0.75,0.88),vec3f(1.04,0.52,0.26),warmth),brightness());
}
fn finish(rgb:vec3f)->vec4f {
    let luminous=max(rgb,vec3f(0.0));
    let film=clamp(luminous*(1.0+luminous*0.22)/(1.0+luminous*0.72),vec3f(0.),vec3f(1.));
    let c=select(sqrt(film),film,frame.params.w>0.5);
    return vec4f(c,1.0);
}

fn sky_color(dir:vec3f)->vec3f {
    let a=max(0.0, dot(frame.sun.xyz,dir));
    let top=mix(vec3f(0.002,0.006,0.022),vec3f(0.085,0.29,0.59),brightness());
    let sky=mix(horizon(),top,pow(clamp(dir.y,0.0,1.0),0.46));
    let glow=vec3f(1.0,0.80,0.54)*(pow(a,16.)*0.38+pow(a,490.)*1.35+smoothstep(0.99991,0.99997,a)*9.);
    return sky+glow*brightness();
}

@fragment fn sky_fragment(i:Sky)->@location(0) vec4f {
    let dir=normalize(i.dir);
    let uv=(dir.xz/max(dir.y,0.065))*0.133+frame.eye_time.xz*0.000062;
    let offset=vec2f(frame.eye_time.w*0.00054,0.0);
    let vapor=textureSample(grain,linear_repeat,uv+offset).r*0.72+
        textureSample(grain,linear_repeat,uv*3.17+offset*2.).g*0.28;
    let clouds=smoothstep(0.515,0.73,vapor)*smoothstep(0.04,0.32,dir.y);
    let white=mix(vec3f(0.016,0.035,0.062),vec3f(1.13,1.12,1.07),brightness());
    var rgb=mix(sky_color(dir),white*clamp(vapor*1.55,0.7,1.2),clouds*0.77);
    // The survey area has a hard boundary. The table outside it stays neutral at map scale.
    let outer=mix(vec3f(0.009,0.019,0.03),vec3f(0.053,0.098,0.134),brightness());
    rgb=mix(rgb,outer,smoothstep(0.06,0.55,-dir.y)*smoothstep(480.,3200.,frame.eye_time.y));
    return finish(rgb);
}

fn sun_shadow(p:vec3f,n:vec3f)->f32 {
    let point=frame.light*vec4f(p+n*(0.04+frame.params.x*0.00026),1.);
    let uv=point.xy*vec2f(0.5,-0.5)+0.5;
    let border=max(abs(point.x),abs(point.y));
    let s=textureSampleCompareLevel(shade_map,shade_sampler,uv,point.z-0.000017);
    return mix(s,1.0,smoothstep(0.86,0.997,border));
}

fn atmosphere(c:vec3f,dist:f32)->vec3f {
    let fog=1.-exp(-dist*mix(0.000107,0.000012,smoothstep(800.,7600.,frame.eye_time.y)));
    return mix(c,horizon(),fog*0.85);
}

fn data_color(rgb:vec3f,p:vec3f)->vec3f {
    if frame.params.y<0.5 { return rgb; }
    let sample=textureSampleLevel(district,linear_repeat,clamp(p.xz/10240.+0.5,vec2f(0.002),vec2f(0.998)),0.);
    let lum=dot(rgb,vec3f(0.25,0.65,0.1));
    let base=vec3f(lum*0.63+0.058)*vec3f(0.84,0.92,1.0);
    return mix(base,sample.rgb*sample.rgb*(0.70+0.65*lum),sample.a);
}

// Dielectric GGX microfacet with Smith masking, Schlick Fresnel and a sky irradiance term.
fn lit(p:vec3f,n:vec3f,col:vec3f,rough:f32,metal:f32,ao:f32,emit:vec3f)->vec3f {
    let v=normalize(frame.eye_time.xyz-p);
    let l=frame.sun.xyz;
    let h=normalize(l+v);
    let nl=clamp(dot(n,l),0.,1.);
    let nv=max(dot(n,v),0.005);
    let nh=max(dot(n,h),0.);
    let hv=max(dot(h,v),0.);
    let a=rough*rough;
    let a2=a*a;
    let den=nh*nh*(a2-1.)+1.;
    let d=a2/(3.14159*den*den+0.00003);
    let k=(rough+1.)*(rough+1.)/8.;
    let gg=0.25/((nv*(1.-k)+k)*(nl*(1.-k)+k));
    let base=col*col;
    let f0=mix(vec3f(0.036),base,metal);
    let fresnel=f0+(1.-f0)*pow(1.-clamp(hv,0.,1.),5.);
    let spec=min(vec3f(3.),fresnel*d*gg);
    let day=brightness();
    let irradiance=mix(vec3f(0.041,0.08,0.181),vec3f(0.44,0.51,0.64),day);
    let ambient=base*irradiance*(0.68+n.y*0.32)*ao;
    let sunshine=mix(vec3f(1.42,0.49,0.16),vec3f(1.15,1.065,0.95),smoothstep(0.04,0.51,l.y));
    let visibility=sun_shadow(p,n)*smoothstep(-0.015,0.18,l.y);
    let direct=(base*(1.-metal)*(1.-fresnel)+spec*3.14159)*sunshine*nl*visibility;
    let reflectance=fresnel*sky_color(reflect(-v,n))*(1.-rough)*(1.-rough);
    return ambient+direct+reflectance+emit;
}

@fragment fn terrain_fragment(i:Out)->@location(0) vec4f {
    let p=i.world;
    let d=distance(p,frame.eye_time.xyz);
    let large=textureSample(grain,linear_repeat,p.xz/1550.);
    let small=textureSample(grain,linear_repeat,p.xz/168.);
    let detail=textureSample(grain,linear_repeat,p.xz/15.);
    let n=normalize(i.normal+vec3f(small.g-0.5,0.,small.r-0.5)*0.19+vec3f(detail.b-0.5,0.,detail.a-0.5)*0.105);
    let moisture=i.tint.w+0.33*(large.r-0.5)+0.23*(small.g-0.5);
    let grass=mix(vec3f(0.68,0.60,0.36),vec3f(0.265,0.406,0.20),smoothstep(0.16,0.84,moisture));
    let stone=vec3f(0.48,0.46,0.435)*(0.72+large.g*0.45+small.r*0.21);
    let rock=smoothstep(0.13,0.49,1.-n.y+max(p.y-225.,0.)*0.0014+0.15*(small.r-0.5));
    let silt=vec3f(0.72,0.655,0.49);
    let shore=smoothstep(0.59,3.5,p.y+1.5*(small.g-0.5));
    let turf=textureSample(grain,linear_repeat,p.xz/5.7);
    let blades=textureSample(grain,linear_repeat,p.xz/1.6);
    let turf_detail=0.50+0.22*turf.g+0.32*turf.b+0.27*turf.a+0.19*blades.b;
    let albedo=turf_detail*mix(silt,mix(grass,stone,rock),shore)*(0.72+0.24*large.g+0.21*small.r+0.13*detail.b+0.10*(detail.a-0.5));
    var c=lit(p,n,albedo,0.87,0.,1.,vec3f(0.));
    let squares=p.xz/16.;
    let lines=abs(fract(squares-0.5)-0.5)/max(fwidth(squares),vec2f(0.001));
    let edge=1.-smoothstep(0.1,0.95,min(lines.x,lines.y));
    c=mix(c,vec3f(0.78,0.91,1.),edge*0.26*frame.params.z*(1.-smoothstep(480.,1550.,d)));
    return finish(atmosphere(data_color(c,p),d));
}

fn water(p:vec3f,dist:f32)->vec3f {
    let uv=p.xz*vec2f(0.008,0.019);
    let motion=vec2f(0.008,-0.003)*frame.eye_time.w;
    let level=max(0.,log2(max(1.,dist*0.007)));
    let a=textureSampleLevel(grain,linear_repeat,uv+motion,level);
    let b=textureSampleLevel(grain,linear_repeat,uv.yx*0.34+motion.yx,level*0.84);
    let wave=(a.rg+b.gr-1.)*0.22;
    let n=normalize(vec3f(wave.x,1.,wave.y));
    let v=normalize(frame.eye_time.xyz-p);
    let f=0.11+0.87*pow(1.-clamp(dot(n,v),0.,1.),4.);
    let sample=textureLoad(heights,vec2i((p.xz+5120.)/8.+0.5),0);
    let deep=smoothstep(0.,6.,-sample.r+1.7*(b.r-0.5));
    let bottom=mix(vec3f(0.116,0.315,0.27),vec3f(0.012,0.095,0.153),deep);
    let reflected=sky_color(reflect(-v,n));
    let glint=pow(max(dot(reflect(-v,n),frame.sun.xyz),0.),240.);
    let scatter=bottom*(0.12+brightness()*(0.67+wave.y));
    return (mix(scatter,reflected,f)+glint*vec3f(1.9,1.61,1.24)*brightness())*(0.48+0.52*sun_shadow(p,n));
}

@fragment fn object_fragment(i:Out)->@location(0) vec4f {
    let p=i.world;
    let dist=distance(p,frame.eye_time.xyz);
    let k=i.size.w;
    let noise=textureSample(grain,linear_repeat,(p.xz+p.y*vec2f(0.6,1.))/13.);
    if k==2. {
        return finish(atmosphere(water(p,dist),dist));
    }
    var n=normalize(i.normal);
    var col=i.tint.rgb;
    var rough=0.77;
    var metal=0.;
    var emit=vec3f(0.);
    var ao=1.;
    if k>=1. && k<1.3 {
        let tile=vec2f(select(0.,1.,k>1.05),i.face.z);
        let uv=(tile+i.face.xy)*0.5;
        let mip=clamp(log2(max(1.,dist*0.42/i.size.x)),0.,6.5);
        let leaf=textureSampleLevel(crowns,linear_repeat,uv,mip);
        let look=normalize(frame.eye_time.xyz-p);
        let top_visibility=smoothstep(0.46,0.72,look.y);
        if leaf.a*select(1.,top_visibility,i.face.z>0.5)<0.49 {discard;}
        let grain_normal=vec3f(noise.b-0.5,noise.r-0.34,noise.a-0.5)*0.46;
        n=normalize(i.normal+grain_normal+vec3f(0.,0.11,0.)+normalize(frame.eye_time.xyz-p)*(leaf.b-0.42));
        let bark=mix(col,vec3f(0.32,0.24,0.18),leaf.g);
        col=bark*(0.30+leaf.r*1.08)*(0.63+noise.b*0.4+noise.a*0.31);
        ao=0.59+0.38*clamp(i.local.y/i.size.y,0.,1.);
        emit=col*col*max(0.,-dot(n,frame.sun.xyz))*0.51*brightness();
    } else if k==1.5 {
        col*=0.88+0.20*noise.g;
    }
    if k==7. {
        let z=abs(i.local.z);
        let width=i.size.z;
        let highway=width>24.;
        let lane_count=select(select(1.,2.,width>14.),3.,highway);
        let kerb=width*0.5-select(1.55,1.25,highway);
        let lane=kerb/lane_count;
        let lane_x=i.local.x+i.size.x*0.5;
        let fade=1.-smoothstep(230.,680.,dist);
        let lines=abs(fract(z/lane+0.5)-0.5)*lane;
        let strip=1.-smoothstep(0.05,0.105+dist*0.00011,lines);
        let dashed=select(0.,1.,fract(3.*lane_x/i.size.x)<0.49 || z>kerb-0.4);
        col*=0.80+0.18*noise.r+0.19*noise.b+0.08*noise.a;
        if z<kerb {
            let marking=select(vec3f(0.86,0.85,0.80),vec3f(0.97,0.77,0.27),z<0.3);
            col=mix(col,marking,strip*dashed*fade);
            if highway && z<0.55 {col=vec3f(0.50,0.49,0.44);}
        } else if !highway {
            let slab=select(0.92,0.66,fract(lane_x*0.56)<0.035 || z<kerb+0.15);
            col=vec3f(0.69,0.675,0.64)*slab*(0.93+noise.b*0.14);
        }
        if n.y<0.4 {col=vec3f(0.44,0.435,0.42);}
    } else if k==7.2 {
        col*=0.84+noise.b*0.25;
    } else if k==8. {
        let border=min(i.size.x*0.5-abs(i.local.x),i.size.z*0.5-abs(i.local.z));
        let stripes=step(0.82,fract((i.local.x+i.local.z)/6.));
        col*=0.72+0.07*i.tint.w+0.09*stripes;
        col=mix(col,vec3f(0.98),0.49*(1.-smoothstep(0.13,0.35,border)));
        emit=col*0.075;
    } else if k==12. {
        emit=col*col*(0.22+i.tint.w+3.*(1.-brightness()));
    } else if k==13. {
        return finish(col*col*1.27);
    }
    let c=lit(p,n,col,rough,metal,ao,emit);
    return finish(atmosphere(data_color(c,p),dist));
}
