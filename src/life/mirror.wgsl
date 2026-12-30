// Frame.light is the studio softbox projection while the mirror is bound.
// Only a changed pose, material or viewing angle repaints either texture.
@vertex fn mirror_cast(b:Body)->@builtin(position) vec4f{
    return frame.light*vec4f(person_place(b,b.at),1.);
}
@vertex fn mirror_adorn(i:In)->@builtin(position) vec4f{
    return frame.light*vec4f(home_position(i),1.);
}
fn key_visibility(p:vec3f,n:vec3f)->f32{
    let unit=frame.sun.w;
    let at=(frame.light*vec4f(p+n*unit*0.96,1.)).xyz;
    let uv=at.xy*vec2f(0.5,-0.5)+0.5;
    if any(abs(uv-0.5)>vec2f(0.496)){return 1.;}
    let step_uv=1./vec2f(textureDimensions(shade_map));
    // The centre of the light casts a sharp contact. Widen the sample
    // pattern when the occluder is farther away, for a soft brim or bang.
    let centre=uv/step_uv;
    var blocker=textureLoad(shade_map,vec2i(centre),0);
    let reach=clamp(0.0045/unit,2.,9.);
    var scan=vec2f(1.,0.);
    for(var i=0u;i<8u;i++){
        blocker=min(blocker,textureLoad(shade_map,vec2i(centre+scan*reach),0));
        scan=mat2x2f(0.70711,0.70711,-0.70711,0.70711)*scan;
    }
    let gap=max(0.,(at.z-blocker)*4.);
    let disk=step_uv*clamp(gap*0.245/unit,1.45,reach*1.6);
    let z=at.z-(unit*0.38+0.00025)*0.25;
    var sum=0.;
    var d=vec2f(0.8,0.6);
    for(var i=0u;i<24u;i++){
        d=mat2x2f(-0.73737,0.67549,-0.67549,-0.73737)*d;
        let point=d*sqrt((f32(i)+0.4)/24.);
        sum+=textureSampleCompareLevel(shade_map,shade_sampler,uv+disk*point,z);
    }
    return sum/24.;
}

// A warm key and a large cool bounce card. The back light separates the
// edges of the hair and the far shoulder from the background.
fn portrait_light(p:vec3f,n:vec3f,c:vec3f,rough:f32,open:f32)->vec3f{
    let key=frame.sun.xyz;
    let visibility=key_visibility(p,n);
    let fill=normalize(vec3f(0.73,0.34,0.48));
    let back=normalize(vec3f(0.4,0.73,-0.55));
    let v=vec3f(0.,0.,1.);
    let soft=mix(0.18,0.37,blood);
    let k=saturate((dot(n,key)+soft)/(1.+soft))*mix(0.36+0.09*blood+0.15*(1.-glint),1.,visibility);
    let bounce=saturate((dot(n,fill)+0.45)/1.45);
    let edge=pow(1.-saturate(dot(n,v)),2.3);
    let rim=pow(saturate(dot(n,back)),2.)+0.18*edge;
    let warmth=mix(vec3f(1.),vec3f(1.10,0.82,0.75),(1.-k)*blood);
    let lit=vec3f(0.29,0.30,0.32)+n.y*0.07+vec3f(1.32,1.21,1.08)*k*warmth+vec3f(0.22,0.29,0.38)*bounce;
    let shine_key=shine(n,v,key,max(0.29,rough))*k;
    let spec=0.020*shine_key*glint+(0.25*rim+0.022*edge)*mix(1.,0.42,blood);
    return (c*c*lit+spec)*open;
}

fn portrait_finish(linear:vec3f)->vec4f{
    let x=max(linear,vec3f(0.));
    return vec4f(sqrt((x+0.23*x*x)/(1.+0.78*x+0.23*x*x)),1.);
}
@fragment fn mirror_person(i:Seen)->@location(0) vec4f{
    let mat=pigment(i,vec3f(0.,0.,1.));
    let c=mat.color;
    let glinting=mat.gloss*mix(c,vec3f(1.),0.28)*0.63;
    let n=normalize(i.normal);
    // Across a gap below the jaw we see the underside of the hair.
    // Its outwards normal faces the back light, hidden behind the locks.
    let underside=select(0.,1.-smoothstep(-0.38,0.14,n.z),i.kind==2u);
    let light=portrait_light(i.world,n,c,mat.rough,i.open);
    let lit=light+(glinting+mat.bounce*c*c)*i.open;
    return portrait_finish(mix(lit,c*c*0.25*i.open,underside));
}
@fragment fn mirror_accessory(i:Out)->@location(0) vec4f{
    let metal=i.size.w==35.||i.size.w==42.;
    let light=portrait_light(i.world,normalize(i.normal),i.tint.rgb,select(0.62,0.22,metal),1.);
    return portrait_finish(light);
}
