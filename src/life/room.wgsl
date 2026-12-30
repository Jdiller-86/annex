// The indoor stream has centred pivots. Three stored quaternion components
// carry the full orientation; since q and -q agree, W is non-negative.
fn home_rotate(i:In,v:vec3f)->vec3f {
    let q=vec3f(i.base.w,i.tint.w,bitcast<f32>(i.tag));
    let w=sqrt(max(0.,1.-dot(q,q)));
    let twice=2.*cross(q,v);
    return v+w*twice+cross(q,twice);
}

fn home_position(i:In)->vec3f {
    return i.base.xyz+home_rotate(i,i.pos*i.size.xyz);
}

@vertex fn home_vertex(i:In)->Out {
    let p=home_position(i);
    let n=home_rotate(i,normalize(i.norm/i.size.xyz));
    return Out(frame.vp*vec4f(p,1.),p,n,i.tint,i.pos*i.size.xyz,i.size,i.norm,i.lod_end,0u);
}

fn home_rand(v:vec2f)->f32 {
    let q=fract(vec3f(v.x,v.y,v.x)*vec3f(0.1031,0.1030,0.0973));
    let t=q+dot(q,q.yzx+33.33);
    return fract((t.x+t.y)*t.z);
}

fn join_line(uv:vec2f,pitch:vec2f,px:f32,w:f32)->f32 {
    let d=abs(fract(uv/pitch+0.5)-0.5)*pitch;
    return 1.-smoothstep(w-px,w+px,min(d.x,d.y));
}

fn oak(at:vec2f,px:f32,boards:bool)->f32 {
    var uv=at;
    var shift=0.;
    var joint=0.;
    var stain=0.;
    if boards {
        let row=floor(uv.y/0.159);
        shift=home_rand(vec2f(row,0.73));
        uv.x+=shift*1.5;
        stain=0.15*(home_rand(vec2f(floor(uv.x/1.44),row))-0.5);
        joint=join_line(uv,vec2f(1.44,0.159),px,0.0022)*0.32;
    }
    let coarser=textureSampleLevel(grain,linear_repeat,uv*vec2f(0.72,2.2)+shift,0.).xy;
    let early=uv.y+0.003*sin(uv.x*5.5+shift)+0.003*coarser.r;
    let fine=(0.043*sin(early*438.)+0.025*sin(early*943.))*(1.-smoothstep(0.003,0.013,px));
    return 0.997+stain+0.13*(coarser.r-0.5)+fine-joint;
}

fn home_floor(i:Out,material:f32,px:f32)->vec3f {
    let frame0=frame.interior[0];
    let uv=rotate(i.world-frame0.xyz,-frame0.w).xz;
    var base=i.tint.rgb;
    if material<=5. {
        var grain_uv=uv;
        if material==5. {
            let xy=vec2f(uv.x-uv.y,uv.x+uv.y)*0.70710678;
            let sum=dot(floor(xy/0.64),vec2f(1.));
            grain_uv=select(xy,xy.yx,fract(sum*0.5)>0.1);
        }
        base*=oak(grain_uv,px,true);
    }else if material<=10. {
        let pitch=select(0.36,0.117,material==7.);
        let tile=floor(uv/pitch);
        let variation=home_rand(tile);
        if material==10. && fract(0.5*(tile.x+tile.y))>0.1{base*=vec3f(0.28,0.32,0.35);}
        base=mix(base*(0.91+0.15*variation),vec3f(0.39,0.36,0.34),join_line(uv,vec2f(pitch),px,0.0035));
    }else{
        let tex=textureSampleLevel(grain,linear_repeat,uv*1.6,clamp(log2(px*360.),0.,7.)).xy;
        base*=1.+0.23*(tex.r-0.5);
    }
    let corner=u32(i.lod_end);
    let g=vec4f(f32(corner&63u),f32((corner>>6u)&63u),f32((corner>>12u)&63u),f32((corner>>18u)&63u))/63.;
    let xy=i.local.xz/i.size.xz+0.5;
    // A quiet line around each tile keeps the building grid readable.
    let rim=min(xy,1.-xy)*i.size.xz;
    base*=1.-0.15*(1.-smoothstep(0.003,0.007+px,min(rim.x,rim.y)));
    return base*mix(mix(g.x,g.y,xy.x),mix(g.z,g.w,xy.x),xy.y);
}

// Papers for the walls. Each finish has one pattern, drawn to scale in metres
// so that it lines up across windows, doors and corners.
fn wallpaper(base:vec3f,style:u32,u:f32,h:f32,px:f32)->vec3f{
    let pale=mix(base,vec3f(0.97,0.94,0.87),0.34);
    let deep=base*vec3f(0.83,0.80,0.78);
    let soft=max(px,0.003);
    let far=1.-smoothstep(0.012,0.05,px);
    var c=base;
    switch style%6u{
        case 0u:{ // regency stripe
            let s=abs(fract(u/0.2)-0.5)*0.2;
            c=mix(pale,base,smoothstep(0.05-soft,0.05+soft,s));
            c=mix(c,deep,(1.-smoothstep(0.003,0.003+soft,abs(s-0.05)))*0.45*far);
        }
        case 1u:{ // diamond trellis
            let q=vec2f(u+h*0.72,u-h*0.72)/0.22;
            let f=abs(fract(q)-0.5);
            let d=0.5-max(f.x,f.y);
            c=mix(pale,base,smoothstep(0.02,0.045+soft*4.,d));
            c=mix(c,deep,(1.-smoothstep(0.035,0.055+soft*3.,length(fract(q)-0.5)))*0.65*far);
        }
        case 2u:{ // tongue and groove below a plain wall
            let rail=0.94;
            let groove=1.-smoothstep(0.004,0.004+soft,abs(fract(u/0.125)-0.5)*0.125);
            let board=vec3f(0.90,0.87,0.79)*(1.-0.30*groove*far);
            c=mix(board,base,step(rail,h));
            let trim=1.-smoothstep(0.028,0.028+soft,abs(h-rail));
            c=mix(c,vec3f(0.95,0.925,0.86),trim);
            c*=1.-0.26*(1.-smoothstep(0.,0.022,abs(h-rail+0.041)));
        }
        case 3u:{ // sprigs on a half-drop repeat
            let row=floor(h/0.21);
            let q=vec2f(fract(u/0.24+0.5*fract(row*0.5)*2.)-0.5,fract(h/0.21)-0.5)*vec2f(0.24,0.21);
            let petals=0.024*(0.66+0.34*cos(5.*atan2(q.y,q.x)));
            let bloom=1.-smoothstep(petals,petals+soft,length(q));
            let leaf=1.-smoothstep(0.004,0.004+soft,abs(q.x-0.12*(q.y+0.03)))*step(-0.062,q.y)*step(q.y,-0.018);
            c=mix(base,pale,0.55);
            c=mix(c,deep,bloom*0.8*far);
            c=mix(c,vec3f(0.42,0.52,0.38),leaf*0.8*far);
        }
        case 4u:{ // plaster with a painted border
            c=base*(0.97+0.03*sin(u*9.)*sin(h*7.));
            let line=1.-smoothstep(0.011,0.011+soft,abs(h-2.02));
            c=mix(c,deep,line*0.75);
            c=mix(c,pale,smoothstep(2.03,2.03+soft,h)*0.75);
        }
        default:{ // pin stripe
            let s=abs(fract(u/0.085)-0.5)*0.085;
            c=mix(base,pale,(1.-smoothstep(0.005,0.005+soft,s))*0.85*far+0.28*(1.-far));
        }
    }
    return c;
}

// Folds, hems and a hand-painted falloff across simple clothing.
fn garment(base:vec3f,local:vec3f,cell:vec3f,n:vec3f,v:vec3f,trouser:bool,px:f32)->vec3f{
    let turn=atan2(local.x,local.z);
    let ends=pow(abs(cell.y-0.5)*2.,2.2);
    let gather=sin(local.y*92.+2.3*sin(turn*2.+local.y*13.)+local.x*31.);
    let hang=sin(turn*5.+local.y*7.+1.6*sin(local.y*11.));
    let detail=1.-smoothstep(0.006,0.03,px);
    var c=base*(1.+detail*(0.13*gather*ends+0.055*hang*(1.-ends)));
    if trouser{
        let front=exp(-pow(turn*1.7,2.));
        c=mix(c,c*1.17+0.012,front*0.5);
        c*=1.-0.24*detail*(1.-smoothstep(0.,0.09,abs(abs(turn)-1.571)));
    }
    let facing=saturate(dot(n,v));
    c*=mix(vec3f(0.66,0.64,0.69),vec3f(1.05),smoothstep(0.03,0.76,facing));
    return c*(0.89+0.13*smoothstep(0.,0.7,cell.y));
}

fn skin_falloff(n:vec3f,v:vec3f)->vec3f{
    return mix(vec3f(0.75,0.66,0.66),vec3f(1.03),smoothstep(0.04,0.7,saturate(dot(n,v))));
}

fn complexion(base:vec3f,l:vec3f,n:vec3f,v:vec3f)->vec3f{
    let front=smoothstep(0.01,0.07,l.z);
    let x=abs(l.x);
    let socket=exp(-dot(vec2f((x-0.047)/0.031,(l.y-0.004)/0.021),vec2f((x-0.047)/0.031,(l.y-0.004)/0.021)));
    let cheek=exp(-dot(vec2f((x-0.064)/0.030,(l.y+0.047)/0.026),vec2f((x-0.064)/0.030,(l.y+0.047)/0.026)));
    let side=exp(-pow((x-0.020)/0.009,2.)-pow((l.y+0.024)/0.034,2.));
    let chin=exp(-pow(l.x/0.026,2.)-pow((l.y+0.097)/0.008,2.));
    var c=base*mix(vec3f(1.),vec3f(0.76,0.67,0.65),socket*0.72*front);
    c*=mix(vec3f(1.),vec3f(1.05,0.84,0.80),cheek*0.45*front);
    c*=1.-0.17*side*front-0.16*chin*front;
    return c*skin_falloff(n,v);
}

@fragment fn home_fragment(i:Out)->@location(0) vec4f{
    let p=i.world;
    let n=normalize(i.normal);
    let k=i.size.w-32.;
    let local=i.local;
    let cell=local/i.size.xyz+0.5;
    let px=max(0.00005,length(fwidth(p))*0.56);
    let normal=abs(i.face);
    let uv=select(select(local.xy,local.zy,normal.x>normal.z),local.xz,normal.y>0.66);
    let mesh=textureSampleLevel(grain,linear_repeat,uv*1.83,clamp(log2(max(1.,px*380.)),0.,8.)).r;
    var col=i.tint.rgb;
    var rough=0.68;
    var metal=0.;
    var emit=vec3f(0.);
    var ao=0.95;
    let eye=normalize(frame.eye_time.xyz-p);
    if k==36.||k==37.{
        col=garment(col,local,cell,n,eye,k==37.,px);
        rough=0.86;
    }else if k==38.{
        col=complexion(col,local,n,eye);
        emit=col*col*vec3f(0.13,0.092,0.076);
        rough=0.6;ao=1.;
    }else if k>=21.{
        col=home_floor(i,k-20.,px);
        rough=select(0.72,0.42,k>25.&&k<31.);
    }else if k==1. {
        col*=oak(uv,px,false);
        rough=0.41;
    }else if k==2.||k==6.||k==11.||k==12. {
        let cloth=sin(uv.x*1260.)*sin(uv.y*940.)*(1.-smoothstep(0.001,0.006,px));
        col*=1.+0.149*(mesh-0.5)+0.042*cloth;
        if k==6.{rough=0.445;}
        if k==11.||k==12.{
            let edge=min(cell.xz,1.-cell.xz)*i.size.xz;
            let d=min(edge.x,edge.y);
            let border=step(0.04,d)*step(d,0.122);
            let repeat=uv.x*19.+sin(uv.y*17.);
            let line=select(step(0.4,sin(uv.y*16.)),step(0.2,sin(repeat)*sin(uv.y*18.)),k==12.);
            col=mix(col,vec3f(0.96,0.84,0.63),max(border*0.77,line*0.32));
        }
    }else if k==3.||k==10. {
        rough=select(0.38,0.22,k==10.);
        metal=select(0.49,0.82,k==10.);
        col*=1.+0.073*(mesh-0.5);
    }else if k==4.{rough=0.29;}
    else if k==5.{
        let v=normalize(frame.eye_time.xyz-p);
        let fresnel=pow(1.-saturate(dot(n,v)),3.);
        col=mix(col,vec3f(0.88,0.938,1.),0.145+0.40*fresnel);
        rough=0.16;
        emit=vec3f(0.053,0.078,0.119);
    }else if k==7.{
        emit=col*col*1.68;
    }else if k==8.{
        // Warm wrap light along cheeks and the edge of the ears.
        col*=skin_falloff(n,eye);
        emit=col*col*vec3f(0.13,0.092,0.076);
        rough=0.6;ao=1.;
    }else if k==9.{
        col*=0.91+0.09*mesh+0.11*cell.y;
        rough=0.46;
    }else if k==13.{
        let q=cell.xy;
        let hills=0.25+0.09*sin(8.*q.x-1.)+0.065*sin(q.x*17.);
        let near=0.11+q.x*0.22;
        col=mix(vec3f(1.,0.74,0.46),col,q.y);
        col=mix(col,vec3f(1.,0.91,0.61),1.-smoothstep(0.113,0.119,length((q-vec2f(0.67,0.68))*vec2f(1.6,1.))));
        if q.y<hills{col=vec3f(0.265,0.459,0.423);}
        if q.y<near{col=vec3f(0.13,0.243,0.264);}
        emit=col*col*0.17;
    }else if k==14.{
        let point=cell.xy;
        if length(point-vec2f(0.45,0.52))<0.38{col=vec3f(0.88,0.41,0.21);}
        if point.y<point.x*0.83{col=vec3f(0.08,0.318,0.32);}
        if abs(point.x-0.26)<0.07{col=vec3f(0.88,0.74,0.48);}
    }else if k==15.{
        // Walls share the floor's axes and height, so a repeat carries on
        // above a door and around the next panel.
        let origin=frame.interior[0];
        let q=rotate(p-origin.xyz,-origin.w);
        let across=rotate(n,-origin.w);
        let h=p.y-origin.y;
        if normal.y<0.66{
            col=wallpaper(col,u32(i.lod_end+0.5),select(q.x,q.z,abs(across.x)>abs(across.z)),h,px);
        }
        col*=1.+0.05*(mesh-0.5);
        ao=0.70+0.29*smoothstep(0.,0.55,cell.y*i.size.y);
    }else if k==16.{
        col*=0.815+0.185*abs(sin(uv.x*86.));
    }else if k==17.{
        let seam=abs(fract((uv.y+0.11)*6.)-0.5);
        col*=0.88+0.104*smoothstep(0.,0.07,seam);
    }
    // Small objects get the crisp, darker outline of a rendered miniature
    // and a lit upper edge. The width is physical, so it fades with distance.
    if k<=4.&&k!=2.&&max(normal.x,max(normal.y,normal.z))>0.99{
        let margin=(0.5-abs(cell-0.5))*i.size.xyz+step(vec3f(0.9),normal)*9.;
        let d=min(margin.x,min(margin.y,margin.z));
        let small=1.-smoothstep(1.4,2.6,max(i.size.x,max(i.size.y,i.size.z)));
        col*=1.-0.21*small*(1.-smoothstep(0.002,0.012+px,d));
        if normal.y<0.5{col*=0.90+0.13*cell.y;}
    }
    let day=brightness();
    let base=col*col;
    var light=base*vec3f(0.22,0.204,0.185)*(0.35+0.65*day);
    for(var index=2u;index<10u;index++){
        let lamp=frame.interior[index];
        if lamp.w<=0.{break;}
        let d=lamp.xyz-p;
        let fall=1./(1.+dot(d,d)*0.49);
        let nl=saturate(0.24+0.76*dot(n,normalize(d)));
        light+=base*vec3f(1.,0.748,0.48)*lamp.w*(0.23+nl)*fall*(1.-day*0.65);
    }
    if k==18.||k==19.{emit+=0.45*col;}
    let color=lit(p,n,col,rough,metal,ao,emit+light);
    return finish(color);
}
