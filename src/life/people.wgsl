// People: one skinned surface, painted by where each point rests on the
// body and moved by the muscles of the face. The wardrobe pictures use the
// same paint in model/figure/mod.rs and the same muscles in express.rs.
struct Person {
    turn:vec4f,
    at:vec4f,
    scale:vec4f,
    accent:vec4f,
    skin:vec4f,    // stubble
    lip:vec4f,     // blush
    brow:vec4f,    // weight
    iris:vec4f,    // freckles
    eye:vec4f,     // place and radius in the face
    lid:vec4f,     // half width, height above and below, tilt
    mouth:vec4f,   // height, half width, fullness above and below
    head:vec4f,    // origin and inverse scale
    look:vec4f,    // age, youth, gaze across and up
    hair:vec4f,    // how much of the roots shows on the skin
    streak:vec4f,  // how much of it shows
    arch:vec4f,    // height of the brows, rise, start and length
    act:array<vec4f,4>,
    upper:vec4f,   // second colour and print of the top
    lower:vec4f,   // the same below the waist
    cut:vec4f,     // hem, closure, eyeliner, lip gloss
    main:vec4f,
    cloth:vec4f,
    leather:vec4f,
    trim:vec4f,
    shadow:vec4f,  // how much of it is worn
    nose:vec4f,    // nostril position and width
    bones:array<mat2x4f,37>,
    movement:vec4f,  // change since the last submitted pose
    pad:array<vec4f,8>,
}
@group(3) @binding(0) var<uniform> person:Person;
struct Body {
    @location(0) at:vec3f,
    @location(1) normal:vec4f,
    @location(2) paint:vec4f,
    @location(5) uv:vec2f,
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
    @location(6) uv:vec2f,
}
fn ease(a:f32,b:f32,x:f32)->f32{
    let t=saturate((x-a)/(b-a));
    return t*t*(3.-2.*t);
}
fn bell(v:f32,r:f32)->f32{return exp(-(v/r)*(v/r));}
// Height of the upper and lower lid.
fn lid_edges(x:f32)->vec2f{
    let t=clamp(x/person.lid.x,-1.,1.);
    let e=1.-t*t;
    let a=t+0.07*e;
    let b=t-0.2*e;
    let line=person.lid.w*x;
    return vec2f(line+person.lid.y*pow(max(1.-a*a,0.),0.74),line-person.lid.z*pow(max(1.-b*b,0.),0.86));
}
// Where the lips meet.
fn parting(x:f32)->f32{
    let u=min(abs(x)/person.mouth.y,1.3);
    return person.mouth.x+0.0009*cos(u*4.6)*(1.-u*0.5)+0.0013*u*u-0.0004;
}
fn swing(q:vec3f,angle:f32)->vec3f{
    let y=q.y+0.022;
    let z=q.z+0.002;
    let s=sin(angle);
    let c=cos(angle);
    return vec3f(q.x,y*c-z*s-0.022,y*s+z*c-0.002);
}
const JAW=0.34;
fn warp(q:vec3f,low:bool)->vec3f{
    let front=ease(-0.03,0.025,q.z);
    if front<=0.||q.y< -0.17{return q;}
    let e0=person.act[0];
    let e1=person.act[1];
    let e2=person.act[2];
    let e3=person.act[3];
    let right=q.x>0.;
    let s=select(-1.,1.,right);
    let x=abs(q.x);
    let smile=select(e0.x,e0.y,right);
    let wide=e0.z;
    let outer=select(e2.y,e2.z,right);
    let frown=e2.w;
    let shut=select(e3.x,e3.y,right);
    var p=vec3f(x,q.y,q.z);
    // Lids slide over the ball.
    let to=p-person.eye.xyz;
    let r=length(to);
    var half=person.lid.x;
    if to.z>0.&&r<person.eye.w+0.010&&abs(to.x)<half*1.3{
        let edge=lid_edges(to.x);
        let fade=ease(1.3,0.95,abs(to.x)/half);
        let meet=edge.x+(edge.y-edge.x)*0.82;
        var y=to.y;
        if to.y>(edge.x+edge.y)*0.5{
            y+=ease(edge.x+0.0105,edge.x+0.0008,to.y)*fade*((meet-edge.x)*max(shut,0.)-0.0024*min(shut,0.));
        }else{
            y+=ease(edge.y-0.0090,edge.y-0.0008,to.y)*fade*((meet-edge.y)*max(shut,0.)+0.0021*e1.z+0.0012*min(shut,0.));
        }
        let z=sqrt(max(r*r-to.x*to.x-y*y,1e-8));
        p.y+=y-to.y;
        p.z+=z-to.z;
    }
    // Brows, with the forehead above them.
    let center=person.arch.x+0.45*person.arch.y;
    let v=bell(q.y-center,select(0.0108,0.032,q.y>center));
    let a=v*bell(x-0.012,0.0170);
    let b=v*bell(x-0.044,0.0200);
    p.y+=a*(0.0088*e2.x-0.0047*frown)+b*0.0080*outer;
    p.x-=a*0.0034*frown*ease(0.,0.010,x);
    p.z+=a*0.0012*frown;
    // The jaw. Lips part between the corners of the mouth and nowhere else.
    half=person.mouth.y;
    let d=q.y-parting(x);
    let u=min(x/half,1.);
    let open=sqrt(1.-u*u);
    let reach=0.024+0.024*ease(half,0.062,x);
    var w=0.;
    if low{
        let edge=0.5+0.5*open;
        w=edge+(1.-edge)*ease(0.,-reach,d);
    }else{
        w=(0.5-0.5*open)*(1.-ease(0.,reach,d));
    }
    let throat=ease(person.mouth.x-0.088,person.mouth.x-0.060,q.y);
    let still=vec3f(x,q.y,q.z);
    p+=(swing(still,JAW*e0.w*w*throat)-still)*front;
    // Corners of the mouth, and the cheeks they push up.
    let side=select(bell(x-half,0.0165),pow(u,1.7),x<half);
    let c=side*bell(d,select(0.019,0.024,d>0.))*front;
    let up=max(smile,0.);
    let down=max(-smile,0.);
    p+=c*vec3f(0.0070*up+0.0012*down+select(0.0085,0.0060,wide>0.)*wide,0.0084*up-0.0068*down,-0.0042*up-0.0010*down);
    let near=bell(d,0.0145)*ease(half*1.5,half*0.6,x);
    p.z+=near*(0.0052*max(-wide,0.)-0.0011*up);
    let cheek=bell(x-0.043,0.0180)*bell(q.y+0.031,0.0160);
    p+=vec3f(0.0013,0.0044,0.0032)*(cheek*(up+0.7*e1.z));
    let blow=bell(x-0.043,0.0190)*bell(q.y-person.mouth.x,0.0210);
    p+=vec3f(0.0042,0.,0.0030)*(blow*e3.z);
    // Each lip on its own.
    let lip=bell(d,0.0125)*pow(open,0.75);
    if low{
        p.y-=0.0046*lip*e1.y;
        p.z+=0.0030*lip*max(-e1.y,0.);
    }else{
        p.y+=0.0046*lip*e1.x;
        p.z+=0.0008*lip*e1.x;
    }
    let sneer=bell(x-0.0115,0.0085)*bell(q.y+0.032,0.0130);
    p.y+=0.0026*sneer*(e1.w+0.25*up);
    return vec3f(p.x*s,p.y,p.z);
}
fn joint_turn(q:vec4f,v:vec3f)->vec3f{
    let twice=2.*cross(q.xyz,v);
    return v+q.w*twice+cross(q.xyz,twice);
}
fn person_turn(v:vec3f)->vec3f{return joint_turn(person.turn,v);}
// As in Joint::blend. One rigid motion per vertex, even under a deep
// bend. Include the dual part so the bone's pivot is carried with it.
fn skin_motion(b:Body)->mat2x4f{
    let first=person.bones[b.bones[0]];
    if b.weights.x>=1.{return first;}
    var motion=first*b.weights.x;
    for(var i=1;i<4;i++){
        if b.weights[i]>0.{
            let m=person.bones[b.bones[i]];
            motion+=m*select(b.weights[i],-b.weights[i],dot(m[0],first[0])<0.);
        }
    }
    return motion*inverseSqrt(dot(motion[0],motion[0]));
}
fn person_place_moved(m:mat2x4f,rest:vec3f)->vec3f{
    let q=m[0];
    let d=m[1];
    let shift=q.w*d.xyz-d.w*q.xyz+cross(q.xyz,d.xyz);
    return person.at.xyz+person_turn((joint_turn(q,rest)+shift)*person.scale.xyz);
}
fn person_place(b:Body,rest:vec3f)->vec3f{
    return person_place_moved(skin_motion(b),rest);
}
@vertex fn person_vertex(b:Body)->Seen{
    let kind=u32(b.paint.a*255.+0.5);
    var rest=b.at;
    var out=normalize(b.normal.xyz);
    let q=(b.at-person.head.xyz)*person.head.w;
    if q.y> -0.17&&(kind==0u||(kind>6u&&kind<10u)){
        let low=select((q.y<parting(q.x)),(b.uv.x>0.25),kind==7u);
        var moved=q;
        if kind!=7u{
            // The surface moves, so its direction does as well.
            let a=normalize(cross(out,select(vec3f(1.,0.,0.),vec3f(0.,1.,0.),abs(out.y)<0.9)));
            let c=cross(out,a);
            moved=warp(q,low);
            let n=cross(warp(q+a*0.0006,low)-moved,warp(q+c*0.0006,low)-moved);
            if dot(n,n)>1e-20{out=normalize(n);}
        }else if low{
            moved=swing(q,JAW*person.act[0].w);
        }
        rest=person.head.xyz+moved/person.head.w;
    }
    let motion=skin_motion(b);
    let n=joint_turn(motion[0],out);
    let p=person_place_moved(motion,rest);
    return Seen(frame.vp*vec4f(p,1.),p,person_turn(normalize(n/person.scale.xyz)),b.at,b.paint.rgb,b.normal.w,kind,b.uv*2.04794);
}
@vertex fn person_shade(b:Body)->@builtin(position) vec4f{return room.light*vec4f(person_place(b,b.at),1.);}
@vertex fn person_shade_garden(b:Body)->@builtin(position) vec4f{return frame.light*vec4f(person_place(b,b.at),1.);}

fn wrapped(x:f32)->f32{return abs(fract(x)-0.5);}
fn blob(x:f32,y:f32,rx:f32,ry:f32)->f32{return exp(-(x/rx)*(x/rx)-(y/ry)*(y/ry));}
fn dots(v:vec2f)->f32{return fract(sin(v.x*127.1+v.y*311.7)*43758.547);}
fn stroke(p:vec2f,a:vec2f,b:vec2f)->f32{
    let pa=p-a;
    let ba=b-a;
    return length(pa-ba*saturate(dot(pa,ba)/dot(ba,ba)));
}
// How far inside the hairline a point of the head lies, as in hair.rs.
fn scalp(q:vec3f)->f32{
    let x=abs(q.x);
    let line=0.058+0.005*ease(0.,0.023,x)-0.013*ease(0.032,0.067,x)+0.00068*sin(q.x*128.);
    let front=q.y-line;
    let temple=0.038-0.028*ease(0.053,0.008,q.y)-q.z;
    let around=length(vec2f((q.z+0.016)/0.024,(q.y+0.005)/0.036))-1.;
    let ear=select(around*0.026,1.,x<0.03);
    let burn=min(q.y+0.008,q.z-0.006);
    let nape=min(q.y+0.070-0.35*max(q.z+0.06,0.),q.y+0.018+max(-q.z-0.026,0.)*1.45);
    return min(min(max(front,min(temple,0.078-q.y)),max(ear,burn)),nape);
}

// Pigment stays on the undeformed surface. Project on a shallow angle so
// that side views carry detail too. Fade each octave at its pixel scale.
fn skin_noise(p:vec2f)->f32{
    let cell=floor(p);
    let k=fract(p);
    let s=k*k*(3.-2.*k);
    let a=mix(dots(cell),dots(cell+vec2f(1.,0.)),s.x);
    let b=mix(dots(cell+vec2f(0.,1.)),dots(cell+1.),s.x);
    return mix(a,b,s.y)-0.5;
}
fn complexion(q:vec3f,px:f32)->vec3f{
    let st=q.xy+vec2f(0.69,0.35)*q.z;
    var warm=0.;
    if px<0.011 {warm+=skin_noise(st*62.)*(1.-ease(0.003,0.011,px));}
    if px<0.004 {warm+=0.65*skin_noise(st*230.)*(1.-ease(0.001,0.004,px));}
    var grain=0.;
    if px<0.0016 {grain=skin_noise(st*660.)*(1.-ease(0.00042,0.0016,px));}
    if px<0.00061 {grain+=0.85*skin_noise(st*1890.)*(1.-ease(0.00017,0.00061,px));}
    return 1.+vec3f(0.031,-0.024,-0.033)*warm+0.044*grain;
}
fn face_paint(base:vec3f,q:vec3f,px:f32)->vec3f{
    var c=base;
    if q.y< -0.15||dot(q,q)>0.03{return c;}
    let soft=min(px*0.5,0.002);
    let detail=1.-ease(0.0004,0.0016,px);
    // Roots show through the skin along the hairline.
    if person.hair.w>0.{
        let ragged=0.0036*(0.5+(0.28*sin(q.x*1700.+q.z*1300.)+0.22*sin(q.x*2900.-q.z*2300.+1.3))*detail);
        var cover=person.hair.w;
        if cover==0.62 {
            let blade=q.y-0.24*q.z;
            let grain=skin_noise(vec2f(abs(q.x)*0.6-q.z,q.y)*1150.);
            let taper=ease(-0.032,0.048,blade);
            cover=saturate(0.053+0.92*taper+grain*detail*0.60*taper);
        }
        c=mix(c,person.hair.rgb*0.62,ease(-0.0015,0.011,scalp(q)-ragged)*cover);
    }
    let x=abs(q.x);
    let right=q.x>0.;
    let front=ease(0.,0.045,q.z);
    // Blood shows in the cheeks, the nose and the ears.
    let nose=person.act[3].w;
    let rose=blob(x-0.045,q.y+0.026,0.021,0.016)*(0.40+0.59*person.lip.w)
        +0.40*blob(x,q.y-nose,0.014,0.010)+0.21*blob(x,q.y+0.104,0.016,0.012);
    let ear=0.4*ease(0.070,0.078,x)*ease(0.02,-0.01,q.z);
    c*=mix(vec3f(1.),vec3f(1.075,0.80,0.82),rose*front+ear);
    let thin=blob(x-person.eye.x+0.002,q.y-person.eye.y+0.0135,0.0165,0.0065)*(0.14+0.82*person.look.x);
    c*=mix(vec3f(1.),vec3f(0.88,0.82,0.84),thin*front);
    if person.iris.w>0.{
        let a=vec2f(q.x*430.,q.y*430.+0.5*floor(q.x*430.));
        let i=floor(a);
        let shift=vec2f(dots(i.yx)-0.5,dots(vec2f(i.x+9.,i.y))-0.5)*0.5;
        let off=length(a-i-0.5-shift);
        let size=0.12+0.26*dots(vec2f(i.x,i.y+5.));
        let dot=ease(0.45,0.75,dots(i))*ease(size+0.12,size-0.08,off)*detail
            *min(blob(x-0.034,q.y+0.02,0.028,0.014)+0.8*blob(x,q.y+0.012,0.012,0.012),1.);
        c*=mix(vec3f(1.),vec3f(0.84,0.72,0.65),dot*front);
    }
    if person.skin.w>0.{
        let low=ease(-0.032,-0.062,q.y+0.25*max(0.05-q.z,0.))*ease(-0.02,0.03,q.z)*ease(-0.143,-0.099,q.y);
        let lip=blob(x,q.y-person.mouth.x,0.026,0.0105);
        let grain=mix(1.,0.8+0.4*dots(floor(q.xy*1700.)),detail);
        c=mix(c,mix(person.brow.rgb,c*0.55,0.45),person.skin.w*low*(1.-lip)*grain*0.72);
    }
    if q.z<0.03{return c;}
    let at=vec2f(x,q.y);
    // Skin folds where the muscles gather it.
    let smile=select(person.act[0].x,person.act[0].y,right);
    let corner=vec2f(person.mouth.y+0.0085,person.mouth.x+0.002);
    let fold=stroke(at,vec2f(0.0165,nose+0.001),corner);
    let crease=bell(fold,0.0034)*(0.05+0.34*person.look.x+0.26*max(smile,0.)+0.2*person.act[1].w);
    let glabella=bell(x-0.0062,0.0013)*ease(0.012,0.018,q.y)*ease(0.036,0.026,q.y);
    let raised=max(0.5*(person.act[2].x+select(person.act[2].y,person.act[2].z,right)),0.);
    let rows=pow(sin(q.y*640.+0.6*sin(x*90.))*0.5+0.5,6.);
    let forehead=rows*ease(0.040,0.048,q.y)*ease(0.078,0.064,q.y)*ease(0.05,0.03,x);
    // The folds follow the same landmarks as the mesh. Let the smallest
    // creases fade as soon as their width is below one screen pixel.
    let age=person.look.x;
    let dx=x-person.eye.x;
    let lid_arc=q.y+0.013-18.*dx*dx-0.12*dx;
    let bag=bell(lid_arc,0.00155)*ease(0.021,0.010,abs(dx));
    let side=dx-person.lid.x;
    let rays=vec3f(q.y+0.002)-side*vec3f(0.21,-0.12,-0.51);
    let fan=dot(exp(-rays*rays/(0.00125*0.00125)),vec3f(1.))*ease(0.,0.005,side)*ease(0.022,0.007,side);
    let drop=bell(stroke(at,corner-vec2f(0.004,0.003),corner+vec2f(0.001,-0.018)),0.0024);
    let wear=crease+(bag*0.29+fan*0.23+drop*0.27)*age*(1.-ease(0.0010,0.0040,px))
        +glabella*(0.36*max(person.act[2].w,0.)+0.25*age)+forehead*(0.20*raised+0.32*age);
    c*=mix(vec3f(1.),vec3f(0.66,0.52,0.48),min(wear,0.8));
    // Lids: a crease, lashes above and a thin line below.
    let half=person.lid.x;
    let ex=x-person.eye.x;
    let ey=q.y-person.eye.y;
    let edge=lid_edges(ex);
    let up=ey-edge.x;
    let near=ease(1.22,0.96,abs(ex/half));
    let above=ease(-0.001,0.001,ey-(edge.x+edge.y)*0.5);
    let lid=above*near;
    c*=mix(vec3f(1.),vec3f(0.80,0.68,0.66),lid*ease(0.0084,0.002,up)*(0.33-0.16*person.look.y));
    c=mix(c,person.shadow.rgb,lid*ease(0.0125,0.002,up)*person.shadow.w*0.75);
    c*=1.-(0.108+0.05*age-0.05*person.look.y)*lid*bell(up-0.0050,0.0014+soft*0.5);
    let ink=0.00043+0.00125*person.cut.z*ease(-0.3,0.9,ex/half);
    let lash=near*ease(ink+0.0006+soft*0.5,ink-0.0004,max(up,edge.y-ey));
    let tear=near*(1.-above)*bell(ey-edge.y,0.00081+soft*0.4);
    let waterline=mix(c*vec3f(1.3,1.03,1.04),vec3f(0.96,0.74,0.72),0.35);
    c=mix(c,waterline,tear*0.56);
    c=mix(c,vec3f(0.118,0.076,0.061),lash*(above*(0.53+0.47*person.cut.z-0.12*person.look.y)+(1.-above)*(0.03+0.55*person.cut.z)));
    let wing=stroke(vec2f(ex,ey),vec2f(half*0.96,person.lid.w*half),vec2f(half*1.32,person.lid.w*half+0.0036));
    c=mix(c,vec3f(0.10,0.07,0.06),ease(0.0012,0.0004,wing)*ease(0.45,0.8,person.cut.z));
    // Brows, thick by the nose and fine at the temple, drawn hair by hair.
    let along=(x-person.arch.z)/person.arch.w;
    let k=saturate(along);
    let arch=sin(pow(k,1.23)*2.94)+0.12*(1.-k);
    let drift=skin_noise(vec2f(x*240.,select(0.,3.,right)));
    let mid=person.arch.x+person.arch.y*arch-0.0017*k*k+0.00044*drift;
    let thick=0.0041*person.brow.w*(1.02-0.72*k*k)*(0.72+0.28*ease(0.,0.12,along))+soft*0.4;
    let across=(q.y-mid)/thick;
    let brow=ease(1.15,0.45,abs(across))*ease(-0.08,0.20,along)*ease(1.03,0.82,along);
    let lean=0.52+0.84*k;
    let tuft=x-(q.y-mid)*lean*(1.26+0.18*drift)+0.00017*across*across;
    let wave=sin(tuft*3260.+1.7*sin(tuft*1140.)+1.2*drift);
    let strokes=ease(-0.7,0.5,wave+0.68*(1.-abs(across)));
    let down=skin_noise(vec2f((tuft+0.00086*across)*745.,x*92.));
    let hairs=mix(0.85,0.72+0.18*strokes+0.095*down,detail);
    c=mix(c,person.brow.rgb,brow*(0.96-0.16*ease(0.4,0.,along))*hairs);
    // Nostrils.
    c*=1.-(0.39-0.09*person.look.y)*blob(x-person.nose.x,q.y-person.nose.y+0.0004,0.0030*person.nose.w,0.0022)*ease(-0.017,-0.005,q.z-person.nose.z);
    // Lips, darkest where they meet.
    let rest=parting(x);
    let u=min(x/person.mouth.y,1.);
    let round=1.-u*u;
    let bow=1.-0.2*bell(x,0.0042)+0.06*bell(u-0.3,0.16);
    let hi=rest+person.mouth.z*bow*pow(round,0.95);
    let lo=rest-person.mouth.w*pow(round,0.80);
    let there=ease(0.062,0.070,q.z)*ease(1.,0.94,u);
    let lips=ease(-0.0010-soft*0.4,0.0005,hi-q.y)*ease(-0.0013-soft*0.4,0.0008,q.y-lo)*there;
    let upper=q.y>rest;
    let depth=select((rest-q.y)/max(rest-lo,0.0005),(q.y-rest)/max(hi-rest,0.0005),upper);
    var lip=person.lip.rgb*select(1.04,0.88,upper);
    lip*=0.80+0.20*ease(0.,0.35,depth);
    lip*=1.+(0.025*sin(x*2400.+2.*sin(q.y*300.))-0.025)*detail;
    let glow=bell(depth-0.50,0.22)*(1.-u)*select(1.,0.35,upper);
    lip=mix(lip,vec3f(1.),glow*(0.05+0.3*person.cut.w));
    c=mix(c,lip,lips*(0.88-0.18*person.look.y));
    let seam=ease(0.00087+soft*0.4,0.00014,abs(q.y-rest))*ease(1.03,0.94,x/person.mouth.y)*ease(0.045,0.058,q.z);
    return mix(c,lip*vec3f(0.66,0.47,0.45),seam*(0.70-0.18*person.look.y));
}
fn eye_paint(q:vec3f)->vec3f{
    let side=sign(q.x);
    let n=vec3f(q.x-person.eye.x*side,q.y-person.eye.y,q.z-person.eye.z)/person.eye.w;
    let look=vec2f(n.x-person.look.z*0.42+0.013*side,n.y-person.look.w*0.30-0.046)/(0.414+0.052*person.look.y);
    let d=length(look);
    let iris=person.iris.rgb;
    let deep=dot(person.skin.rgb,vec3f(0.3,0.6,0.1));
    let edge=lid_edges(abs(q.x)-person.eye.x);
    let shut=max(select(person.act[3].x,person.act[3].y,side>0.),0.);
    let top=mix(edge.x,edge.y,shut*0.82);
    let shade=0.56+0.44*ease(0.,0.0062,top-q.y+person.eye.y);
    var c=vec3f(0.791,0.773,0.753)*(0.84+0.16*ease(0.15,0.6,deep));
    c*=mix(vec3f(1.),vec3f(0.95,0.74,0.68),ease(0.43,0.93,abs(n.x)));
    // Radial fibres run from a warm inner ring to a cooler outer ring.
    let turn=atan2(look.y,look.x+1e-6);
    let rays=0.96+0.095*sin(turn*17.+1.3*sin(turn*5.)+3.*d)+0.065*sin(turn*41.-d*4.);
    let light=0.68+0.50*ease(0.52,-0.7,look.y);
    let amber=bell(d-0.536,0.146);
    var color=(iris*(1.07+0.11*amber)+vec3f(0.047,0.035,0.019)*amber)*rays*light;
    color=mix(color,iris*0.28,ease(0.77,0.99,d));
    c=mix(c,color,ease(1.06,0.94,d));
    c=mix(c,vec3f(0.039,0.024,0.022),ease(0.50,0.421,d))*shade;
    let sky=blob(look.x+0.14,look.y-0.39,0.65,0.265);
    c=mix(c,vec3f(0.69,0.80,0.92),0.26*sky);
    let wet=bell(q.y-person.eye.y-edge.y-0.00054,0.00041)*bell(n.x,0.49);
    c=mix(c,vec3f(0.99,0.765,0.62),0.31*wet);
    c=mix(c,vec3f(1.,0.99,0.965),ease(0.214,0.11,length(look+vec2f(0.294,-0.29))));
    return mix(c,vec3f(1.),0.32*ease(0.129,0.05,length(look+vec2f(-0.43,0.29))));
}
// A lock holds how far along it is, how far across, and its own shade.
fn hair_paint(lock:vec3f,px:f32)->vec3f{
    let near=1.-ease(0.0006,0.0030,px);
    let across=lock.y+0.041*sin(lock.x*6.+lock.z*33.);
    // Lock widths vary by a factor of thirty. Filter across the
    // strand, including where the ribbon is seen almost edge-on.
    let over=fwidth(lock.y);
    let grain=near*(1.-ease(0.022,0.118,over));
    let fine=skin_noise(vec2f(lock.x*2.1+lock.z*98.,across*26.+lock.z*61.))*grain;
    let wide=skin_noise(vec2f(lock.x*1.2+lock.z*31.,across*6.7+lock.z*53.))*(1.-ease(0.06,0.31,over));
    let streak=ease(0.52,0.72,lock.z)*ease(0.05,0.30,lock.x)*person.streak.w;
    let c=mix(person.hair.rgb,person.streak.rgb,streak);
    let shade=0.899+0.132*lock.z+0.36*fine+0.223*wide;
    let tips=0.94+0.075*ease(0.01,0.44,lock.x)-0.032*ease(0.67,1.,lock.x);
    return c*shade*tips;
}
// Inside is negative. Edges widen to a pixel, so prints never sparkle.
fn ink_edge(d:f32,px:f32)->f32{
    let s=max(0.0007,px*0.6);
    return 1.-smoothstep(-s,s,d);
}
fn cloth_paint(base:vec3f,at:vec3f,uv:vec2f,second:vec4f,top:bool,px:f32)->vec3f{
    let x=abs(at.x);
    let u=uv.x;
    let v=uv.y;
    // Sleeves are laid out beside the front.
    let arm=top&&abs(u)>0.42;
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
            // Twill at arm's length. At room scale only the worn
            // patches, pocket edges and side seams should survive.
            let weave=sin((u+v)*1900.)*(1.-ease(0.0004,0.0015,px));
            let indigo=skin_noise(uv*vec2f(21.,65.));
            let nap=skin_noise(uv*vec2f(425.,170.))*fine;
            c*=0.966+0.065*weave+0.081*indigo+0.135*nap;
            let front=ease(0.008,0.082,at.z);
            let thighs=blob(v-0.68,x-0.098,0.145,0.103);
            let knee=blob(v-0.473,x-0.105,0.057,0.071);
            let seat=blob(v-0.816,x-0.085,0.094,0.093);
            let worn=front*(0.48*thighs+0.42*knee)+ease(-0.044,-0.117,at.z)*0.31*seat;
            c=mix(c,c*1.22+0.099,worn*(0.88+0.24*indigo));
            let seam=abs(at.z-0.002);
            let thread=ink_edge(abs(seam-0.0042)-0.00065,px)*fine;
            let stitches=0.67+0.33*sin(v*1400.)*(1.-ease(0.00045,0.002,px));
            c=mix(c,vec3f(0.76,0.54,0.31),0.7*thread*stitches*ease(0.105,0.134,x));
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
    if !top{c*=1.-0.25*fine*ease(0.0024,0.001,abs(at.z-0.002))*ease(0.1,0.12,x);}
    return c;
}

struct Pigment{
    color:vec3f,
    rough:f32,
    gloss:f32,
    bounce:f32,
}
// Room, fitting mirror and close-up use the same hair, cloth, facial
// expression, pigmentation, eyes and makeup. Only the lights change.
fn pigment(i:Seen,v:vec3f)->Pigment{
    let p=i.world;
    let px=max(0.00005,length(fwidth(p))*0.56);
    let q=(i.rest-person.head.xyz)*person.head.w;
    let n=normalize(i.normal);
    var c=i.paint;
    var rough=0.85;
    var gloss=0.;
    var bounce=0.;
    soft_light=0.3;
    switch i.kind{
        case 0u:{
            c=face_paint(c*person.skin.rgb*complexion(q,px),q,px);
            // Pale skin keeps its warmth in light which would bleach it.
            c*=mix(vec3f(1.),vec3f(0.92,0.80,0.71),ease(0.22,0.72,dot(c,vec3f(0.3,0.6,0.1))));
            rough=0.56;soft_light=0.68;blood=1.;
            // Grazing reflections are broad and tinted by the skin. Stop a
            // thin white line tracing the jaw, eyelid and nostril in profile.
            let facing=saturate(dot(n,v));
            glint=(0.18+0.68*ease(0.04,0.58,facing))*i.open;
            // Light picks out the bridge, the high planes of the cheeks
            // and the forehead. Keep thin skin and pores matte at a distance.
            let bridge=blob(q.x,q.y+0.007,0.012,0.035);
            let malar=blob(abs(q.x)-0.044,q.y+0.022,0.026,0.013);
            let brow=blob(q.x,q.y-0.048,0.042,0.028);
            let warm=saturate(bridge+0.8*malar+0.54*brow)*ease(0.028,0.061,q.z);
            let grain=skin_noise((q.xy+vec2f(0.69,0.35)*q.z)*660.)*(1.-ease(0.00042,0.0016,px));
            rough-=warm*(0.129+0.14*grain);
            glint*=1.+warm*(0.38+0.67*grain);
            // Occlusion from the lids and the brow is already in the mesh.
            // Return light scattered from the cheek and the bridge of the nose,
            // scaled by the local irradiance so night remains dark.
            let orbit=blob(abs(q.x)-person.eye.x,q.y-0.003,0.024,0.016)*ease(0.037,0.061,q.z);
            bounce=0.05*(1.-facing)*i.open+orbit*(0.14+0.48*(1.-i.open));
            // Lips are damp, and more so with gloss.
            let lips=blob(q.x,q.y-person.mouth.x,person.mouth.y,0.010)*ease(0.062,0.072,q.z);
            let wet=lips*ease(0.0004,0.002,abs(q.y-parting(q.x)));
            rough-=wet*(0.10+0.22*person.cut.w);
            glint+=wet*person.cut.w*0.30;
            // Negative U on the lower face is the density of beard
            // roots. Positive UVs on the hands describe the fingertips.
            if i.uv.x<0. {
                let detail=1.-ease(0.00053,0.0018,px);
                let roots=person.hair.rgb*(0.78+0.15*skin_noise(q.xy*850.)*detail);
                c=mix(c,roots,-0.84*i.uv.x);
                rough=mix(rough,0.81,-i.uv.x);
                glint*=1.+0.80*i.uv.x;
            }
            let nail=ease(0.63,0.93,i.uv.x);
            c*=mix(vec3f(1.),vec3f(1.,0.86,0.81),i.uv.y);
            c=mix(c,vec3f(0.96,0.755,0.693),nail*0.38);
            rough=mix(rough,0.33,nail);
        }
        case 1u:{c=eye_paint(q);rough=0.25;glint=0.23;soft_light=0.7;}
        case 2u,9u,11u:{
            if i.kind==11u {
                // Layer broad locks, shorter tufts, then individual fibres.
                // The fine grain fades before it can alias during a pan.
                let flow=i.uv+vec2f(0.,0.0035*skin_noise(i.uv*42.));
                let wide=skin_noise(flow*vec2f(55.,294.))*(1.-ease(0.0018,0.006,px));
                let tufts=skin_noise(flow*vec2f(140.,824.))*(1.-ease(0.0008,0.002,px));
                let grain=skin_noise(flow*vec2f(320.,1950.))*(1.-ease(0.0003,0.00092,px));
                let strands=person.hair.rgb*(0.88+0.21*wide+0.32*tufts+0.34*grain);
                let roots=mix(person.skin.rgb,person.hair.rgb*0.62,select(0.95,0.73,person.hair.w==0.62));
                c=mix(roots,strands,i.paint.g);
            }else {c=hair_paint(c,px);}
            rough=0.80;glint=0.25;
            // Light glances off each strand across its length.
            // The texture gradient points along the fibre. Use the
            // reciprocal basis so foreshortening doesn't turn the sheen.
            let run=dpdx(i.paint.r)*cross(dpdy(p),n)+dpdy(i.paint.r)*cross(n,dpdx(p));
            let t=run*inverseSqrt(max(dot(run,run),1.e-22));
            let l=normalize(vec3f(0.25,0.85,0.25)+v);
            let shift=dot(t,l)+0.12*(i.paint.b-0.5);
            gloss=(0.19*pow(saturate(1.-shift*shift),25.)+0.045*pow(saturate(1.-(shift+0.2)*(shift+0.2)),8.))*saturate(dot(n,l)*0.8+0.2)*dot(t,t);
        }
        case 3u:{c=cloth_paint(c*person.main.rgb,i.rest,i.uv,person.upper,true,px);}
        case 4u:{c=cloth_paint(c*person.cloth.rgb,i.rest,i.uv,person.lower,false,px);}
        case 5u:{
            c*=person.leather.rgb;
            rough=mix(0.89,0.4,person.leather.w);
            if person.leather.w<0.5 {
                c*=0.96+0.04*sin(i.rest.x*1600.)*(1.-smoothstep(0.001,0.003,px));
            }
        }
        case 7u:{rough=0.45;glint=0.14;soft_light=0.5;bounce=0.42*i.open*i.open;}
        case 8u:{rough=0.86;glint=0.012;}
        case 10u:{c*=person.trim.rgb;}
        case 13u:{
            c=mix(vec3f(0.112,0.095,0.133),vec3f(0.88,0.651,0.305),c.r);
            rough=0.26; glint=1.25;
        }
        case 14u:{
            c=vec3f(0.19,0.168,0.22)+0.095*ease(-0.002,0.016,q.y);
            let sky=ease(0.23,0.65,reflect(-v,n).y);
            c+=sky*vec3f(0.09,0.12,0.18);
            rough=0.24; glint=0.65;
        }
        case 12u:{
            let a=atan2(q.x,q.z+0.020);
            let h=q.y-0.16*q.z;
            let radius=length(q.xz+vec2f(0.,0.02));
            let width=max(px*0.5,0.00018);
            let fine=1.-ease(0.00038,0.0017,px);
            var dye=0.96;
            switch u32(person.trim.w){
                case 1u:{
                    let rib=cos(a*84.+0.47*sin(h*1320.)*fine);
                    let fold=ease(0.005+width,0.,abs(h-0.064));
                    dye=0.925+0.065*rib*ease(0.158,0.122,q.y)*(1.-ease(0.002,0.005,px))-0.18*fold;
                }
                case 2u:{
                    let panel=abs(cos(a*3.))*radius/3.;
                    let seam=ease(0.0019+width,0.,panel);
                    let stitch=ease(0.00065+width,0.,abs(panel-0.0027))*(0.5+0.5*cos((q.y-radius)*1000.));
                    let hem=ease(0.0023+width,0.0003,abs(h-0.039));
                    dye=0.97-(0.23*seam+0.19*stitch*fine)*ease(0.037,0.041,h)-0.14*hem;
                }
                case 3u:{
                    dye=0.965+0.04*cos(length(q.xz+vec2f(0.,0.01))*1470.)*fine;
                }
                default:{}
            }
            c*=mix(person.trim.rgb,person.main.rgb,0.18)*(dye+0.084*skin_noise((q.xy+q.z*vec2f(0.57,0.75))*1100.)*fine);
        }
        default:{}
    }
    return Pigment(c,rough,gloss,bounce);
}

@fragment fn person_fragment(i:Seen)->@location(0) vec4f{
    let p=i.world;
    let q=(i.rest-person.head.xyz)*person.head.w;
    let n=normalize(i.normal);
    let v=normalize(frame.eye_time.xyz-p);
    let surface=pigment(i,v);
    let c=surface.color;
    let rough=surface.rough;
    let bounce=surface.bounce;
    let gloss=surface.gloss;
    // The far side of a body catches a little of the room behind it.
    let rim=pow(1.-saturate(dot(n,v)),3.)*mix(0.55,0.28,blood)*i.open;
    let light=room_light(p,n,v,c,rough,0.,i.open)+room_level*(c*c*(rim+bounce*1.32)+gloss*mix(c,vec3f(1.),0.22)*i.open*0.6);
    // Lips and cheeks pass light to the teeth, which contact shadows forget.
    // Use rest positions to keep a steady shirt while a hand or jaw moves.
    var movement=person.movement.y;
    movement=mix(movement,person.movement.w,ease(0.97,0.76,i.rest.y));
    movement=mix(movement,person.movement.z,ease(0.17,0.28,abs(i.rest.x)));
    movement=mix(movement,person.movement.x,ease(-0.17,-0.09,q.y));
    let underside=select(0.,1.-smoothstep(-0.38,0.14,dot(n,v)),i.kind==2u);
    // Pointer feedback follows the lit silhouette. A cursor resting
    // over a face must leave skin, hair and clothes their own colour.
    let shaded=finish(mix(light,c*c*0.18*room_level*i.open,underside)).rgb;
    let edge=1.-smoothstep(0.035,0.43,abs(dot(n,v)));
    let hover=person.accent.a*edge*edge*i.open;
    // World alpha is an 8-bit material tag. Keep wave slopes (3..125)
    // and wet paving (143..255) intact. Give slower gestures finer steps.
    let motion=(126.+15.*sqrt(saturate(movement)))/255.;
    return vec4f(mix(shaded,person.accent.rgb*person.accent.rgb,hover),motion);
}
