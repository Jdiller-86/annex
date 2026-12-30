// People: one skinned surface, painted by where each point rests on the
// body. The wardrobe pictures use the same paint in model/figure/mod.rs.
struct Person {
    turn:vec4f,
    at:vec4f,
    scale:vec4f,
    accent:vec4f,
    skin:vec4f,   // stubble
    lip:vec4f,    // blush
    brow:vec4f,   // weight
    iris:vec4f,   // how far the lids are closed
    eye:vec4f,    // place and radius in the face
    head:vec4f,   // origin and inverse scale
    mouth:vec4f,  // fullness, freckles, how far it is open, age
    upper:vec4f,  // second colour and print of the top
    lower:vec4f,  // the same below the waist
    cut:vec4f,    // hem, closure, hair kind, gaze
    bones:array<mat3x4f,22>,
}
@group(3) @binding(0) var<uniform> person:Person;
struct Body {
    @location(0) at:vec3f,
    @location(1) normal:vec4f,
    @location(2) paint:vec4f,
    @location(3) bones:vec4u,
    @location(4) weights:vec4f,
}
struct Seen {
    @builtin(position) clip:vec4f,
    @location(0) world:vec3f,
    @location(1) normal:vec3f,
    @location(2) rest:vec3f,
    @location(3) paint:vec3f,
    @location(4) open:f32,
    @location(5) @interpolate(flat) kind:u32,
}
fn person_turn(v:vec3f)->vec3f{
    let twice=2.*cross(person.turn.xyz,v);
    return v+person.turn.w*twice+cross(person.turn.xyz,twice);
}
fn person_place(b:Body)->vec3f{
    let p=vec4f(b.at,1.);
    var at=vec3f(0.);
    for(var i=0;i<4;i++){at+=(p*person.bones[b.bones[i]])*b.weights[i];}
    return person.at.xyz+person_turn(at*person.scale.xyz);
}
@vertex fn person_vertex(b:Body)->Seen{
    var n=vec3f(0.);
    for(var i=0;i<4;i++){n+=(vec4f(b.normal.xyz,0.)*person.bones[b.bones[i]])*b.weights[i];}
    let p=person_place(b);
    return Seen(frame.vp*vec4f(p,1.),p,person_turn(normalize(n/person.scale.xyz)),b.at,b.paint.rgb,b.normal.w,u32(b.paint.a*255.+0.5));
}
@vertex fn person_shade(b:Body)->@builtin(position) vec4f{return room.light*vec4f(person_place(b),1.);}
@vertex fn person_shade_garden(b:Body)->@builtin(position) vec4f{return frame.light*vec4f(person_place(b),1.);}

fn ease(a:f32,b:f32,x:f32)->f32{
    let t=saturate((x-a)/(b-a));
    return t*t*(3.-2.*t);
}
fn wrapped(x:f32)->f32{return abs(fract(x)-0.5);}
fn blob(x:f32,y:f32,rx:f32,ry:f32)->f32{return exp(-(x/rx)*(x/rx)-(y/ry)*(y/ry));}
fn dots(v:vec2f)->f32{return fract(sin(v.x*127.1+v.y*311.7)*43758.547);}

fn face_paint(base:vec3f,q:vec3f,px:f32)->vec3f{
    var c=base;
    if q.y< -0.15||dot(q,q)>0.03{return c;}
    let x=abs(q.x);
    let front=ease(0.,0.045,q.z);
    let rose=blob(x-0.045,q.y+0.027,0.02,0.016)*(0.22+0.5*person.lip.w)+0.3*blob(x,q.y+0.034,0.012,0.01);
    c*=mix(vec3f(1.),vec3f(1.05,0.82,0.79),rose*front);
    if person.mouth.y>0.{
        let a=vec2f(q.x*380.,q.y*380.+0.5*floor(q.x*380.));
        let dot=ease(0.74,0.86,dots(floor(a)))*ease(0.48,0.2,length(fract(a)-0.5))*blob(x-0.034,q.y+0.02,0.028,0.014);
        c*=mix(vec3f(1.),vec3f(0.72,0.58,0.5),dot*front);
    }
    if person.skin.w>0.{
        let low=ease(-0.03,-0.06,q.y+0.25*max(0.05-q.z,0.))*ease(-0.02,0.03,q.z);
        let grain=0.75+0.5*dots(floor(q.xy*1500.));
        c=mix(c,person.brow.rgb,person.skin.w*low*(1.-blob(x,q.y+0.0625,0.026,0.011))*grain*0.75);
    }
    if person.cut.z>1.5{
        let scalp=ease(0.,0.03,length(q-vec3f(0.,-0.03,0.105))-0.105)*ease(-0.055,-0.02,q.y);
        c=mix(c,person.brow.rgb*1.2,scalp*0.5);
    }
    if q.z<0.03{return c;}
    let ex=x-person.eye.x;
    let ey=q.y-person.eye.y;
    let r=person.eye.w;
    let k=r/0.0152;
    let lift=0.0016*(ex/r);
    let round=0.0205*k;
    let tall=0.0066*k;
    let up=length(vec2f(ex,ey-lift+round-tall*1.12))-round;
    let low=length(vec2f(ex,ey-lift-round+tall*0.8))-round;
    let near=ease(0.026,0.02,length(vec2f(ex,ey)));
    let above=ease(-0.001,0.001,ey);
    c*=1.-near*above*0.16*blob(up-0.0048,0.,0.0016,1.);
    c*=mix(vec3f(1.),vec3f(0.86,0.76,0.74),near*above*ease(0.0085,0.001,up)*0.55);
    let soft=min(px*0.5,0.002);
    let lash=near*ease(0.0019+soft,0.0009-soft,max(up,low));
    c=mix(c,vec3f(0.1,0.07,0.06),lash*(0.3+0.62*above));
    let along=(x-0.0125)/0.041;
    let t=saturate(along);
    let arch=0.0282+0.0042*sin(t*2.5)-0.002*along;
    let thick=0.0027*person.brow.w*(1.05-0.75*t)+soft;
    let brow=ease(1.25,0.55,abs(q.y-arch)/thick)*ease(-0.06,0.05,along)*ease(1.04,0.86,along);
    let hairs=mix(0.72+0.28*(sin(x*2300.+q.y*1500.)*0.5+0.5),0.86,ease(0.0004,0.0015,px));
    c=mix(c,person.brow.rgb,brow*0.8*hairs);
    c*=1.-0.62*blob(x-0.0062,q.y+0.0452,0.0033,0.0021)*ease(0.07,0.085,q.z);
    let u=min(x/0.0245,1.);
    let rest=-0.0628+0.0012*u*u;
    let bow=1.-0.22*blob(x,0.,0.0045,1.);
    let hi=rest+0.0082*person.mouth.x*(1.-u*u)*bow;
    let lo=rest-0.0098*person.mouth.x*pow(1.-u*u,0.75);
    let there=ease(0.045,0.06,q.z);
    let lips=ease(-0.0008,0.0006,hi-q.y)*ease(-0.0009,0.0006,q.y-lo)*ease(1.,0.93,u)*there;
    c=mix(c,person.lip.rgb*select(1.05,0.9,q.y>rest),lips*0.85);
    let gap=ease(0.0016,0.0009,abs(q.y-rest))*ease(1.,0.9,u)*there;
    let inner=select(vec3f(0.27,0.1,0.1),vec3f(0.9,0.87,0.82),person.mouth.z>0.2&&q.y>rest-0.0001);
    return mix(c,inner,gap*(0.6+0.4*min(person.mouth.z,1.)));
}
fn eye_paint(q:vec3f)->vec3f{
    let n=vec3f(q.x-person.eye.x*sign(q.x),q.y-person.eye.y,q.z-person.eye.z)/person.eye.w;
    let lid=0.75-1.35*person.iris.w;
    if person.iris.w>0.05&&n.y>lid{
        return mix(person.skin.rgb*0.9,vec3f(0.1,0.07,0.06),ease(0.12,0.04,n.y-lid));
    }
    let look=vec2f(n.x-person.cut.w,n.y-0.05);
    let d=length(look);
    let iris=person.iris.rgb;
    var c=vec3f(0.88,0.865,0.84)*(1.-0.32*ease(0.15,0.6,n.y));
    let rays=0.9+0.2*sin(atan2(look.y,look.x)*22.);
    c=mix(c,mix(iris*0.72,iris*1.55+0.06,ease(0.45,0.2,d))*rays,ease(0.565,0.53,d));
    c=mix(c,iris*0.22,ease(0.565,0.545,d)*ease(0.45,0.53,d));
    c=mix(c,vec3f(0.03),ease(0.27,0.235,d));
    return mix(c,vec3f(1.),ease(0.12,0.08,length(look+vec2f(0.17,-0.2))));
}
fn hair_paint(base:vec3f,at:vec3f,px:f32)->vec3f{
    let near=1.-ease(0.002,0.008,px);
    if person.cut.z>0.5{
        let q=(at+vec3f(sin(at.y*130.),sin(at.z*150.),sin(at.x*140.))*0.0035)*330.;
        let v=sin(q.x)*cos(q.y+1.)+sin(q.y)*cos(q.z+2.);
        return base*(0.86+0.16*v*near);
    }
    let turn=atan2(at.x,at.z+0.02);
    let fine=sin(turn*71.+6.*sin(turn*13.)+at.y*24.)*near;
    let wide=sin(turn*27.+3.*sin(at.y*21.))*(0.3+0.7*near);
    return base*(0.9+0.13*fine+0.14*wide)*(0.86+0.2*ease(-0.12,0.12,at.y));
}
// Inside is negative. Edges widen to a pixel, so prints never sparkle.
fn ink_edge(d:f32,px:f32)->f32{
    let s=max(0.0007,px*0.6);
    return 1.-smoothstep(-s,s,d);
}
fn cloth_paint(base:vec3f,at:vec3f,second:vec4f,top:bool,px:f32)->vec3f{
    let x=abs(at.x);
    let arm=top&&x>0.2;
    var u=atan2(at.x,at.z)*0.135;
    if arm{u=atan2(x-0.162-(1.378-at.y)*0.42,at.z+0.012-0.12*max(1.12-at.y,0.))*0.055;}
    let v=at.y;
    let ink=second.rgb;
    let fine=1.-ease(0.0012,0.004,px);
    var c=base;
    switch u32(second.a+0.5){
        case 1u:{c=mix(c,ink,ink_edge((wrapped(v/0.058)-0.25)*0.058,px));}
        case 2u:{c=mix(c,ink,0.75*ink_edge((wrapped(u/0.019+0.5)-0.075)*0.019,px));}
        case 3u:{
            c=mix(c,ink,0.36*ink_edge((wrapped(u/0.052)-0.24)*0.052,px)+0.36*ink_edge((wrapped(v/0.052)-0.24)*0.052,px));
            let lines=max(ink_edge((wrapped(u/0.052)-0.035)*0.052,px),ink_edge((wrapped(v/0.052)-0.035)*0.052,px));
            c=mix(c,vec3f(0.95,0.9,0.8),0.5*lines);
        }
        case 4u:{
            let row=floor(v/0.031);
            let q=vec2f(wrapped(u/0.036+row*0.5)*0.036,wrapped(v/0.031)*0.031);
            c=mix(c,ink,ink_edge(length(q)-0.0055,px));
        }
        case 5u:{
            let row=floor(v/0.055);
            let q=(fract(vec2f(u/0.06+row*0.37,v/0.055))-0.5)*vec2f(0.06,0.055);
            let petal=0.0125*(0.62+0.38*cos(atan2(q.y,q.x)*5.+row));
            let leaf=length((q-vec2f(0.017,-0.016))*vec2f(1.,2.1));
            c=mix(c,vec3f(0.36,0.5,0.32),0.8*ink_edge(leaf-0.0075,px));
            c=mix(c,ink,ink_edge(length(q)-petal,px));
            c=mix(c,vec3f(0.95,0.78,0.35),ink_edge(length(q)-0.0033,px));
        }
        case 6u:{
            c*=0.94+0.09*sin((u+v)*1900.)*(1.-ease(0.0004,0.0015,px));
            let worn=ease(0.02,0.09,at.z)*(ease(0.9,0.72,v)*0.55+blob(v-0.48,0.,0.08,1.)*0.35);
            c=mix(c,c*1.25+0.13,worn*(0.7+0.3*sin(v*60.+u*90.)));
        }
        case 7u:{c*=0.92+0.1*sin(u*620.)*fine;}
        case 8u:{c=mix(c,ink,ink_edge(abs(v-1.225)-0.053,px)*select(1.,0.,arm));}
        case 9u:{
            let zig=v-0.013*wrapped(u/0.036)*2.;
            c=mix(c,ink,ink_edge(abs(v-1.27)-0.0715,px)*ink_edge((wrapped(zig/0.027)-0.22)*0.027,px));
        }
        case 10u:{
            let zig=u+0.007*wrapped(v/0.02)*2.;
            c*=mix(0.985,0.9+0.17*ease(0.05,-0.05,wrapped(zig/0.011)-0.25),fine);
        }
        case 11u:{c=mix(c,ink,ink_edge(abs(at.z)-0.0125,px)*ease(0.1,0.115,x)*ease(0.96,0.95,v));}
        default:{c*=0.985+0.03*(dots(floor(vec2f(u,v)*900.))-0.5)*fine;}
    }
    if top{
        c*=1.-0.24*fine*ease(0.0022,0.0008,abs(v-person.cut.x-0.02));
        if person.cut.y>0.5&&person.cut.y<2.5&&at.z>0.&&x<0.02&&!arm&&v>select(0.,1.3,person.cut.y>1.5){
            c*=1.-0.24*fine*ease(0.0022,0.0008,abs(x-0.0135));
            c=mix(c,vec3f(0.93,0.9,0.84),ink_edge(length(vec2f(wrapped(v/0.075)*0.075,at.x))-0.0051,px));
        }
    }else{
        c*=1.-0.25*fine*ease(0.0024,0.001,abs(at.z-0.002))*ease(0.1,0.12,x);
        c*=1.-0.22*fine*ease(0.0024,0.001,abs(v-0.965));
    }
    return c;
}

@fragment fn person_fragment(i:Seen)->@location(0) vec4f{
    let p=i.world;
    let px=max(0.00005,length(fwidth(p))*0.56);
    let q=(i.rest-person.head.xyz)*person.head.w;
    let n=normalize(i.normal);
    let v=normalize(frame.eye_time.xyz-p);
    var c=i.paint;
    var rough=0.85;
    var gloss=0.;
    soft_light=0.3;
    switch i.kind{
        case 0u:{
            c=face_paint(c,q,px);
            rough=0.56;soft_light=0.62;blood=1.;
        }
        case 1u:{c=eye_paint(q);rough=0.12;soft_light=0.7;}
        case 2u:{
            c=hair_paint(c,q,px);rough=0.62;
            // Light runs around the head in a band across the strands.
            let l=normalize(vec3f(0.25,0.85,0.25)+v);
            let tilt=dot(n,l);
            gloss=0.3*pow(saturate(sqrt(max(0.,1.-(1.-tilt)*(1.-tilt)*2.2))),18.)*saturate(dot(n,v)+0.2);
        }
        case 3u:{c=cloth_paint(c,i.rest,person.upper,true,px);}
        case 4u:{c=cloth_paint(c,i.rest,person.lower,false,px);}
        case 5u:{rough=0.4;}
        default:{}
    }
    c=mix(c,person.accent.rgb,person.accent.a);
    // The far side of a body catches a little of the room behind it.
    let rim=pow(1.-saturate(dot(n,v)),3.)*0.55*i.open;
    let light=room_light(p,n,v,c,rough,0.,i.open)+room_level*(c*c*rim+gloss*mix(c,vec3f(1.),0.35)*i.open*0.6);
    return finish(light);
}
