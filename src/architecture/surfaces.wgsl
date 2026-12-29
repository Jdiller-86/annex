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

// Local dimensions in metres keep a sill the same size on a small end wall
// and on a broad frontage. Alpha is the fraction open to the room lights.
fn joinery(base:vec3f,wall:vec3f,glass:vec3f,xy:vec2f,extent:vec2f,
           at:vec2f,opening:vec2f,bay:vec2f,px:vec2f,die:vec2f,t:f32,siding:bool)->vec4f {
    let above=at.y-opening.y;
    let below=-at.y-opening.y;
    let beyond=abs(at.x)-opening.x;
    let outside=vec2f(beyond,abs(at.y)-opening.y);
    let recess=cover(outside.x,px.x)*cover(outside.y,px.y);
    let depth=min(xy.x,extent.x-xy.x);
    let top=extent.y-xy.y;
    let apron=cover(abs(below-0.064)-0.074,px.y)*cover(beyond-0.195,px.x);
    let head=select(0.204,0.127,siding);
    let band=cover(abs(above-head*0.47)-0.53*head,px.y)*cover(beyond-0.162,px.x);
    let width=select(0.085,0.111,siding);
    let paint=cover(outside.x-width,px.x)*cover(outside.y-0.105,px.y);
    let casing=cover(outside.x-width-0.054,px.x)*cover(outside.y-0.183,px.y);
    let sill=cover(abs(below-0.185)-0.083,px.y)*cover(beyond-0.171,px.x);
    let bone=mix(vec3f(0.954,0.95,0.882),vec3f(0.847,0.746,0.644),fract(2.71*t));
    let iron=t>0.846;
    let trim=select(bone,vec3f(0.192,0.222,0.245),iron);
    let apron_light=cover(abs(below-0.033)-0.035,px.y);
    var col=base;
    // Dress corners, the continuous water table and the undersides of eaves.
    let wet=cover(xy.y-0.49,px.y);
    let board=cover(depth-0.182,px.x);
    let quoin=cover(depth-mix(0.281,0.473,step(0.5,fract(xy.y/0.89))),px.x)
        *(1.-strips(xy.y,0.445,0.037,px.y));
    let joint=cover(abs(top-0.343)-0.085,px.y);
    let dress=select(select(0.18*board,0.56*quoin,t<0.404),0.69*board,siding);
    col=mix(col,bone,max(dress,joint*0.73));
    col*=1.-0.29*cover(top-0.465,px.y);
    col=mix(col,wall*0.635,wet);
    col=mix(col,bone*0.85,cover(abs(xy.y-0.491)-0.067,px.y));
    // Paired working shutters need enough wall to swing clear of the next bay.
    let span=min(0.432,bay.x*0.5-opening.x-0.191);
    if span>0.241 && (t<0.347 || (siding && t>0.49 && t<0.81)) {
        let x=beyond-0.133;
        let rail=cover(abs(at.y)-opening.y-0.076,px.y);
        let leaf=cover(abs(x-0.5*span)-0.5*span,px.x)*rail;
        let inset=cover(abs(x-0.5*span)-0.5*span+0.054,px.x)
            *cover(outside.y+0.052,px.y)*(1.-cover(abs(at.y)-0.062,px.y));
        let raked=strips(at.y,0.102,0.046,px.y);
        let colour=select(vec3f(0.115,0.236,0.211),vec3f(0.142,0.186,0.27),t<0.161);
        let shade=select(colour,vec3f(0.384,0.171,0.123),siding && t>0.564);
        col=mix(col,shade*(1.16-inset*(0.159+0.38*raked)),leaf);
    }
    col*=1.-0.42*max(casing,sill);
    col=mix(col,trim,paint);
    col=mix(col,bone*(0.96+0.18*apron_light),max(apron,band));
    // Double-hung sash. Upper lights, partly drawn drapes, and the reflection
    // of open sky remain visible even on the side looking down at the lawn.
    let centre=cover(abs(at.x)-0.036,px.x);
    let bar=cover(abs(at.y+0.061)-0.047,px.y);
    let upper=cover(-at.y,px.y);
    let muntin=cover(abs(abs(at.x)-opening.x*0.51)-0.018,px.x);
    let traverse=cover(abs(abs(at.y)-opening.y*0.49)-0.022,px.y);
    let small=max(muntin,traverse)*select(0.,select(1.,upper,siding),t<0.59);
    let sash=max(bar,max(centre,small*0.81));
    let level=saturate(0.5+0.5*at.y/opening.y);
    let drawn=smoothstep(0.29,0.94,die.y);
    let curtain=cover(-beyond-(0.035+drawn*opening.x*(0.149+die.x*0.411)),px.x);
    let blind=cover(-above-opening.y*(die.x*1.13+0.051),px.y)*smoothstep(0.52,0.92,die.x);
    let cloth=mix(vec3f(0.752,0.665,0.551),vec3f(0.52,0.634,0.739),die.y);
    let linen=cloth*(0.76+0.141*strips(at.x,0.17,0.106,px.x));
    let reflection=vec3f(0.148,0.247,0.318)*(0.28+level*(0.652+die.y*0.58));
    var pane=mix(glass,reflection,0.39);
    pane=mix(pane,linen,0.69*max(blind,curtain));
    pane*=1.-0.43*cover(-above-0.112,px.y);
    let rail=mix(trim,vec3f(0.644,0.668,0.675),0.246);
    col=mix(col,mix(pane,rail,sash),recess);
    return vec4f(col,(1.-sash)*(1.-0.69*max(blind,curtain)));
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
        if (shape==2. || shape==3.) && along_z {
            return gable_wall(base,across,i.local.y,i.size.z,i.size.y,vec2f(pixel,px.y),seed,shape==3.)*(0.879+0.231*noise.g);
        }
        return col*(0.72+0.27*level);
    }
    if shape==0. {return mix(col,col*1.4,eave);}
    let depth=select(select(half.y,half.y*2.,shape==4.),half.x*0.62,along_z);
    let rise=length(vec2f(depth,i.size.y));
    let ridge=(1.-level)*rise;
    let h=max(0.014,px.y*rise/i.size.y);
    var fold=cover(ridge-0.152,h);
    var rebate=cover(ridge-0.32,h)-fold;
    if shape>=5. {
        let corner=abs(margin.x/i.size.x-margin.y/i.size.z);
        let corner_px=px.x/i.size.x+px.z/i.size.z;
        let rib=cover(corner-0.018,corner_px);
        let step_y=px.y/i.size.y;
        let band=cover(abs(level-select(0.68,0.54,shape==6.))-0.042,step_y);
        let fascia=cover(abs(level-0.17)-0.037,step_y);
        let lower=select(0.,fascia,shape==6.);
        let inset=cover(abs(level-select(0.395,0.36,shape==6.))-select(0.145,0.121,shape==6.),step_y);
        let opening=strips(across,2.26,select(0.84,1.43,shape==6.),pixel)*inset;
        let stone=mix(vec3f(0.83,0.741,0.601),base,0.32);
        let reveal=cover(abs(level-select(0.61,0.48,shape==6.))-0.026,step_y);
        col=mix(col,vec3f(0.106,0.152,0.193),opening);
        col*=1.-0.47*reveal;
        if i.face.y>0.99 {return coping(base,i,noise,px.xz);}
        return mix(col,stone,max(max(lower,band),max(0.73*rib,0.63*eave)));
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
    if (shape==1. || shape==2.) && i.face.z>0.35 && half.x>4.4 && half.y>3.6 && i.size.y>1.25 && seed>0.61 {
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

// One address, several kinds of occupants. At planning distance average
// the suites falling in the pixel before averaging the whole facade.
// The phase, wing and occupied storeys match the individual lights below.
fn lit_suite(id:vec2f,seed:f32,occupied:f32)->f32 {
    let suite=hash2(vec2f(id.x,id.y+seed*37.));
    let floor_active=hash2(vec2f(seed*46.,id.y));
    let activity=0.54*suite+0.11+0.24*floor_active;
    let lit=smoothstep(0.58-occupied*0.38,0.70-occupied*0.38,activity);
    return lit*(0.39+0.43*floor_active+0.33*suite);
}

fn lit_elevation(tile:vec2f,pixel:vec2f,t:f32,occupied:f32,commercial:bool)->vec3f {
    let groups=vec2f(2.,1.);
    let pos=tile/groups;
    let span=pixel/groups;
    let corner=floor(pos+0.5);
    let part=saturate(vec2f(0.5)+(pos-corner)/max(span,vec2f(0.01)));
    let resolved=1.-smoothstep(0.75,2.1,max(span.x,span.y));
    var lamps=occupied*0.79;
    if resolved>0. {
        let a=lit_suite(corner-vec2f(1.),t,occupied);
        let b=lit_suite(corner-vec2f(0.,1.),t,occupied);
        let c=lit_suite(corner-vec2f(1.,0.),t,occupied);
        let d=lit_suite(corner,t,occupied);
        let suites=mix(mix(a,b,part.x),mix(c,d,part.x),part.y);
        lamps=mix(lamps,suites,resolved);
    }
    // The occupied proportion still varies across addresses when no
    // single suite is resolvable. The lamp colour belongs to the building.
    let tone=hash2(vec2f(57.,floor(t*661.)));
    let draw=mix(0.56,1.32,hash2(vec2f(floor(t*473.),70.)));
    let warm=mix(vec3f(1.,0.423,0.137),vec3f(1.,0.81,0.569),tone);
    let cool=mix(vec3f(1.,0.732,0.468),vec3f(0.51,0.791,1.),tone);
    return select(warm,cool,commercial)*(lamps*draw);
}

// Gilded hips on a spire and the dormer belt of a mansard. Calculate
// illumination on the same folds as the daylight metalwork.
fn crown_lights(i:Out,px:vec3f)->vec3f {
    let shape=floor(i.tint.w);
    let seed=fract(i.tint.w);
    let spire=shape==6.;
    let level=i.local.y/i.size.y;
    let h=px.y/i.size.y;
    let margin=vec2f(0.5)-abs(i.local.xz)/i.size.xz;
    let seam=cover(abs(margin.x-margin.y)-0.022,px.x/i.size.x+px.z/i.size.z);
    let mask=select(0.,1.,i.face.y>0. && i.face.y<0.99);
    let warm=vec3f(1.,0.548,0.19);
    let cool=vec3f(0.176,0.651,0.907);
    let tint=select(warm,cool,seed>0.63);
    let lateral=abs(i.face.x)>0.65;
    let panes=strips(select(i.local.x,i.local.z,lateral),2.26,
            select(0.84,1.43,spire),select(px.x,px.z,lateral));
    let inset=cover(abs(level-select(0.395,0.36,spire))-select(0.145,0.121,spire),h);
    let cap=cover((1.-level)-0.12,h);
    let wash=select(0.06,0.34,spire)*smoothstep(0.37,0.89,level);
    let strip=cover(abs(level-select(0.68,0.54,spire))-0.042,h);
    let beam=wash+strip*0.78+seam*0.26+select(0.,0.76*cap,spire);
    return (warm*inset*panes*0.93+tint*beam*select(0.17,1.,seed>0.29))*mask;
}

// Major divisions of an elevation survive the individual windows. Work
// from the actual number of bays so that a recessed arcade, its pilasters
// and the trim upstairs all line up. Return the opaque share for lighting.
struct Elevation {
    tint:vec3f,
    shade:f32,
    lamps:vec3f,
}
fn elevation(wall:vec3f,i:Out,xy:vec2f,span:vec2f,bays:vec2f,px:vec2f,family:f32,t:f32,works:bool,round_tower:bool)->Elevation {
    let bay=span/bays;
    let from_edge=min(xy,span-xy);
    let drop=span.y-xy.y;
    let ice=vec3f(0.762,0.799,0.803);
    let stone=vec3f(0.832,0.757,0.629);
    let bronze=vec3f(0.675,0.438,0.263);
    let dark=vec3f(0.144,0.176,0.194);
    let sea=vec3f(0.137,0.331,0.343);
    let corner=select(cover(from_edge.x-0.72,px.x),0.,round_tower);
    let top=cover(drop-0.51,px.y);
    let reveal=cover(drop-1.13,px.y)-top;
    let night=1.-brightness();
    let height=xy.y/span.y;
    var col=wall;
    var trim=stone;
    var relief=0.;
    var shadow=0.;
    var light=vec3f(0.);
    if works {
        // Rust-proof plinth, alternating precast bays and a painted crane
        // rail. Different storey heights vary the spacing of the windows.
        let pitch=span.x/max(2.,round(span.x/6.8));
        let pier=strips(xy.x,pitch,0.38,px.x);
        let plinth=cover(xy.y-1.29,px.y);
        let rail=cover(abs(drop-1.85)-0.46,px.y);
        col=mix(col,dark,0.48*plinth);
        let sign=select(select(bronze,sea,t>0.35),vec3f(0.266,0.371,0.508),t>0.68);
        col=mix(col,sign,rail*0.85);
        trim=mix(i.tint.rgb,ice,0.47);
        relief=max(pier*0.83,top);
        shadow=0.32*strips(xy.x-0.345,pitch,0.41,px.x)+0.45*reveal;
    } else if family>0. && bays.y>=2. {
        let upright=t<0.46;
        let group=select(3.,2.,t>0.57);
        let floors=select(4.,6.,t>0.54);
        let column=bay.x*group;
        let step_y=bay.y*floors;
        let belt=strips(xy.y,step_y,0.92,px.y);
        let below=strips(xy.y+0.83,step_y,0.81,px.y);
        let flutes=strips(xy.x,column,0.68,px.x);
        let recess=strips(xy.x-0.63,column,0.65,px.x);
        let penthouse=cover(drop-bay.y*1.07,px.y);
        if family==1. {
            // Masonry towers have a stone crown, broad corner piers and
            // either a vertically ribbed shaft or deep horizontal courses.
            trim=mix(stone,i.tint.rgb,0.28);
            let cornice=strips(drop-bay.y*1.08,span.y*2.,0.89,px.y);
            let piers=max(corner,flutes*select(0.27,0.81,upright));
            relief=max(piers,max(cornice,max(top,belt*select(0.83,0.29,upright))));
            shadow=0.33*reveal+select(0.41*below,0.38*recess,upright);
            col*=1.+0.16*penthouse;
            if t>0.71 {col=mix(col,sea,penthouse*0.31);}
            let uplight=flutes*penthouse+corner*0.27*height*height;
            light=vec3f(0.484,0.249,0.087)*max(uplight,top)*select(0.09,1.,t>0.49);
        } else if family==2. {
            // Recessed glass bays with either a continuous spine or a
            // ribbon of service floors; bend the bands around rotundas.
            let width=span.x*select(0.19,0.26,bays.x>7.);
            let offset=select(0.5,0.26,t<0.22);
            let spine=cover(abs(xy.x-span.x*offset)-0.5*width,px.x);
            let bronze_work=t>=0.29 && t<0.52;
            trim=select(ice,bronze,bronze_work);
            let sill=strips(xy.y,step_y,1.32,px.y);
            if upright && !round_tower {
                let rail=cover(abs(abs(xy.x-span.x*offset)-width*0.5)-0.34,px.x);
                col=mix(col,select(sea,dark,bronze_work),spine*0.47);
                relief=max(rail,max(corner*0.68,flutes*0.3));
                shadow=spine*0.11+0.21*recess;
            } else {
                col=mix(col,dark,sill*0.67);
                relief=max(strips(xy.y-0.47,step_y,0.46,px.y),0.19*flutes);
                shadow=0.32*below;
            }
            relief=max(relief,top);
            col*=0.8+0.29*height;
            let outline=select(0.,corner*0.67,upright && t<0.27);
            light=select(vec3f(0.119,0.345,0.57),vec3f(0.516,0.276,0.094),bronze_work)*
                max(outline,top)*select(0.,1.,t<0.79);
        } else {
            // Alternating timber screens and deep balcony slabs, their
            // proportions taken from the garden block's paired openings.
            trim=mix(stone,ice,t*0.57);
            let screen=cover(from_edge.x-bay.x*0.87,px.x);
            let grain=select(0.64,0.32,upright);
            let slab=strips(xy.y,bay.y*select(2.,3.,upright),0.61,px.y);
            let recess_y=strips(xy.y+0.75,bay.y*select(2.,3.,upright),0.92,px.y);
            col=mix(col,bronze,screen*grain);
            relief=max(top,max(slab*0.89,flutes*0.26));
            shadow=0.45*recess_y+0.29*reveal;
        }
        // Recessed first floor, deeper at the foot of a high tower.
        col*=mix(0.76,1.,smoothstep(0.,min(14.,span.y*0.3),xy.y));
    } else {
        // Lintels and low plinths also read on a two-storey house.
        let plinth=cover(xy.y-0.49,px.y);
        col*=1.-0.31*plinth;
        relief=0.42*top;
        shadow=0.32*reveal;
    }
    let shade=clamp(1.-shadow,0.47,1.);
    let body=mix(col*shade,trim,relief);
    return Elevation(body,(1.-relief)*shade,light*night*night);
}
