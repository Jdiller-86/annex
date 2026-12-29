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
    return base*mix(mix(g.x,g.y,xy.x),mix(g.z,g.w,xy.x),xy.y);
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
    if k>=21.{
        col=home_floor(i,k-20.,px);
        rough=select(0.72,0.42,k>25.&&k<31.);
    }else if k==1. {
        col*=oak(uv,px,false);
        rough=0.53;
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
        emit=col*col*vec3f(0.19,0.135,0.107);
        rough=0.56;ao=1.;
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
        col*=1.+0.03*(mesh-0.5);
        ao=0.74+0.25*smoothstep(0.,0.68,cell.y*i.size.y);
    }else if k==16.{
        col*=0.815+0.185*abs(sin(uv.x*86.));
    }else if k==17.{
        let seam=abs(fract((uv.y+0.11)*6.)-0.5);
        col*=0.88+0.104*smoothstep(0.,0.07,seam);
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
