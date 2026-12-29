// Architectural finishes are evaluated in each part's local metres.
// A footprint spans one output pixel projected onto the surface: the same
// joint can be sharp on the front of a tower and integrated on its return.
fn cover(distance_to_edge:f32, pixel:f32)->f32 {
    return saturate(0.5 - distance_to_edge / pixel);
}

// Integrate a train of centred stripes, including the fraction of each
// repeat inside the pixel. At high magnification only the two edges move.
// Across several bays the same expression tends to the material's mean.
fn strips(x:f32, pitch:f32, width:f32, pixel:f32)->f32 {
    let ends=(x+0.5*width+vec2f(-0.5,0.5)*pixel)/pitch;
    let area=floor(ends)*width+min(fract(ends)*pitch,vec2f(width));
    return saturate((area.y-area.x)/pixel);
}

fn coping(base:vec3f,i:Out,noise:vec4f,px:vec2f)->vec3f {
    let half=i.size.xz*0.5;
    let pos=i.local.xz+half;
    let margins=half-abs(i.local.xz);
    let rim=min(margins.x,margins.y);
    let pixel=select(px.x,px.y,margins.y<margins.x);
    let along=i.size.x>i.size.z;
    let x=select(pos.x,pos.y,along);
    let p=select(px.x,px.y,along);
    let seed=fract(abs(i.tint.w));
    let pitch=1.68+seed*0.63;
    let lap=strips(x,pitch,0.058,p);
    let near=1.-smoothstep(0.43,1.72,p);
    let strip=hash2(vec2f(floor(x/pitch),floor(seed*71.)));
    let pond=smoothstep(0.44,0.78,noise.g*0.6+noise.a*0.4);
    var deck=base*(0.74+0.18*noise.r+0.17*noise.b-0.16*pond);
    deck*=1.+0.095*(strip-0.5)*near-0.34*lap;
    // The wide shadow inside the coping keeps the parapet readable after
    // the actual 22 cm masonry strips leave the instance buffer.
    let ledge=0.32+0.15*seed;
    let lip=cover(rim-ledge,pixel);
    let inside=cover(rim-ledge-0.57,pixel);
    let reveal=max(0.,inside-lip);
    let edge=vec3f(0.72,0.702,0.662)*(0.89+noise.g*0.14);
    deck*=0.79+0.21*smoothstep(0.32,2.2,rim);
    return mix(deck*(1.-0.49*reveal),edge,lip*0.93);
}

// Two extract fans on a long cabinet, a single large one on a cooling
// tower. Dark wells, pale retaining rings and side louvers share a mesh.
fn chiller(i:Out,px:vec3f)->vec3f {
    let tint=i.tint.rgb;
    if i.face.y>0.5 {
        let long=i.size.x>i.size.z;
        let width=max(i.size.x,i.size.z);
        let depth=min(i.size.x,i.size.z);
        let fans=select(1.,2.,width>depth*1.46);
        let pitch=width/fans;
        let x=select(i.local.z,i.local.x,long);
        let y=select(i.local.x,i.local.z,long);
        let coord=vec2f(abs(x)-0.25*width*(fans-1.),y);
        let radius=min(pitch,depth)*0.35;
        let r=length(coord);
        let p=max(px.x,px.z);
        let well=cover(r-radius,p);
        let rim=cover(r-1.19*radius,p)-well;
        let grille=strips(x,0.091,0.019,p);
        let hub=cover(r-radius*0.24,p);
        let fan=vec3f(0.072,0.102,0.124)+grille*0.26+hub*0.37;
        return mix(tint*(0.92+0.34*rim),fan,well);
    }
    let side=abs(i.face.x)>0.5;
    let x=select(i.local.x,i.local.z,side);
    let end=select(i.size.x,i.size.z,side)*0.5-abs(x);
    let y=i.local.y;
    let wy=i.size.y;
    let px_x=select(px.x,px.z,side);
    let panel=cover(0.14-min(wy-y,y),px.y)*cover(0.12-end,px_x);
    let fin=strips(y,0.136,0.046,px.y);
    let upright=strips(x,1.2,0.047,px_x);
    return tint*(0.95-panel*(0.69-0.3*fin)*(1.-upright));
}

fn roof_glass(i:Out,px:vec3f,normal:vec3f)->vec4f {
    let long=i.size.x>i.size.z;
    let x=select(i.local.z,i.local.x,long);
    let length_x=max(i.size.x,i.size.z);
    let pitch=length_x/max(1.,round(length_x/1.22));
    let strut=strips(x+0.5*length_x,pitch,0.099,select(px.z,px.x,long));
    let margin=i.size.xz*0.5-abs(i.local.xz);
    let rim=max(cover(margin.x-0.14,px.x),cover(margin.y-0.14,px.z));
    let ridge=cover(i.size.y-i.local.y-0.082,px.y);
    var glass=max(0.,1.-max(strut,max(rim,select(0.,ridge,i.face.y<0.9))));
    if abs(i.face.y)<0.05 {
        let front=abs(i.face.z)>0.5;
        let bay=select(i.local.z,i.local.x,front);
        let pixel=select(px.z,px.x,front);
        let mullion=strips(bay,1.44,0.147,pixel);
        let rail=strips(i.local.y,2.88,0.139,px.y);
        glass=1.-max(mullion,rail);
    }
    let view=normalize(i.world-frame.eye_time.xyz);
    let tint=mix(i.tint.rgb,glass_reflection(reflect(view,normal)),0.35);
    let pane=tint*(0.7+0.32*i.local.y/i.size.y);
    return vec4f(mix(vec3f(0.67,0.68,0.634),pane,glass),glass);
}

fn rotunda(i:Out,px:vec2f)->vec3f {
    let uv=i.local.xz/i.size.xz;
    let radius=length(uv);
    let pixel=max(px.x/i.size.x,px.y/i.size.z);
    let rim=cover(radius-0.43,pixel);
    if i.tint.w>=1. {
        let tile=strips(i.local.x,1.72,0.085,px.x)+strips(i.local.z,1.72,0.085,px.y);
        let path=mix(vec3f(0.513,0.508,0.448),vec3f(0.232,0.256,0.286),fract(i.tint.w));
        let reveal=cover(abs(radius-0.398)-0.032,pixel);
        return mix(i.tint.rgb,path*(1.-0.23*tile-0.42*reveal),rim);
    }
    let well=cover(radius-0.308,pixel);
    let inner=cover(radius-0.236,pixel);
    let hub=cover(radius-0.069,pixel);
    let zone=fract(abs(i.tint.w));
    let base=mix(vec3f(0.68,0.665,0.634),vec3f(0.354,0.365,0.38),rim);
    let atrium=mix(vec3f(0.156,0.304,0.351),vec3f(0.31,0.328,0.355),zone);
    let rib=max(strips(i.local.x,1.47,0.109,px.x),strips(i.local.z,1.47,0.109,px.y));
    let steel=mix(vec3f(0.153,0.17,0.17),atrium+rib*0.38,inner);
    let light=cover(abs(radius-0.275)-0.023,pixel);
    return mix(mix(base,steel,well),i.tint.rgb*0.94,max(light,hub));
}

// A glazed drum seen from above reads by its ribs and facets. Use
// normalised coordinates so the bars follow the same sixteen radial
// joints on both round and oval plans. The cap covers the singularity.
fn lantern(i:Out,px:vec3f,normal:vec3f)->vec4f {
    let uv=i.local.xz/i.size.xz;
    let r=length(uv);
    let level=i.local.y/i.size.y;
    let p=max(px.x/i.size.x,px.z/i.size.z);
    let h=px.y/i.size.y;
    let angle=atan2(uv.y,uv.x+0.00001);
    let steps=angle*2.546479; // 16 facets per revolution
    let arc=max(r,0.091)*0.392699;
    let rib=strips(steps*arc,arc,min(arc,0.012),p);
    let beam=max(cover(abs(level-0.31)-0.028,h),cover(abs(level-0.72)-0.019,h));
    let cap=cover(r-0.11,p);
    let rim=cover(level-0.08,h);
    let glass=(1.-max(max(rib,beam),max(cap,rim)));
    let reflected=glass_reflection(reflect(normalize(i.world-frame.eye_time.xyz),normal));
    let pane=mix(i.tint.rgb,reflected,0.31)*(0.65+level*0.61);
    let frame_color=mix(vec3f(0.675,0.667,0.631),vec3f(0.74,0.558,0.31),i.tint.w);
    return vec4f(mix(frame_color,pane,glass),glass);
}

fn terrace(i:Out,noise:vec4f,px:vec2f)->vec3f {
    let edge=i.size.xz*0.5-abs(i.local.xz);
    let kerb=max(cover(edge.x-0.22,px.x),cover(edge.y-0.22,px.y));
    let lane=select(i.local.x,i.local.z,i.size.x>i.size.z);
    let path=cover(abs(lane)-0.53,select(px.x,px.y,i.size.x>i.size.z));
    let bed=i.tint.rgb*vec3f(0.89,0.851,0.94)*(0.54+noise.g*0.79+noise.r*0.17);
    let gravel=vec3f(0.67,0.603,0.501)*(0.9+noise.b*0.18);
    return mix(mix(bed,gravel,path),vec3f(0.69,0.675,0.623),kerb);
}

// Roof ornaments share the supporting house's seed. The top face of a
// flue is an opening, and each flat of an octagon owns a full window.
fn roof_fittings(i:Out,px:vec3f,noise:vec4f)->vec4f {
    let k=i.size.w;
    let base=i.tint.rgb;
    let y=i.local.y;
    let top=i.size.y-y;
    let t=y/i.size.y;
    let bone=vec3f(0.914,0.868,0.789);
    let slate=vec3f(0.107,0.178,0.263);
    let at=i.local.xz;
    let along_x=abs(i.face.x)>0.58;
    let lateral=select(at.x,at.y,along_x);
    let pixel=select(px.x,px.z,along_x);
    let patina=0.811+0.25*noise.a+0.119*noise.g;
    if k==6.7 {
        // Divide an octagonal lantern on its real flats. The copper
        // roof draws up between gilded ribs to a finial and beacon.
        let radius=length(at);
        let arc=(atan2(at.y,select(at.x,0.001,radius<0.0005))+3.14159265)*1.27323954;
        let p=clamp(max(px.x,px.z)/max(radius,0.02),0.003,0.9);
        let span=abs(fract(arc+0.5)-0.5);
        let brass=vec3f(0.89,0.695,0.351);
        let stone=vec3f(0.828,0.793,0.691);
        let opening=abs(t-0.304)-0.079;
        let window=cover(max((span-0.301)*radius,opening*i.size.y),max(pixel,px.y));
        let bond=strips(y,0.54,0.042,px.y);
        let sill=cover((abs(t-0.416)-0.021)*i.size.y,px.y);
        let trim=cover((abs(t-0.174)-0.021)*i.size.y,px.y);
        let ridge=cover(0.456-span,p);
        let shaft=stone*(0.84+0.16*noise.a-0.23*bond);
        let reveal=length(vec2f(span*1.23,max(t-0.568,0.)*4.38))-0.247;
        let arch=cover(max(reveal,(0.491-t)*4.38),max(p,4.38*px.y/i.size.y));
        let drum=mix(shaft,vec3f(0.13,0.207,0.238),window);
        let ribs=max(ridge,0.74*strips(arc,0.25,0.017,p));
        let roof=mix(base*patina,brass,ribs)*(0.74+0.29*smoothstep(0.45,0.67,t));
        let cap=cover((0.44-t)*i.size.y,px.y);
        let gold=max(max(sill,trim),max(cover((0.884-t)*i.size.y,px.y),ridge*0.32));
        let grille=strips(arc,0.153,0.022,p);
        var body=mix(mix(drum,roof,cap),brass,gold);
        body=mix(body,brass,grille*window*0.88);
        body=mix(body,vec3f(0.093,0.192,0.226),arch*0.92);
        let flood=cover(abs(t-0.584)*i.size.y-0.46,px.y);
        return vec4f(body,0.78*window*(1.-0.74*grille)+0.27*flood+0.51*arch+0.35*sill);
    }
    if k==6.8 {
        // A roof of sloping glass, with structural rafters, transoms
        // and a cross-braced wind screen at the high end.
        let over=i.face.y>0.24;
        let extent=select(i.size.y,length(i.size.yz),over);
        let width=select(i.size.x,i.size.z,along_x && !over);
        let place=select(lateral,at.x,over)+0.5*width;
        let up=t*extent;
        let dx=select(pixel,px.x,over);
        let dy=select(px.y,length(px.yz),over);
        let bay=width/max(1.,round(width/1.86));
        let pitch=extent/max(1.,round(extent/2.82));
        let grid=vec2f(place/bay,up/pitch);
        let bar=max(strips(place,bay,0.085,dx),strips(up,pitch,0.112,dy));
        let truss=max(strips(place,3.*bay,0.267,dx),strips(up,pitch*4.,0.283,dy));
        let diagonal=abs(fract((grid.x+grid.y)*0.25+0.5)-0.5)*4.;
        let tie=cover(diagonal-0.052,dx/bay+dy/pitch);
        let rim=cover(min(place,width-place)-0.271,dx);
        let steel=max(truss,max(rim,select(tie,0.,over)));
        let clear=glass_reflection(reflect(normalize(i.world-frame.eye_time.xyz),normalize(i.normal)));
        let tint=mix(vec3f(0.476,0.637,0.762),vec3f(0.766,0.837,0.803),i.tint.w);
        let colour=mix(base*0.91,clear*tint,select(0.46,0.61,over));
        let random=hash2(floor(grid)+vec2f(i.tint.w,18.21));
        let glass=colour*vec3f(0.81,1.01,1.11)*(0.756+0.234*random+0.098*noise.g);
        let pane=mix(glass,slate,bar);
        let lamps=select(0.067,0.44,random>0.66)*step(0.023,t);
        return vec4f(mix(pane,bone*0.8,steel),lamps*(1.-max(bar,steel)));
    }
    if k==6.2 {
        let x=lateral+0.192*floor(y/0.125);
        let seam=max(strips(x,0.384,0.026,pixel),strips(y,0.125,0.021,px.y));
        let ash=cover(top-0.23,px.y);
        var brick=mix(base,bone*0.662,0.54*seam);
        brick*=patina*(0.96-0.38*ash-0.369*cover(abs(top-0.32)-0.06,px.y));
        return vec4f(brick,0.);
    }
    if k==6.3 {
        if t<0.281 {
            return vec4f(bone*(0.67+0.188*max(0.,i.face.y))*patina,0.);
        }
        let clay=mix(base,vec3f(0.69,0.342,0.167),0.45);
        let ring=cover(abs(t-0.861)-0.075,px.y/i.size.y);
        var col=clay*(0.82+0.362*ring)*patina;
        if i.face.y>0.95 {
            let mouth=length(vec2f(abs(at.x)-0.202*i.size.x,at.y));
            col=mix(clay*1.24,vec3f(0.053),cover(mouth-0.109,max(px.x,px.z)));
        }
        return vec4f(col,0.);
    }
    if k==6.5 {
        let flat=max(abs(at.x),abs(at.y));
        let side=select(min(abs(at.x),abs(at.y)),abs(abs(at.x)-abs(at.y))*0.707107,
            min(abs(i.face.x),abs(i.face.z))>0.051);
        let radius=max(flat,(abs(at.x)+abs(at.y))*0.707107);
        let bevel=cover(radius*0.414214-side-0.051,max(px.x,px.z));
        let band=cover(abs(t-0.116)-0.023,px.y/i.size.y);
        let course=strips(y,0.233,0.038,px.y);
        var finish=base*(0.848+0.215*t-0.234*course)*patina;
        finish=mix(finish,bone*0.916,max(0.58*bevel,0.85*band));
        finish=mix(finish,vec3f(0.867,0.669,0.33),cover(0.867-t,px.y/i.size.y));
        return vec4f(finish,0.);
    }
    let dormer=k==6.6;
    if abs(i.face.y)>0.3 || (dormer && i.face.z> -0.9) {
        let board=strips(y,0.17,0.033,px.y);
        return vec4f(base*(0.86-0.236*board)*patina,0.);
    }
    let x=select(dot(at,vec2f(i.face.z,-i.face.x)),at.x,dormer);
    let dx=select(dot(px.xz,abs(i.face.zx)),px.x,dormer);
    let storeys=select(max(1.,floor(i.size.y/3.16)),1.,dormer);
    let height=select((i.size.y-1.156)/storeys,i.size.y-i.tint.w,dormer);
    let floor_y=select(y,i.local.y-i.tint.w,dormer);
    let width=select(i.size.x*0.414214,i.size.x,dormer);
    let lights=max(1.,round(width/1.82));
    let bay=width/lights;
    let sash=abs(fract((x+width*0.5)/bay)-0.5)*bay;
    let dy=fract(floor_y/height)-0.529;
    let opening=select(0.332,0.355,dormer);
    let margin=vec2f(sash-bay*0.323,(abs(dy)-opening)*height);
    let trim=cover(margin.x-0.107,dx)*cover(margin.y-0.113,px.y);
    let glass=cover(margin.x,dx)*cover(margin.y,px.y);
    let divider=cover(sash-0.026,dx);
    let rail=cover(abs(dy*height)-0.039,px.y);
    let bars=max(rail,divider*0.89);
    let shade=1.-cover(margin.y+0.12,px.y);
    let pane=mix(slate,vec3f(0.279,0.436,0.547),saturate(0.45+dy*0.98));
    let reveal=cover(margin.x-0.154,dx)*cover(margin.y-0.175,px.y);
    let corner=cover(0.5*width-abs(x)-0.085,dx);
    let skirt=cover(y-0.471,px.y);
    let lap=strips(y,0.172,0.037,px.y);
    var wall=base*(0.883-0.201*lap-0.427*reveal)*patina;
    wall=mix(wall,bone,max(trim,corner));
    wall=mix(wall,mix(pane*(1.-0.41*shade),bone,bars),glass);
    var opening_light=glass*(1.-bars);
    if !dormer {
        let course=strips(y,height,0.172,px.y);
        let clerestory=cover(top-1.089,px.y);
        let panel=cover(sash-bay*0.341,dx)*cover(abs(top-0.659)-0.228,px.y);
        let light=slate*(0.932+0.632*strips(x,0.232,0.051,dx));
        let sill=cover(abs(top-1.014)-0.12,px.y);
        let cornice=cover(top-0.289,px.y);
        let frieze=mix(base*0.679,light,panel);
        wall=mix(wall,frieze,clerestory);
        wall=mix(wall,bone,max(max(sill,cornice),max(course,corner)));
        wall=mix(wall,bone*0.738,skirt);
        opening_light*=1.-clerestory;
    }
    return vec4f(wall,opening_light);
}

// Start at the eave on every plane, including the narrow ends of hips.
// Only the random offsets disappear when the camera pulls back; the laps
// and ribs have an analytic coverage even at steep grazing angles.
fn courses(base:vec3f,uv:vec2f,px:vec2f,seed:f32,metal:bool,noise:vec4f)->vec3f {
    let x=uv.x;
    let y=uv.y;
    let blotch=noise.g+noise.a+0.52*noise.r-1.26;
    if metal {
        let spacing=0.441+0.225*seed;
        let rib=strips(x,spacing,0.047,px.x);
        let shade=strips(x+0.052,spacing,0.062,px.x);
        let lap=strips(y,3.35,0.047,px.y);
        let fade=1.-smoothstep(0.13,0.38,px.x);
        let roll=hash2(vec2f(floor(x/spacing),seed*51.));
        return base*(0.98+blotch*0.127+fade*(roll-0.5)*0.158+0.41*rib-0.34*shade-0.225*lap);
    }
    let clay=base.r>base.b*1.43 && seed>0.28;
    let pitch=select(0.223+0.073*seed,0.375,clay);
    let width=select(0.369+0.137*seed,0.247,clay);
    let row=floor(y/pitch);
    let s=x+select(fract(row*0.5)*width,0.,clay);
    let id=vec2f(floor(s/width),row);
    let near=1.-smoothstep(0.16,0.8,max(px.x/width,px.y/pitch));
    let flake=hash2(id+floor(seed*71.))-0.5;
    let lip=strips(y,pitch,0.029,px.y);
    let glint=strips(y-0.039,pitch,0.047,px.y);
    let course=hash2(vec2f(row,seed*241.))-0.5;
    let edge=strips(s,width,0.017,px.x);
    let groove=select(edge*near,strips(x,width,0.079,px.x),clay);
    let roll=select(0.,0.202*strips(x-0.084,width,0.071,px.x),clay);
    let crest=(1.-fract(y/pitch))*near;
    let exposure=1.001+near*(0.356*flake+0.093*course)+0.128*blotch+roll-0.262*groove;
    let mineral=vec3f(0.062,0.006,-0.033)*flake*near;
    return base*(exposure+0.124*crest+0.143*glint-0.398*lip+mineral);
}

// A pitched gable is a wall. Its rake follows the silhouette and the attic
// aperture fits under it, even on the small gables over the porch.
fn gable_wall(base:vec3f,x:f32,y:f32,width:f32,height:f32,px:vec2f,
              seed:f32,gambrel:bool)->vec3f {
    let t=y/height;
    let half=width*0.5;
    let peak=select(1.-t,min(1.-t*0.32/0.68,(1.-t)*0.68/0.32),gambrel);
    let slope=select(1.,select(0.32/0.68,0.68/0.32,t>0.68),gambrel)*half/height;
    let margin=peak*half-abs(x);
    let pixel=px.x+slope*px.y;
    let hyp=sqrt(1.+slope*slope);
    let white=vec3f(0.923,0.889,0.783);
    let light=select(0.24,0.703,seed>0.47);
    let narrow=smoothstep(0.52,1.46,height);
    let rim=min(0.163,0.051+height*0.064);
    let skirt=cover(margin-rim*hyp,pixel);
    let shadow=cover(margin-(rim+0.172*narrow)*hyp,pixel);
    let sill=cover(y-rim,px.y);
    let battens=select(0.639,0.305,seed<0.473);
    let plank=strips(x,battens,0.031,px.x);
    let bevel=strips(x-0.039,battens,0.023,px.x);
    let ledge=strips(y,0.213,0.033,px.y);
    let clapboard=select(-0.261*plank+0.143*bevel,-0.254*ledge,seed>0.586);
    let wall=mix(base,white,light)*(0.867+0.137*t+clapboard);
    var col=mix(wall*(1.-0.51*shadow),white,max(skirt,sill));
    if height>1.21 && width>2.3 {
        let radius=min(min(width*0.096,height*0.183),0.657);
        let q=vec2f(x,y-height*0.403);
        let shape=seed<0.3;
        let norm=max(px.x,px.y);
        let circle=length(q);
        let arch=max(abs(q.x),max(-q.y*0.71,length(vec2f(q.x,max(0.,q.y-0.46*radius)))));
        let border=select(arch,circle,shape)-radius;
        let reveal=cover(border-0.064,norm);
        let frame=cover(border,norm);
        let inside=cover(border+radius*0.186,norm);
        let strut=cover(abs(q.x)-0.036,px.x);
        let rail=cover(abs(q.y)-0.037,px.y);
        let crossbar=max(strut,rail);
        let glass=vec3f(0.129,0.21,0.282)*(0.94+q.y/radius*0.371);
        let pane=mix(glass,white,crossbar*0.816);
        let shutter=vec3f(0.219,0.206,0.187)*(0.61+0.96*strips(y,0.144,0.061,px.y));
        col*=1.-reveal*0.296;
        col=mix(col,white*(0.94+q.y/radius*0.103),frame);
        col=mix(col,select(pane,shutter,seed>0.79),inside);
    }
    return col;
}

// Distances across each face, in metres. The ridge on a hip stops 31%
// short of either gable; its cappings turn and follow the two diagonals.
// Use the same coordinates for broad sun bleaching and fine standing seams.
fn folded_roof(base:vec3f,i:Out,noise:vec4f,px:vec3f)->vec3f {
    let shape=floor(i.tint.w);
    let seed=fract(i.tint.w);
    let metal=i.size.w>6.05;
    let half=i.size.xz*0.5;
    let margin=half-abs(i.local.xz);
    let level=saturate(i.local.y/i.size.y);
    let along_z=abs(i.face.x)>0.65;
    let across=select(i.local.x,i.local.z,along_z);
    let pixel=select(px.x,px.z,along_z);
    let pitch=select(1.62+0.62*seed,0.69,metal);
    let coarse=strips(across,pitch,0.081,pixel);
    let edge=min(margin.x,margin.y);
    let edge_px=select(px.x,px.z,margin.x>margin.y);
    let eave=cover(edge-0.19,edge_px);
    let under=cover(edge-0.46,edge_px)-eave;
    var col=base*(0.9-0.21*coarse+0.095*noise.b+0.13*noise.g);
    if i.face.y<=0.001 {
        if i.face.y< -0.5 {return base*0.54;}
        if shape==7. && along_z {
            return gable_wall(base,across,i.local.y-0.462*i.size.y,i.size.z*0.538,i.size.y*0.538,vec2f(pixel,px.y),seed,false);
        }
        if shape==9. && along_z {
            let x=across+i.size.z*0.161;
            let ratio=select(0.678,1.322,x>0.);
            return gable_wall(base,x/ratio,i.local.y,i.size.z,i.size.y,vec2f(pixel/ratio,px.y),seed,false);
        }
        if (shape==2. || shape==3. || shape==8.) && along_z {
            return gable_wall(base,across,i.local.y,i.size.z,i.size.y,vec2f(pixel,px.y),seed,shape==3.)*(0.879+0.231*noise.g);
        }
        return col*(0.72+0.27*level);
    }
    if shape==0. {return mix(col,col*1.4,eave);}
    var depth=select(select(half.y,half.y*2.,shape==4.),half.x*0.62,along_z);
    if shape==9. {depth=select(0.339,0.661,i.face.z>0.)*i.size.z;}
    if shape==7. && along_z {depth=i.size.x*0.159/0.462;}
    if shape==8. && along_z {depth=i.size.x*0.158/0.371;}
    let rise=length(vec2f(depth,i.size.y));
    let ridge=(1.-level)*rise;
    let h=max(0.014,px.y*rise/i.size.y);
    var fold=cover(ridge-0.152,h);
    var rebate=cover(ridge-0.32,h)-fold;
    if shape==7. || shape==8. {
        // Flash the two sloping arrises and the short horizontal line
        // where a clipped end meets the vertical gable.
        let clipped=shape==8.;
        let step=select(0.462,0.629,clipped);
        let inset=select(0.159,0.158,clipped)*i.size.x;
        let height=select(step,1.-step,clipped);
        let run=select(level,level-step,clipped)/height;
        // Compare the two plan coordinates. On the short end pitch
        // distance from the eave alone is proportional to height over
        // the whole plane and would turn every course into flashing.
        let corner=margin.y/half.y-select(0.,step,clipped);
        let ratio=inset/(height*half.y);
        let hip=abs(margin.x-corner*inset/height);
        let band_px=px.x+px.z*ratio;
        let verge=abs(level-step)*rise;
        let crease=cover(hip-0.144,band_px)*cover(abs(run-0.5)-0.5,h/rise);
        let apron=cover(verge-0.106,h)*select(0.,1.,along_z);
        fold=max(fold,max(crease,apron));
    } else if shape==1. {
        let dx=i.size.x*0.31;
        let diagonal=abs(margin.x/dx-margin.y/half.y)*min(dx,half.y);
        let blur=(px.x/dx+px.z/half.y)*min(dx,half.y);
        let hip=cover(diagonal-0.146,blur);
        fold=max(fold,hip);
        rebate=max(rebate,cover(diagonal-0.288,blur)-hip);
    } else if shape==3. {
        let joint=abs(level-0.68)*rise;
        fold=max(fold,cover(joint-0.087,h));
    }
    var fall=rise*level;
    var heel=h;
    if shape==3. {
        // The lower and upper slopes cover different runs. Meet on one
        // course at the break in the gambrel profile in mesh::farm_roof.
        let lower=length(vec2f(0.68*i.size.y,0.16*i.size.z));
        let upper=length(vec2f(0.32*i.size.y,0.34*i.size.z));
        let rate=select(lower/0.68,upper/0.32,level>0.68);
        fall=lower+(level-0.68)*rate;
        heel=px.y*rate/i.size.y;
    }
    col=courses(base,vec2f(across,fall),vec2f(pixel,heel),seed,metal,noise);
    let exposure=(0.894+0.132*level)*(1.-0.248*rebate-0.132*under);
    col*=exposure;
    let cap=max(fold,0.8*eave);
    let cap_colour=mix(base*1.28,vec3f(0.831,0.785,0.676),select(0.222,0.318,metal));
    let lip=cover(ridge-0.078,h);
    col=mix(col,cap_colour*(0.925+0.272*lip),cap);
    // Fit the rear pitch between chimney runs. Vary the number of
    // openings, their spacing and their slope length, not just the tint.
    // A gambrel's break and an industrial sawtooth keep their own finish.
    if (shape==1. || shape==2. || shape==7. || shape==9.) && i.face.z>0.35 && half.x>4.4 && half.y>3.6 && i.size.y>1.25 && seed>0.61 {
        let lane=0.34*half.x-0.42;
        let sash=min(0.55,lane*0.32);
        let pitch=1.03;
        let solar=seed>0.881 && lane>1.63;
        let pair=seed<0.75;
        let count=clamp(floor(2.*lane/pitch),2.,6.);
        let width=select(select(0.69,0.5*pitch*count,solar),sash,pair);
        let x=select(i.local.x,abs(i.local.x)-min(lane-sash,0.97+0.76*seed),pair);
        let height=select(0.65+0.21*seed,0.93,solar);
        let y=(level-0.54)*rise;
        let aperture=vec2f(abs(x)-width,abs(y)-height);
        let border=select(0.128,0.069,solar);
        let frame=cover(aperture.x,px.x)*cover(aperture.y,h);
        let pane=cover(aperture.x+border,px.x)*cover(aperture.y+border,h);
        let shadow=cover(aperture.x-0.095,px.x)*cover(aperture.y-0.113,h);
        let skylight=vec3f(0.092,0.175,0.223)+vec3f(0.18,0.207,0.246)*level;
        var tint=skylight+0.152*cover(abs(y)-0.043,h);
        if solar {
            let upright=strips(x+width,pitch,0.057,px.x);
            let runner=strips(y,height*0.5,0.023,h);
            tint=vec3f(0.089,0.145,0.214)+0.31*upright+0.16*runner;
        }
        col*=1.-0.39*(shadow-frame);
        let trim=select(vec3f(0.74,0.713,0.646),vec3f(0.443,0.471,0.51),solar);
        col=mix(mix(col,trim,frame),tint,pane);
    }
    return col;
}

// The four elevations are fitted edge to edge independently. Numbers
// follow the same order as the physical openings in mesh/attic.rs.
struct CrownSurface { colour: vec3f, lamps: vec3f }

fn attic_lamp(index:f32,seed:f32)->vec3f {
    let unit=fract(index*0.618034+13.737*seed);
    let shade=fract(index*0.2894+seed*2.97);
    let warm=mix(vec3f(1.,0.396,0.134),vec3f(0.85,0.784,0.593),shade);
    let late=1.-smoothstep(0.,0.89,cos((frame.sun.w-3.)*0.261799));
    let intensity=smoothstep(0.71-0.44*late,0.88-0.44*late,unit);
    return warm*(0.125+0.469*shade)*intensity;
}

// Integrate both edges of an isolated stripe when its width falls
// below one pixel. An isolated stripe should vanish in a wide view.
fn ribbon_coverage(x:f32,half:f32,pixel:f32)->f32 {
    return min(cover(abs(x)-half,pixel),2.*half/pixel);
}

fn attic_band(base:vec3f,i:Out,noise:vec4f,px:vec3f)->CrownSurface {
    if i.face.y>0.99 {return CrownSurface(coping(base,i,noise,px.xz),vec3f(0.));}
    if i.face.y<=0. {return CrownSurface(base*0.54,vec3f(0.));}
    let spire=floor(i.tint.w)==6.;
    let seed=fract(i.tint.w);
    let level=i.local.y/i.size.y;
    let h=px.y/i.size.y;
    let margin=vec2f(0.5)-abs(i.local.xz)/i.size.xz;
    let seam=ribbon_coverage(margin.x-margin.y,0.014,px.x/i.size.x+px.z/i.size.z);
    let lateral=abs(i.face.x)>0.65;
    let face=select(select(0.,2.,i.face.z>0.),select(1.,3.,i.face.x<0.),lateral);
    let x=select(-i.local.x*sign(i.face.z),i.local.z*sign(i.face.x),lateral);
    let extent=select(i.size.x,i.size.z,lateral);
    let pixel=select(px.x,px.z,lateral);
    let occupied=select(0.724,0.535,spire)*extent;
    let count=clamp(round(occupied/(2.35+0.57*seed)),1.,14.);
    let pitch=occupied/count;
    let bay=clamp(floor((x+0.5*occupied)/pitch),0.,count-1.);
    let dx=x-(bay+0.5-0.5*count)*pitch;
    let dy=level-select(0.34323,0.36,spire);
    let width=min(0.657*pitch,1.74);
    let cut=select(0.12773,0.103,spire);
    let recess=ribbon_coverage(dx,width*0.469,pixel)*ribbon_coverage(dy,cut+0.067,h);
    let window=ribbon_coverage(dx,width*0.329,pixel)*ribbon_coverage(dy,cut,h);
    let bars=max(ribbon_coverage(dx,0.028,pixel),ribbon_coverage(dy,0.033/i.size.y,h));
    let glazing=window*(1.-bars);
    let standing=strips(x,0.71+0.098*seed,0.055,pixel);
    let band=ribbon_coverage(level-select(0.68,0.54,spire),select(0.025,0.037,spire),h);
    let fascia=select(0.,ribbon_coverage(level-0.17,0.027,h),spire);
    let eave=cover(level-0.131/i.size.y,h);
    let stone=mix(vec3f(0.863,0.804,0.717),base,0.33);
    let groove=ribbon_coverage(level-select(0.626,0.476,spire),0.019,h);
    let cap=mix(base,vec3f(0.282,0.446,0.418),0.26);
    var col=base*(0.87+0.17*noise.g+0.081*noise.b-0.226*standing-0.38*groove);
    col=mix(col,mix(stone,cap,0.256),max(max(band,fascia),max(0.79*seam,0.68*eave)));
    col=mix(col,stone*0.863,recess);
    col=mix(col,vec3f(0.136,0.228,0.304)*(1.+dy),glazing);

    // Keep decorative cornices separate from inhabited rooms. Only the
    // landmark spires throw a continuous beam across the hips.
    let tint=select(vec3f(1.,0.548,0.19),vec3f(0.176,0.651,0.907),seed>0.63);
    let wash=select(0.042,0.27,spire)*smoothstep(0.39,0.893,level);
    let spot=select(0.,0.661*cover(0.88-level,h),spire);
    let ledge=select((band*0.152+seam*0.038)*smoothstep(0.473,0.831,seed),band*0.66+seam*0.14+fascia*0.164,spire);
    let light=select(attic_lamp(bay+face*16.,seed),tint*0.57,spire);
    return CrownSurface(col,light*glazing+tint*(wash+spot+ledge));
}

fn attic_window(i:Out,px:vec3f,noise:vec4f)->CrownSurface {
    let point=i.local/i.size.xyz;
    let seed=fract(i.tint.w);
    let stone=mix(vec3f(0.863,0.804,0.717),i.tint.rgb,0.33);
    let roof=mix(i.tint.rgb,vec3f(0.282,0.446,0.418),0.26);
    let cap=point.y+abs(point.x)*0.464;
    let hood=cover(0.93-cap,px.y/i.size.y+0.464*px.x/i.size.x);
    let front=i.face.z< -0.93;
    if front && point.z> -0.481 {
        let center=(point.y-0.423)*i.size.y;
        let bars=max(ribbon_coverage(i.local.x,0.027,px.x),ribbon_coverage(center,0.029,px.y));
        let glass=vec3f(0.15,0.234,0.301)*(0.722+0.52*point.y);
        let col=mix(glass,stone*0.89,bars);
        return CrownSurface(col,attic_lamp(floor(i.tint.w),seed)*(1.-bars));
    }
    let edge=ribbon_coverage(point.y-0.094,0.04,px.y/i.size.y);
    let trim=ribbon_coverage(point.y-0.734,0.028,px.y/i.size.y);
    let ribs=strips(i.local.z,0.32,0.039,px.z);
    var paint=mix(roof*(0.848-0.237*ribs),stone,select(0.,1.,front));
    paint=mix(paint,stone*1.08,max(edge,trim));
    if i.face.y>0.02 && cap>0.85 {
        paint=roof*(0.928-0.239*ribs);
    } else if front {
        paint=mix(paint,roof*0.738,hood);
    } else if abs(point.z+0.5)<0.039 {
        paint*=0.632;
    }
    return CrownSurface(paint*(0.93+0.12*noise.g),vec3f(0.));
}

// All four sides of a civic clock read clockwise when seen from the
// square. Frame.sun.w is the same fractional hour that lights the streets.
fn dial_hand(p:vec2f,angle:f32,span:f32,half:f32,pixel:f32)->f32 {
    let axis=vec2f(sin(angle),cos(angle));
    let closest=axis*clamp(dot(p,axis),-0.26,span);
    return cover(length(p-closest)-half,pixel);
}

fn clock_face(i:Out,foot:vec3f,noise:vec4f)->vec4f {
    let front=abs(i.face.z)>0.5;
    let along=select(-i.local.z*sign(i.face.x),i.local.x*sign(i.face.z),front);
    let p=vec2f(along,i.local.y-i.size.y+3.75);
    let px=max(foot.y,select(foot.z,foot.x,front));
    let r=length(p);
    let brass=vec3f(0.841,0.659,0.336);
    let slate=vec3f(0.103,0.129,0.143);
    let joint=strips(i.local.y,0.39,0.021,foot.y);
    var col=i.tint.rgb*(0.917+0.137*noise.g-0.18*joint);
    if abs(i.face.y)>0.5 {return vec4f(col,0.);}
    let collar=cover(r-2.59,px);
    let edge=cover(abs(r-2.43)-0.096,px);
    let face=cover(r-2.21,px);
    let turn=atan2(p.x,p.y+0.00001)/6.2831853;
    let hours=strips(turn,1./12.,0.0102,px/12.7)*cover(abs(r-1.86)-0.253,px);
    let minutes=strips(turn,1./60.,0.0021,px/12.7)*cover(abs(r-2.07)-0.081,px);
    let hour=dial_hand(p,frame.sun.w*0.52359878,1.13,0.108,px);
    let minute=dial_hand(p,frame.sun.w*6.2831853,1.78,0.062,px);
    let ink=max(max(minutes,hours),max(hour,minute));
    let enamel=vec3f(0.974,0.905,0.724);
    var dial=mix(enamel,slate,ink);
    dial=mix(dial,brass,cover(r-0.164,px));
    col=mix(col,mix(slate,brass,edge),collar);
    return vec4f(mix(col,dial,face),face*(1.-ink));
}

// The semicircular end and barrel share one surround. Subdivide the
// curved roof by angle and the end wall by bay. The joints integrate
// into the glass as individual panes get smaller than a pixel.
fn glasshouse(i:Out,foot:vec3f,normal:vec3f,noise:vec4f)->vec4f {
    let half=vec2f(i.size.x*0.5,i.size.y);
    let q=i.local.xy/half;
    let arc=atan2(q.x,max(q.y,0.00001))/3.14159265+0.5;
    let depth=i.local.z+0.5*i.size.z;
    let beams=max(3.,round(i.size.z/1.84));
    let span=i.size.z/beams;
    let hoops=strips(depth,span,0.105,foot.z);
    let ribs=strips(depth+span*0.5,span,0.043,foot.z);
    let circumference=1.571*(half.x+half.y);
    let girth=max(5.,round(circumference/1.15));
    let curve_px=max(foot.x,foot.y);
    var frame_ink=max(hoops,max(ribs,strips(arc*circumference,circumference/girth,0.048,curve_px)));
    var pane=vec2f(floor(depth/span*2.),floor(arc*girth));
    var border=cover(min(depth,i.size.z-depth)-0.16,foot.z);
    if abs(i.face.z)>0.46 {
        let radius=length(q);
        let ring=min(half.x,half.y)*(1.-radius);
        let base=i.local.x+half.x;
        let pitch=i.size.x/max(4.,round(i.size.x/1.39));
        let vertical=strips(base,pitch,0.073,foot.x);
        let horizontal=strips(i.local.y,1.37,0.049,foot.y);
        let hub=max(0.353,half.y*0.17);
        let sunburst=strips(arc,1./girth,0.046/max(circumference*radius,0.45),curve_px/max(circumference*radius,0.45));
        let radial=max(sunburst,cover(radius*half.y-hub,curve_px));
        let ornate=step(4.,i.size.y)*cover(radius-0.759,curve_px/half.y);
        frame_ink=mix(max(vertical,horizontal),radial,ornate);
        frame_ink=max(frame_ink,cover(abs(radius-0.759)*half.y-0.074,curve_px));
        border=cover(min(ring,i.local.y)-0.115,curve_px);
        pane=floor(vec2f(base/pitch,i.local.y/1.37));
    }
    let beam=max(frame_ink,border);
    let seed=hash2(pane+floor(i.tint.a*71.));
    let view=normalize(frame.eye_time.xyz-i.world);
    let bounced=reflect(-view,normal);
    let reflection=glass_reflection(bounced);
    let plants=smoothstep(0.431,0.68,noise.g+0.26*noise.b-q.y*0.27);
    let interior=mix(vec3f(0.089,0.181,0.197),vec3f(0.182,0.316,0.153),plants);
    let glass=mix(interior,reflection,0.205+0.17*seed+0.214*(1.-abs(dot(view,normal))));
    let strut=mix(vec3f(0.246,0.319,0.316),vec3f(0.856,0.863,0.774),0.64+0.35*border);
    let tint=mix(glass,i.tint.rgb,0.217);
    return vec4f(mix(tint,strut,beam),(1.-beam)*(0.13+0.13*seed+0.17*plants));
}

// The paint and the playing surface share one terrain sample. The goal
// mouths and backboard use the same local positions as their markings.
fn pitch(at:vec2f,e:vec2f,base:vec3f,noise:vec4f,grit:f32,px:f32)->vec3f {
    let corner=e-vec2f(0.6,0.5);
    let p=abs(at);
    let g=corner-p;
    let s=e.x/26.5;
    let touch=min(g.x,g.y);
    let stripe=0.82+0.18*strips(at.x-e.x/14.,e.x/3.5,e.x/7.,px);
    let grass=base*stripe*(0.87+0.184*grit+0.126*noise.g+0.055*noise.b);
    let chalk=vec3f(0.974,0.965,0.845);
    let r=length(p);
    let halfway=min(p.x,abs(r-3.94*s));
    let spot=length(vec2f(g.x-5.62*s,p.y));
    let marks=min(spot,r);
    let small=abs(max(g.x-2.61*s,p.y-4.97));
    let large=abs(max(g.x-8.14*s,p.y-9.13*s));
    let arc=max(abs(spot-3.805*s),8.14*s-g.x);
    let quadrant=abs(length(g)-0.716);
    let lines=min(min(min(halfway,quadrant),min(small,large)),arc);
    let paint=min(cover(min(lines-0.074,marks-0.139),px),cover(-touch,px));
    let ink=max(paint,cover(abs(touch)-0.086,px));
    return mix(grass,chalk,ink);
}

fn practice(at:vec2f,e:vec2f,base:vec3f,noise:vec4f,grit:f32,px:f32)->vec3f {
    let p=vec2f(abs(at.x),at.y);
    let hoop=p-vec2f(0.,3.22);
    let rim=min(e.x-p.x,e.y-abs(p.y))-0.30;
    let key=max(p.x-1.38,abs(p.y-1.91)-2.17);
    let circle=abs(length(p+vec2f(0.,0.26))-1.38);
    let arc=max(abs(length(hoop)-4.83),p.y-1.4);
    let ticks=max(abs(p.x-1.47)-0.091,abs(fract((p.y-0.51)/0.83+0.5)-0.5)*0.83);
    let line=min(min(abs(key),min(circle,arc)),max(ticks,abs(p.y-1.755)-1.43));
    let paint=max(cover(abs(rim)-0.047,px),min(cover(-rim,px),cover(line-0.042,px)));
    var ground=mix(base*0.71,base,cover(-rim,px));
    ground=mix(ground,vec3f(0.743,0.351,0.239),cover(key,px));
    return mix(ground,vec3f(0.958,0.948,0.877),paint)*(0.838+0.182*grit+0.104*noise.g);
}

// Four seven-segment digits show local time between the club colours.
fn arena_display(i:Out,px:vec3f)->vec4f {
    let p=vec2f(-i.local.z*sign(i.face.x),i.local.y-i.size.y*0.5);
    let centre=abs(p.x);
    let m=u32(floor(fract(frame.sun.w/24.)*1440.));
    let hours=m/60u;
    let minutes=m%60u;
    let fields=vec4u(hours/10u,hours%10u,minutes/10u,minutes%10u);
    let position=select(0u,2u,p.x>0.)+select(0u,1u,p.x>select(-2.,2.,p.x>0.));
    let digit=fields[position];
    // Segment order runs clockwise from the top, with the middle last.
    let strokes=array<u32,10>(63,6,91,79,102,109,125,7,127,111);
    let mask=strokes[digit];
    let q=vec2f(p.x-vec4f(-2.87,-1.13,1.13,2.87)[position],p.y);
    let sides=abs(q);
    let horizontal=max(sides.x-0.548,min(sides.y,abs(sides.y-1.31))-0.122);
    let vertical=max(abs(sides.x-0.62)-0.122,abs(sides.y-0.656)-0.503);
    let side=select(select(4u,5u,p.y>0.),select(2u,1u,p.y>0.),q.x>0.);
    let bar=select(select(3u,0u,p.y>0.),6u,sides.y<0.655);
    let pixel=max(px.z,px.y);
    let a=select(0.,cover(horizontal,pixel),((mask>>bar)&1u)!=0u);
    let b=select(0.,cover(vertical,pixel),((mask>>side)&1u)!=0u);
    let dots=cover(length(vec2f(centre,abs(p.y)-0.56))-0.148,pixel);
    let light=max(dots,max(a,b));
    let flash=cover(abs(centre-4.93)-0.77,pixel)*cover(abs(p.y)-1.73,pixel);
    let team=select(vec3f(0.147,0.517,0.623),vec3f(0.828,0.264,0.164),p.x>0.);
    let banner=team*(0.89+0.38*strips(centre-p.y*0.52,0.771,0.23,pixel));
    let bg=mix(vec3f(0.067,0.094,0.103),banner,flash);
    return vec4f(mix(bg,vec3f(1.,0.81,0.328),light),0.21*flash+light);
}
