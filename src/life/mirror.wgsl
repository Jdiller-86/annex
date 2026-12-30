// A warm key and a large cool bounce card. The back light separates the
// edges of the hair and the far shoulder from the background.
fn portrait_light(n:vec3f,c:vec3f,rough:f32,open:f32)->vec3f{
    let key=normalize(vec3f(-0.56,0.71,0.77));
    let fill=normalize(vec3f(0.73,0.34,0.48));
    let back=normalize(vec3f(0.4,0.73,-0.55));
    let v=vec3f(0.,0.,1.);
    let soft=mix(0.18,0.46,blood);
    let k=saturate((dot(n,key)+soft)/(1.+soft));
    let bounce=saturate((dot(n,fill)+0.45)/1.45);
    let edge=pow(1.-saturate(dot(n,v)),2.3);
    let rim=pow(saturate(dot(n,back)),2.)+0.18*edge;
    let warmth=mix(vec3f(1.),vec3f(1.10,0.82,0.75),(1.-k)*blood);
    let lit=vec3f(0.37,0.36,0.36)+n.y*0.08+vec3f(1.09,0.98,0.89)*k*warmth+vec3f(0.28,0.34,0.42)*bounce;
    let shine_key=shine(n,v,key,max(0.29,rough))*k;
    let spec=0.023*shine_key*glint+0.18*rim+0.031*edge;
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
    let light=portrait_light(normalize(i.normal),c,mat.rough,i.open);
    return portrait_finish(light+(glinting+mat.bounce*c*c)*i.open);
}
@fragment fn mirror_accessory(i:Out)->@location(0) vec4f{
    let metal=i.size.w==35.||i.size.w==42.;
    let light=portrait_light(normalize(i.normal),i.tint.rgb,select(0.62,0.22,metal),1.);
    return portrait_finish(light);
}
