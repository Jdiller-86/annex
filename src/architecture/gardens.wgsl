// Garden details use the same world-metre and pixel convention as the
// building finishes. The basin and the coping share one level surface.
fn garden_pool(i:Out,px:vec2f,noise:vec4f,level:f32)->vec4f {
    let colour=i.tint.rgb;
    let grainy=0.86+0.195*noise.b+0.074*noise.g;
    if i.face.y<0.85 {
        // Stone retaining edge, visible only on falling ground.
        let lip=i.size.y-i.local.y;
        let line=strips(lip+0.04,0.246,0.016,max(px.x,px.y));
        let kick=select(0.52,0.84,lip<0.093);
        return vec4f(colour*grainy*kick*(1.-line*0.34),0.);
    }
    let half=i.size.xz*0.5;
    let pos=i.local.xz;
    let pixel=max(px.x,px.y);
    let seed=i.tint.w;
    let deck=select(0.,1.78,i.size.x>=7.11);
    let coping=vec2f(0.49+0.5*deck,0.45+0.15*seed);
    let inner=half-coping;
    let q=pos+vec2f(0.5*deck,0.);
    // A cast corner, with a wider radius at the shallow steps.
    let radius=min(inner.y*0.72,0.18+0.27*seed+0.58*step(0.,q.x)*step(0.57,seed));
    let d=abs(q)-inner+vec2f(radius);
    let edge=length(max(d,vec2f(0.)))+min(max(d.x,d.y),0.)-radius;
    let vertical=d.x>d.y;
    let along=select(q.x,q.y,vertical);
    let axis=select(px.x,px.y,vertical);
    let across=select(px.y,px.x,vertical);
    let wet=cover(edge,across);
    let rim=cover(edge-0.23,across);
    let joint=strips(along,0.46,0.018,axis);
    let cut=cover(abs(edge-0.23)-0.018,across);
    let edge_stone=mix(colour,vec3f(0.98,0.97,0.926),0.70)*grainy;
    let apron=pos+half;
    let flag=vec2f(0.65,0.51);
    let stagger=0.5*flag.x*(floor(apron.y/flag.y)%2.);
    let block=apron+vec2f(stagger,0.);
    let grout=max(strips(block.x,flag.x,0.023,px.x),strips(block.y,flag.y,0.023,px.y));
    let detail=1.-smoothstep(0.088,0.46,pixel);
    let dye=(hash2(floor(block/flag))-0.5)*detail;
    var border=colour*grainy*(1.+dye*0.135-grout*0.45);
    if seed<0.29 {
        let seam=strips(pos.x,0.139,0.011,px.x);
        let teak=mix(vec3f(0.69,0.415,0.243),vec3f(0.57,0.306,0.19),seed*2.);
        border=teak*grainy*(1.+dye*0.08-0.58*seam);
    }
    border=mix(border,edge_stone*(1.-0.34*joint),rim)*(1.-0.46*cut);
    if wet==0. {return vec4f(border,0.);}
    let thaw=1.-smoothstep(0.31,0.83,frame.season.z);
    let t=frame.eye_time.w*thaw;
    let wave1=textureSampleLevel(grain,linear_repeat,i.world.xz*0.217+vec2f(0.013,-0.04)*t,level+0.51);
    let wave2=textureSampleLevel(grain,linear_repeat,i.world.zx*0.34+vec2f(-0.044,0.012)*t,level+0.70);
    let crease=abs(wave1.g+wave2.b-1.);
    let caustic=1.-smoothstep(0.006,0.076+pixel*0.075,crease);
    let gleam=caustic*(0.088+0.19*detail)+0.21*wave2.g-0.14;
    let depth=smoothstep(-inner.x*0.92,inner.x*0.88,-q.x);
    let blue=mix(vec3f(0.047,0.292,0.476),vec3f(0.062,0.387,0.475),seed);
    let shallow=vec3f(0.186,0.665,0.683);
    var water=mix(shallow,blue,depth)*(1.+gleam*thaw);
    // Curved steps descend from the shallow end. The shadow cast by
    // the coping follows the lip, with a darker glazed waterline tile.
    let run=length(vec2f(inner.x-q.x,max(0.,abs(q.y)-0.32)));
    let stair=cover(run-1.06,pixel)+cover(run-0.73,pixel)+cover(run-0.41,pixel);
    let nosing=strips(run-0.071,0.33,0.054,pixel);
    water=mix(water,vec3f(0.65,0.897,0.837),stair*(0.205+0.095*nosing));
    let grid=max(strips(q.x,0.205,0.014,px.x),strips(q.y,0.205,0.014,px.y));
    let shade=cover(-edge-0.18,across);
    let line=cover(-edge-0.095,across);
    water*=1.-0.135*grid-0.32*shade-0.235*line;
    let ice=vec3f(0.59,0.69,0.726)*(0.83+0.37*noise.b);
    water=mix(ice,water,thaw);
    return vec4f(mix(border,water,wet),wet*(0.57+0.26*wave1.g)*thaw);
}

fn patio_canvas(i:Out,px:vec3f,noise:vec4f)->vec3f {
    let p=i.local/i.size.xyz;
    let ivory=vec3f(0.965,0.931,0.842);
    if p.y<0.76 {
        if p.y>0.3 && i.face.y>0.64 {return ivory*0.83;}
        if p.y>0.159 && p.y<0.194 {return mix(i.tint.rgb,ivory,0.32);}
        return vec3f(0.32,0.251,0.194);
    }
    let r=length(p.xz);
    let arc=atan2(p.z,p.x)*1.27324+4.;
    let panels=abs(fract(arc*0.5)-0.5)*2.;
    let blur=clamp(0.55*max(px.x,px.z)/max(0.01,r*i.size.x),0.01,0.47);
    let band=smoothstep(0.5-blur,0.5+blur,panels);
    let hem=1.-smoothstep(0.013,0.046+blur,abs(panels-0.5));
    let cap=cover(r-0.05,px.x/i.size.x);
    let edge=step(0.89,length(i.face.xz));
    let stripe=select(0.84,0.30,i.tint.w>0.69);
    return mix(i.tint.rgb,ivory,max(cap,max(band*stripe,0.66*edge)))*(0.91+0.18*noise.g-0.26*hem);
}

fn kitchen_bed(i:Out,px:vec3f,noise:vec4f)->vec3f {
    let colour=i.tint.rgb;
    if i.size.w==5.4 {
        if i.face.y<0.67 {return colour*(0.56+0.48*noise.g);}
        let rim=i.size.xz*0.5-abs(i.local.xz);
        let soil=vec3f(0.221,0.134,0.083)*(0.63+0.72*noise.b);
        let line=max(strips(i.local.x,0.462,0.366,px.x),0.34);
        let rows=mix(soil,vec3f(0.283,0.388,0.151),line*0.72);
        return mix(rows,colour*1.23,cover(min(rim.x,rim.y)-0.078,max(px.x,px.z)));
    }
    let tips=saturate(i.local.y/i.size.y);
    let vein=textureSampleLevel(detail_map,linear_repeat,i.world.xz*0.91,material_mip(view_distance(i.world))).b;
    let leaves=(0.56+0.72*tips)*(0.66+0.34*noise.b+0.47*vein);
    let flower=smoothstep(0.8,1.,tips)*step(0.46,noise.g);
    return mix(pasture(colour,noise.g)*leaves,vec3f(0.891,0.547,0.148),flower);
}

// Planted shrubs in town have clusters of blossom at the branch tips.
// Evaluate them on the plant in metres, never in screen or cell space.
fn blossom(i:Out,at:vec2f,leaf:vec3f,detail:f32)->vec3f {
    let seed=i.tint.w;
    let summer=(1.-frame.season.y)*(1.-frame.season.z);
    let bed=textureSampleLevel(grain,linear_repeat,at*0.39,detail+0.75);
    let bloom=smoothstep(0.535,0.687,bed.b+0.14*(bed.r-0.5));
    let flower=textureSampleLevel(detail_map,linear_repeat,at*0.78,detail+0.53);
    let bud=smoothstep(0.536,0.669,flower.b);
    let lilac=vec3f(0.797,0.587,0.804);
    let cream=vec3f(0.952,0.919,0.755);
    let rose=vec3f(0.886,0.283,0.295);
    let petals=select(select(cream,lilac,seed<0.55),rose,seed<0.34);
    let light=smoothstep(0.31,0.79,i.local.y/i.size.y);
    return mix(leaf,petals*(0.66+0.68*flower.r),summer*light*bloom*(0.26+0.73*bud));
}

fn woodwork(i:Out,noise:vec4f,px:vec3f)->vec3f {
    // Run the boards along a deck, upright on a wall, across side
    // panels on a shed. A fence gets wider bays with posts and a cap.
    let dim=i.size.xyz;
    let top=i.face.y>0.55;
    let front=abs(i.face.z)>0.5;
    let along=select(front,dim.x>dim.z,top);
    let x=select(i.local.z,i.local.x,along);
    let w=select(dim.z,dim.x,along);
    let pixel=select(px.z,px.x,along);
    let board=select(x,select(i.local.x,i.local.z,along),top);
    let across=select(pixel,select(px.x,px.z,along),top);
    let high=i.local.y;
    let pitch=0.153;
    let line=strips(board,pitch,0.011,across);
    let bevel=strips(board+0.014,pitch,0.018,across);
    let fine=1.-smoothstep(0.042,0.25,across);
    let variation=hash2(vec2f(floor(board/pitch),i.tint.w))-0.5;
    let grain=sin((board+noise.r*0.088)*96.)*fine;
    let colour=i.tint.rgb;
    var body=colour*(0.884+variation*0.31*fine+noise.b*0.185+grain*0.056)*(1.+0.127*bevel-0.72*line);
    if min(dim.x,dim.z)<0.19 && max(dim.x,dim.z)>4. && dim.y>0.82 && dim.y<1.8 {
        let bay=w/max(1.,round(w/2.21));
        let u=x+0.5*w;
        let post=strips(u,bay,0.154,pixel);
        let reveal=strips(u-0.093,bay,0.035,pixel);
        let back=step(0.,i.face.x+i.face.z);
        let runner=strips(high-0.313*dim.y,0.477*dim.y,0.114,px.y);
        let rail=select(0.,runner*back,high<dim.y-0.15);
        let cap=select(cover(dim.y-high-0.077,px.y),1.,top);
        let edge=cover(abs(dim.y-high-0.104)-0.024,px.y);
        let stain=mix(colour,vec3f(0.329,0.251,0.166),0.48);
        body=mix(body,stain*(0.78+noise.r*0.45),max(post,rail));
        body=mix(body,colour*select(0.73,1.12,top),cap);
        body*=1.-0.4*edge-0.36*reveal-0.4*cover(high-0.12,px.y);
    }
    return body;
}

fn garden_path(i:Out,noise:vec4f,px:vec2f,slab:f32)->vec3f {
    let pos=i.local.xz+i.size.xz*0.5;
    let margin=i.size.xz*0.5-abs(i.local.xz);
    let crosswise=i.size.x>i.size.z;
    let q=select(pos,pos.yx,crosswise);
    let span=select(i.size.xz,i.size.zx,crosswise);
    let pixel=select(px,px.yx,crosswise);
    let side=select(margin.x,margin.y,crosswise);
    let broad=span.x>=2.5;
    let concrete=i.tint.rgb*(0.21+slab*0.85)*(0.86+0.186*noise.b+0.087*noise.r);
    let edge=cover(side-0.112,pixel.x);
    let seed=i.tint.w;
    // Stretch the flagstones to the nearest whole course at the steps.
    let width=span.x/select(1.,2.,broad || seed>0.6);
    let pitch=span.y/max(1.,round(span.y/select(0.91,2.56,broad)));
    let joints=max(strips(q.x,width,0.022,pixel.x),strips(q.y,pitch,0.024,pixel.y));
    let arris=max(strips(q.x-0.028,width,0.023,pixel.x),strips(q.y-0.024,pitch,0.021,pixel.y));
    var col=concrete*(1.-0.49*joints+0.09*arris);
    let border=cover(side-0.215,pixel.x);
    if seed<0.435 {
        // Brick walks and the soldier courses edging a wider drive.
        let row=floor(q.x/0.137);
        let run=q.y+0.135*(row%2.);
        let seam=max(strips(q.x,0.137,0.014,pixel.x),strips(run,0.27,0.016,pixel.y));
        let t=hash2(vec2f(row,floor(run/0.27)))-0.5;
        let brick=mix(vec3f(0.643,0.351,0.244),vec3f(0.62,0.528,0.396),saturate(seed*1.23+noise.r*0.38));
        let texture=brick*(0.81+0.304*noise.g+0.25*t*(1.-smoothstep(0.056,0.18,max(px.x,px.y))));
        col=mix(col,texture*(1.-0.382*seam),select(1.,border,broad || seed<0.24));
    } else {
        col*=1.-0.13*border-0.37*cover(abs(side-0.184)-0.013,pixel.x);
    }
    if broad {
        let tracks=abs(abs(q.x-span.x*0.5)-0.753);
        col*=1.-(0.04+noise.r*0.084)*cover(tracks-0.19,pixel.x+0.32);
    }
    return col*(1.-edge*0.13);
}
