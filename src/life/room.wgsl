// Light in a home. Sun falls through the real windows, sky light and lamps
// come from a small volume which stops at every wall, and each room is lit
// directly by its own lamps.
struct Room {
    light:mat4x4f,
    place:vec4f,  // corner of the volume and heading
    scale:vec4f,  // metres per tile, storey height, number of lamps
    size:vec4f,   // tiles, extent of the sun map in metres
    lamps:array<vec4f,32>,
    homes:array<vec4f,8>,
    contacts:vec4u,
    soles:array<array<vec4f,2>,48>,
}
@group(2) @binding(0) var<uniform> room:Room;
@group(2) @binding(1) var day_map:texture_3d<f32>;
@group(2) @binding(2) var glow_map:texture_3d<f32>;
@group(2) @binding(3) var room_map:texture_2d<u32>;
@group(2) @binding(4) var volume:sampler;
@group(2) @binding(5) var sun_map:texture_depth_2d;
@group(2) @binding(6) var materials:texture_2d_array<f32>;
@group(2) @binding(7) var designs:texture_2d_array<f32>;
// How far light creeps around an edge, and the warmth of blood under skin.
var<private> soft_light:f32=0.;
var<private> blood:f32=0.;
// How much of a plain surface's glint is left. Hair has its own.
var<private> glint:f32=1.;
// Light arriving from all sides, kept for sheen.
var<private> room_level:vec3f=vec3f(0.);

@vertex fn home_shade(i:In)->@builtin(position) vec4f {
    if i.size.w==37. {return vec4f(0.,0.,-1.,1.);}
    return room.light*vec4f(home_position(i),1.);
}
fn sun_indoors(p:vec3f,n:vec3f)->f32 {
    let far=frame.light*vec4f(p+n*(0.04+frame.params.x*0.00026),1.);
    let turn=6.2831853*fract(52.982*fract(dot(floor(p.xz*173.+p.y*61.),vec2f(0.0671,0.00584))+frame.camera.y*0.618));
    let unit=vec2f(cos(turn),sin(turn));
    // The neighbours are in the city's own map.
    let spin=unit*1.55/f32(textureDimensions(shade_map).x);
    var city=0.;
    for(var i=0;i<4;i++) {city+=shadow_tap(far.xy*vec2f(0.5,-0.5)+0.5,spin,DISC[i],far.z-0.000017)*0.25;}
    let at=room.light*vec4f(p+n*0.018,1.);
    if max(abs(at.x),abs(at.y))>0.99 {return city;}
    let uv=at.xy*vec2f(0.5,-0.5)+0.5;
    let wide=unit*(0.03/room.size.z);
    var s=0.;
    for(var i=0;i<8;i++) {
        let d=DISC[i];
        let q=vec2f(d.x*wide.x-d.y*wide.y,d.x*wide.y+d.y*wide.x);
        s+=textureSampleCompareLevel(sun_map,shade_sampler,uv+q,at.z-0.0006);
    }
    return min(city,s*0.125);
}
fn wrap_light(d:f32)->f32 {return saturate((d+soft_light)/(1.+soft_light));}
fn shine(n:vec3f,v:vec3f,l:vec3f,rough:f32)->f32 {
    let a=rough*rough;
    let nh=saturate(dot(n,normalize(l+v)));
    let den=nh*nh*(a*a-1.)+1.;
    return min(6.,a*a/(3.14159*den*den+0.0001))*0.25;
}
fn room_light(p:vec3f,n:vec3f,v:vec3f,col:vec3f,rough:f32,metal:f32,ao:f32)->vec3f {
    let base=col*col;
    let day=brightness();
    let sun=frame.sun.xyz;
    let cloud=frame.weather.x;
    // Look a little way into the room, so a wall never reads its far side.
    let q=rotate(p+n*0.16-room.place.xyz,-room.place.w)/vec3f(room.scale.x,1.,room.scale.y);
    let uvw=vec3f(q.x/room.size.x,q.z/room.size.y,q.y/room.scale.z);
    let facing=rotate(n,-room.place.w);
    let sky=textureSampleLevel(day_map,volume,uvw,0.);
    let glow=textureSampleLevel(glow_map,volume,uvw,0.);
    // Openings can add up to more than a full sky. Compress bright probes
    // continuously. An exposure switch here draws a hard stripe across a
    // moving face or sleeve, even when no shadow is cast on it.
    let e_sky=max(0.,0.42*sky.w+0.58*dot(sky.xyz,facing))*(3./(1.+1.38*sky.w));
    let e_glow=max(0.,0.45*glow.w+0.55*dot(glow.xyz,facing));
    let low=1.-smoothstep(0.02,0.42,sun.y);
    let clear=mix(vec3f(0.90,0.96,1.03),vec3f(1.05,0.80,0.66),low*(1.-cloud));
    let outside=mix(vec3f(0.035,0.062,0.140),mix(clear,vec3f(0.62,0.68,0.74),cloud),day);
    let warm=vec3f(1.,0.655,0.355);
    let dusk=1.-0.80*day;
    let fill=mix(vec3f(0.026,0.034,0.060),vec3f(0.72,0.67,0.58)*(1.-0.22*cloud),day)*(0.86+0.14*n.y);
    var level=outside*e_sky+warm*e_glow*dusk+fill;
    room_level=outside*sky.w*0.6+warm*glow.w*dusk*0.6+fill;
    let f0=mix(vec3f(0.04),base,metal);
    let fresnel=f0+(1.-f0)*pow(1.-saturate(dot(n,v)),5.);
    let polish=(1.-rough)*(1.-rough);
    var spec=room_level*fresnel*polish*1.4;
    if dot(sky.xyz,sky.xyz)>0.0001 {
        let l=rotate(normalize(sky.xyz),room.place.w);
        spec+=outside*sky.w*shine(n,v,l,max(rough,0.24))*fresnel*3.;
    }
    level*=ao;
    let here=textureLoad(room_map,vec2i(clamp(q.xz,vec2f(0.),room.size.xy-1.)),0).r;
    for(var i=0u;i<u32(room.scale.w);i++) {
        if u32(room.homes[i/4u][i%4u])!=here {continue;}
        let lamp=room.lamps[i];
        let to=lamp.xyz-p;
        let d2=dot(to,to);
        let l=to/sqrt(max(d2,0.0001));
        // A shade sends most of its light up and down.
        let cone=0.62+0.6*l.y*l.y;
        let e=lamp.w*cone*dusk/(0.55+d2*0.72);
        let nl=wrap_light(dot(n,l));
        level+=warm*mix(vec3f(1.),vec3f(1.1,0.86,0.76),blood*(1.-nl))*e*nl*1.55*mix(1.,ao,0.6);
        spec+=warm*e*shine(n,v,l,max(rough,0.2))*fresnel*nl*2.4;
    }
    let nl=dot(n,sun);
    if nl> -soft_light&&sun.y> -0.015 {
        let strength=mix(vec3f(2.35,1.02,0.40),vec3f(2.50,2.22,1.80),smoothstep(0.03,0.47,sun.y));
        let seen=sun_indoors(p,n)*smoothstep(-0.015,0.12,sun.y)*sunlight_at(p);
        let w=wrap_light(nl);
        level+=strength*w*seen*0.84*mix(vec3f(1.),vec3f(1.15,0.80,0.68),blood*(1.-w)*0.6);
        spec+=strength*seen*shine(n,v,sun,max(rough,0.2))*fresnel*saturate(nl)*3.;
    }
    return base*(1.-metal*0.72)*level+spec*glint;
}

@vertex fn home_vertex(i:In)->Out {
    let s=home_shape(i);
    let p=i.base.xyz+home_rotate(i,s.at);
    // Whether this is a cushion, for its seams.
    let pad=u32(length(i.norm)>3.5);
    return Out(frame.vp*vec4f(p,1.),p,home_rotate(i,s.normal),i.tint,s.at,i.size,s.normal,i.lod_end,pad);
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

// Growth rings cut lengthways: long streaks which close into arches where
// the saw met the heart of the tree. The first value shades, the second
// is how polished the spot is. The twin of `wood` in model/preview.rs.
fn wood(at:vec2f,px:f32,seed:f32)->vec2f {
    let q=at+vec2f(seed*7.31,seed*3.17);
    let slow=textureSampleLevel(grain,linear_repeat,q*vec2f(0.21,0.9),0.).xy-0.5;
    let quick=textureSampleLevel(grain,linear_repeat,q*vec2f(0.95,7.),clamp(log2(px*900.),0.,8.)).x-0.5;
    let heart=(fract(seed*5.7)-0.5)*0.09;
    let across=at.y-heart+slow.x*0.05;
    let ring=across*across*95.+0.55*abs(across)*30.+slow.y*2.6+at.x*0.55;
    let clear=1.-smoothstep(0.004,0.02,px);
    let band=abs(fract(ring*1.6)-0.5)*2.;
    let line=smoothstep(0.55,0.98,band)*clear;
    let shade=1.+0.30*slow.x+0.30*quick-0.17*line+0.07*(1.-clear)*slow.y;
    return vec2f(shade,1.-0.5*line);
}
fn oak(at:vec2f,px:f32,boards:bool)->vec2f {
    if !boards {return wood(at,px,0.37);}
    let row=floor(at.y/0.142);
    let start=home_rand(vec2f(row,0.73))*1.7;
    let along=at.x+start;
    let plank=floor(along/1.7);
    let id=home_rand(vec2f(plank,row));
    let uv=vec2f(along,(fract(at.y/0.142)-0.5)*0.142);
    let w=wood(uv,px,id*9.);
    // Boards differ in tone and meet in a fine bevelled groove.
    let edge=min(0.071-abs(uv.y),(0.5-abs(fract(along/1.7)-0.5))*1.7);
    let groove=1.-smoothstep(0.0012,0.0035+px,edge);
    let tone=0.84+0.30*id;
    return vec2f(w.x*tone*(1.-0.42*groove*(1.-smoothstep(0.01,0.05,px))),w.y*(1.-groove));
}
// The same two dye maps as model/prints.rs. Use the projected pixel size
// in metres so a weave recedes smoothly even at steep camera angles.
fn fabric(base:vec3f,style:u32,at:vec2f,px:f32)->vec3f {
    let stone=style>=24u;
    let tile=select(0.24,0.84,stone);
    let side=f32(textureDimensions(materials).x);
    let s=textureSampleLevel(materials,linear_repeat,at/tile,i32(style),max(0.,log2(px*side/tile)));
    let pale=mix(base,vec3f(0.98,0.94,0.86),0.46);
    let deep=base*vec3f(0.58,0.55,0.58);
    var c=mix(deep,base,min(s.r*2.,1.));
    c=mix(c,pale,max(0.,s.r*2.-1.));
    let ink=select(vec3f(0.40,0.52,0.34),vec3f(0.66,0.38,0.27),stone);
    return mix(c,mix(ink,base,0.25),s.b)*(0.5+s.g);
}

fn design(base:vec3f,layer:u32,uv:vec2f,span:vec2f,px:f32)->vec3f {
    let side=f32(textureDimensions(designs).x);
    let scale=max(px/max(0.001,min(span.x,span.y)),1./side);
    let edge=min(0.5,scale);
    let s=textureSampleLevel(designs,linear_repeat,clamp(uv,vec2f(edge),vec2f(1.-edge)),i32(layer),log2(scale*side));
    let tone=dot(s.rgb,vec3f(0.30,0.55,0.15))*1.8;
    return mix(s.rgb,min(base*tone,vec3f(1.)),s.a);
}

var<private> polished:f32=1.;
fn home_floor(i:Out,material:f32,px:f32)->vec3f {
    let frame0=room.place;
    let uv=rotate(i.world-frame0.xyz,-frame0.w).xz;
    var base=i.tint.rgb;
    if material<=5. {
        var grain_uv=uv;
        if material==5. {
            let xy=vec2f(uv.x-uv.y,uv.x+uv.y)*0.70710678;
            let sum=dot(floor(xy/0.64),vec2f(1.));
            grain_uv=select(xy,xy.yx,fract(sum*0.5)>0.1);
        }
        let w=oak(grain_uv,px,true);
        base*=w.x;
        polished=w.y;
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
    if room.size.w>0.5 {
        // The grid shows only while building.
        let rim=min(xy,1.-xy)*i.size.xz;
        base*=1.-0.20*(1.-smoothstep(0.003,0.007+px,min(rim.x,rim.y)));
    }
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

fn grain_up(size:vec3f,normal:vec3f)->bool {
    // Matches the choice of `uv` for each face.
    if normal.y>0.66 {return size.z>size.x;}
    if normal.x>normal.z {return size.y>size.z;}
    return size.y>size.x;
}

// A soft contact follows a posed sole, including its pitch. The selected
// person's floor marker and any other emissive material stay luminous.
// Keep this independent of the directional sun shadow or screen edges.
fn foot_occlusion(p:vec3f,px:f32)->f32{
    var ao=1.;
    for(var foot=0u;foot<room.contacts.x;foot++){
        let h=room.soles[foot][0];
        let s=h.w;
        let q=(p-h.xyz)/s;
        if dot(q,q)>0.49||q.y>0.24||q.y< -0.49{continue;}
        let axis=(room.soles[foot][1].xyz-h.xyz)/s;
        let t=saturate(dot(q.xz,axis.xz)/max(dot(axis.xz,axis.xz),0.0001));
        let d=q-t*axis;
        let lift=max(0.,-d.y);
        let edge=0.098+0.023*t+0.64*lift+px*0.24;
        let d2=dot(d.xz,d.xz);
        let near=(1.-smoothstep(0.0012,edge*edge,d2))*0.54*(1.-smoothstep(0.012,0.131,lift));
        let soft=(1.-smoothstep(0.,0.132,d2))*0.158*(1.-smoothstep(0.,0.42,lift));
        ao*=1.-(near+soft)*(1.-smoothstep(0.018,0.064,d.y));
    }
    return max(0.23,ao);
}
// A single thin sheet over the real surroundings. Reflect more light at
// grazing angles and along the glazing bead. A dark street leaves more
// of the room lights visible in the pane.
@fragment fn pane_fragment(i:Out)->@location(0) vec4f{
    let n=normalize(i.normal);
    let view=normalize(frame.eye_time.xyz-i.world);
    let r=reflect(-view,n);
    let grazing=pow(1.-abs(clamp(dot(n,view),-1.,1.)),4.);
    let day=brightness();
    let edge=i.size.xy*0.5-abs(i.local.xy);
    let rim=1.-smoothstep(0.001,0.022,min(edge.x,edge.y));
    let room_glow=vec3f(0.42,0.285,0.16)*(0.45+0.27*r.y);
    let daylight=i.tint.rgb*(0.55+0.38*smoothstep(-0.43,0.55,r.y));
    let glint=pow(saturate(dot(r,frame.sun.xyz)),330.)*day;
    let reflection=mix(room_glow,daylight,day)+glint*vec3f(0.82,0.71,0.55);
    let opacity=0.14+0.10*(1.-day)+0.47*grazing+0.08*rim+0.16*glint;
    return vec4f(finish(reflection).rgb,opacity);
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
    if k==36.{
        // The plain top of a wall cut away for the camera.
        emit=col*col*mix(0.14,0.62,brightness());
        col*=0.35;
    }else if k>=21.{
        col=home_floor(i,k-20.,px);
        rough=select(0.92,0.40,k<=31.);
        if k<=26. {rough=0.60-0.20*polished;}
    }else if k==1. {
        // The grain runs the long way of every piece.
        let seed=fract(dot(i.size.xyz,vec3f(3.7,7.9,5.3)));
        let w=wood(select(uv,uv.yx,grain_up(i.size.xyz,normal)),px,seed);
        // Paint hides the grain. Only the browns of bare timber show it.
        let bare=0.2+0.8*smoothstep(0.03,0.085,min(col.r-col.g,col.g-col.b));
        col*=mix(1.,w.x,bare);
        rough=0.52-0.14*w.y;
    }else if k==2.||k==6.||k==11. {
        rough=0.92;
        soft_light=0.18;
        if k==2.{col=fabric(col,u32(max(i.lod_end,0.)+0.5),uv,px);}
        col*=1.+0.13*(mesh-0.5);
        if k==6.{
            // Creased hide, shinier where it is stretched.
            let crease=textureSampleLevel(grain,linear_repeat,uv*5.3,clamp(log2(px*900.),0.,8.)).y-0.5;
            col*=1.+0.24*crease;
            rough=0.43+0.12*crease;
            soft_light=0.;
        }
        if i.tag==1u{
            // Cushions are sewn just inside the rounding, and gather there.
            let half=i.size.xyz*0.5;
            let inset=min(0.46*min(half.x,min(half.y,half.z))*2.,0.08)*0.82;
            let gap=select(half-abs(local),vec3f(9.),normal>vec3f(0.6));
            let d=min(gap.x,min(gap.y,gap.z))-inset;
            col*=1.-0.34*(1.-smoothstep(0.0012,0.0035+px*0.7,abs(d)));
            col*=1.+0.10*(1.-smoothstep(0.003,0.010+px,abs(d-0.007)));
        }
        if k==11.{
            col=design(col,u32(i.lod_end+0.5),vec2f(cell.x,1.-cell.z),i.size.xz,px);
            col*=1.+0.12*(mesh-0.5);
        }
    }else if k==19.||k==20. {
        let stone=k==19.;
        let layer=u32(i.lod_end+0.5);
        col=fabric(col,select(0u,24u,stone)+layer,uv,px);
        rough=select(0.81,select(0.28,0.78,layer==2u),stone);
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
        // Sky behind the glass, with a slanted reflection across it.
        let streak=smoothstep(0.03,0.,abs(fract(dot(uv,vec2f(0.62,0.5))*0.9)-0.4)-0.10);
        emit=i.tint.rgb*i.tint.rgb*mix(vec3f(0.10,0.16,0.33),vec3f(1.05,1.15,1.25)*(1.+0.45*streak),brightness());
    }else if k==7.{
        emit=col*col*mix(1.9,0.95,brightness());
    }else if k==8.{
        rough=0.6;ao=1.;soft_light=0.62;blood=1.;
    }else if k==9.{
        col*=0.91+0.09*mesh+0.11*cell.y;
        rough=0.46;
    }else if k==13.{
        let painting=i.lod_end>=200.;
        let layer=u32(i.lod_end);
        let flat=i.size.z>i.size.y;
        var paper=select(cell.xy,vec2f(cell.x,1.-cell.z),flat);
        if !flat&&layer<38u {
            // A frame crops its picture, as in `Studio::part`, and never
            // stretches it far.
            let shape=i.size.xy/max(i.size.x,i.size.y);
            paper=(paper-0.5)*max(shape,vec2f(0.74))+0.5;
        }
        col=design(col,layer%100u,paper,select(i.size.xy,i.size.xz,flat),px);
        if painting {
            // A pencil underdrawing and a wash of colour develop into the
            // actual picture. The dry-brush edge is anchored to the paper.
            let progress=fract(i.lod_end)/0.75;
            let edge=sin(56.*paper.y+4.*sin(11.*paper.x))+0.37*sin(131.*paper.y+23.*paper.x);
            let spread=abs(paper-vec2f(0.53,0.48))*1.5;
            let front=0.6*length(spread)+0.036*edge;
            let value=dot(col,vec3f(0.30,0.57,0.13));
            let wash=vec3f(0.84,0.79,0.68)*(0.88+value*0.14);
            let amount=smoothstep(front-0.08,front+0.06,progress*0.88);
            col=mix(wash,col,0.16+0.84*amount);
            rough=0.8-0.29*(1.-abs(amount*2.-1.));
        }else if layer>=100u{
            emit=col*col*mix(1.07,0.78,brightness());
            col*=0.27;
            rough=0.19;
        }
    }else if k==15.{
        // Walls share the floor's axes and height, so a repeat carries on
        // above a door and around the next panel.
        let origin=room.place;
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
    if k==18.{emit+=0.45*col;}
    if n.y>0.75 && px<0.14 && k!=18.{
        ao*=mix(1.,foot_occlusion(p,px),1.-smoothstep(0.065,0.14,px));
    }
    let color=room_light(p,n,eye,col,rough,metal,ao)+emit;
    return finish(color);
}
