// Render the back of each local light's influence box, even if the viewer
// is inside. Read the resolved opaque depth to illuminate only visible surfaces.
struct Frame {
    vp:mat4x4f,
    inv:mat4x4f,
    light:mat4x4f,
    eye_time:vec4f,
    sun:vec4f,
    params:vec4f,
    camera:vec4f,
    reproject:mat4x4f,
}
@group(0) @binding(0) var<uniform> frame:Frame;
@group(0) @binding(1) var zbuffer:texture_depth_2d;

struct Light {
    @builtin(position) clip:vec4f,
    @location(0) @interpolate(flat) center:vec4f,
    @location(1) @interpolate(flat) axis:vec4f,
    @location(2) @interpolate(flat) radiance:vec4f,
}
const corners=array<u32,36>(0,2,3,0,3,1, 4,5,7,4,7,6,
                             0,4,6,0,6,2, 1,3,7,1,7,5,
                             0,1,5,0,5,4, 2,6,7,2,7,3);

@vertex fn box_vertex(@builtin(vertex_index) index:u32,
                      @location(0) center:vec4f,
                      @location(1) axis:vec4f,
                      @location(2) radiance:vec4f)->Light {
    let id=corners[index];
    let q=vec3f(vec3u(id,id>>1u,id>>2u)&vec3u(1))*2.-1.;
    // A beam is much narrower than a sphere. Bound its illuminated cone.
    let spot=axis.w>0.8;
    let extent=select(vec3f(1.),abs(axis.xyz)*0.52+vec3f(0.42,0.24,0.42),spot);
    let offset=select(vec3f(0.),axis.xyz*0.5,spot);
    let point=center.xyz+center.w*(offset+q*extent);
    return Light(frame.vp*vec4f(point,1.),center,axis,radiance);
}

@fragment fn shine(i:Light)->@location(0) vec4f {
    let uv=i.clip.xy/vec2f(textureDimensions(zbuffer));
    let depth=textureLoad(zbuffer,vec2i(i.clip.xy),0);
    let h=frame.inv*vec4f((uv-0.5)*vec2f(2.,-2.),depth,1.);
    let p=h.xyz/h.w;
    let n=cross(dpdy(p),dpdx(p));
    let ray=p-i.center.xyz;
    let r2=dot(ray,ray);
    let fraction=r2/(i.center.w*i.center.w);
    if fraction>=1. || depth>=1. {discard;}
    let v=ray*inverseSqrt(max(r2,0.00001));
    let normal=n*inverseSqrt(max(dot(n,n),0.0000000001));
    let cosine=max(0.,dot(-v,normal));
    let beam=dot(v,i.axis.xyz);
    let gate=smoothstep(i.axis.w,min(0.996,i.axis.w+select(0.48,0.062,i.axis.w>0.8)),beam);
    let radial=(1.-fraction)*(1.-fraction)/(1.+fraction*i.radiance.w);
    let diffuse=select(0.18+cosine*0.88,0.31+0.66*abs(normal.y),i.axis.w>0.8);
    return vec4f(i.radiance.rgb*radial*gate*diffuse,0.);
}
