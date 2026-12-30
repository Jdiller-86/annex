// Walk a short, horizontal part of the reflected ray. Each lookup
// proposes an oriented box. Use the continuous intersection to shade
// the *other* wall, even when it is outside the visible camera frustum.
fn across_street(p:vec3f,ray:vec3f,px:vec2f,dist:f32)->vec4f {
    let r=ray/max(length(ray.xz),0.13);
    let scale=vec2f(textureDimensions(fronts))/10240.;
    var nearest=96.;
    var wall=vec4u(0);
    var normal=vec3f(0.);
    var along=0.;
    var weight=0.;
    let floor_px=max(0.096,max(px.x,px.y));
    for (var index=0;index<4;index+=1){
        let reach=12.+f32(index)*14.5;
        if nearest+10.<reach {break;}
        let hit=p.xz+r.xz*reach;
        if any(abs(hit)>vec2f(5120.)) {break;}
        let data=textureLoad(fronts,vec2i((hit+5120.)*scale),0);
        if data.y==0u || data.x==wall.x {continue;}
        let centre=vec2f(f32(data.x&65535u),f32(data.x>>16u))*0.16-5120.;
        let half=vec2f(f32(data.y&255u),f32((data.y>>8u)&255u))*0.125;
        let base=f32((data.y>>16u)&2047u)*0.5-48.;
        let cap=f32(data.w&2047u)*0.5-48.;
        let axis=unpack2x16snorm(data.z);
        let deep=vec2f(-axis.y,axis.x);
        let offset=p.xz-centre;
        let origin=vec3f(dot(axis,offset),p.y,dot(deep,offset));
        let dir=vec3f(dot(axis,r.xz),r.y,dot(deep,r.xz));
        let inv=select(vec3f(1.),vec3f(-1.),dir<vec3f(0.))/max(abs(dir),vec3f(0.0001));
        let a=(vec3f(-half.x,base,-half.y)-origin)*inv;
        let b=(vec3f(half.x,cap,half.y)-origin)*inv;
        let enter=min(a,b);
        let leave=max(a,b);
        let far=min(leave.x,min(leave.y,leave.z));
        let near=max(enter.y,max(enter.x,enter.z));
        // Skip the reflecting wall itself, including its shallow reveals.
        if near<1.47 || near>=nearest || far<=near {continue;}
        let local=origin+dir*near;
        let end=enter.x>enter.z;
        let face=select(deep,axis,end)*select(1.,-1.,select(dir.z,dir.x,end)>0.);
        normal=select(vec3f(face.x,0.,face.y),vec3f(0.,1.,0.),enter.y==near);
        along=select(local.x+half.x,local.z+half.y,end);
        nearest=near;
        wall=data;
        weight=smoothstep(0.,1.35+floor_px*1.61,far-near);
    }
    if wall.y==0u {return vec4f(0.);}
    let pixel=floor_px*(1.12+0.014*nearest);
    let tint=vec3f(f32((wall.w>>11u)&127u),f32((wall.w>>18u)&127u),f32(wall.w>>25u))/127.;
    let base=f32((wall.y>>16u)&2047u)*0.5-48.;
    let level=p.y+r.y*nearest-base;
    let glass=(wall.y>>27u)>0u;
    let trim=vec3f(0.943,0.922,0.839);
    let stone=mix(tint,trim,select(0.177,0.04,glass));
    let rib=strips(along,select(2.844,2.14,glass),select(0.983,0.187,glass),pixel);
    let sill=strips(level,3.47,select(1.081,0.416,glass),pixel);
    let pane=mix(vec3f(0.176,0.213,0.255),tint,select(0.093,0.503,glass));
    let face=mix(pane,stone,max(rib,sill));
    let surface=mix(face,vec3f(0.462,0.445,0.412),normal.y);
    let lit=saturate(dot(normal,frame.sun.xyz))*(1.-frame.weather.x);
    let light=mix(vec3f(0.59,0.731,0.874),vec3f(1.56,1.412,1.237),lit);
    let fade=(1.-smoothstep(34.,65.,nearest))*(1.-smoothstep(318.,665.,dist));
    return vec4f(surface*light,weight*fade);
}

// The copper fanlight curves tangent to the jambs. Evaluate the opening
// at the wall as well as at the sun's intersection behind the casing.
fn arch_distance(delta:vec2f,size:vec2f,scale:vec2f)->f32 {
    let arc=vec2f(delta.x,max(0.,(delta.y-size.y)*scale.y/scale.x+size.x));
    return max(length(arc)-size.x,-delta.y-size.y);
}

// Share this wall treatment between fading wings, round towers, and the
// permanent opaque masses. Only the latter run through the depth prepass,
// so their dedicated fragment entry point never issues a discard.
@fragment fn facade_fragment(i:Out)->@location(0) vec4f {
    let noise=object_grain(i.world);
    let footprint=max(fwidth(i.local),vec3f(0.011));
    return facade(i,noise,footprint,view_distance(i.world));
}

// The two display depths sit behind the glass, measured from the wall
// in metres. Trace across mullions so a table seen through one window
// slides behind the neighbouring frame as the camera travels past.
fn display_fittings(tenant:u32,at:vec2f,back:bool,lod:f32,bays:f32,seed:f32)->vec4f {
    if at.x<0. || at.x>=bays || at.y<=0. || at.y>=1. {return vec4f(0.);}
    let bay=u32(floor(at.x));
    let variant=select(bay,(bay>>1u)^bay,back)&1u;
    let sheet=4u*tenant+select(0u,2u,back)+variant;
    let tile=vec2f(f32(sheet%8u),f32(sheet/8u));
    let pattern=hash2(vec2f(f32(bay),seed*41.5));
    let height=select(mix(0.83,1.09,pattern),1.,back);
    let u=select(fract(at.x),1.-fract(at.x),pattern<0.46);
    let st=vec2f(u,at.y/height);
    let uv=tile+clamp(st,vec2f(0.032),vec2f(0.968));
    let texel=textureSampleLevel(detail_map,linear_repeat,uv*0.125,1,lod);
    // Leave sightlines between displays. A bookcase or flower stand
    // belongs to a particular bay, not to every pane of a long facade.
    let full=back || bays<5. || (bay+u32(seed*7.))%3u!=0u;
    return texel*select(0.,1.,full);
}

fn shopfront(room:vec4f,tenant:u32,tile:vec2f,rd:vec3f,window:vec2f,spread:f32,bays:f32,seed:f32)->vec4f {
    let slope=rd.xy/(window*max(rd.z,0.163));
    let lod=clamp(log2(max(0.5,spread*119.)),0.,2.83);
    let rear=display_fittings(tenant,tile+slope*1.85,true,lod,bays,seed);
    let stock=display_fittings(tenant,tile+slope*0.451,false,lod,bays,seed);
    let warm=vec3f(1.,0.919,0.828);
    let shade=room.rgb*(1.-rear.a)+rear.rgb*warm*0.52;
    let tone=stock.rgb*vec3f(1.16,1.091,0.984)+(1.-stock.a)*shade;
    let glass=smoothstep(0.16,0.62,rd.z)*(1.-smoothstep(0.038,0.086,spread));
    let highlight=smoothstep(0.65,0.932,tone.r)*(0.058+0.137*tile.y);
    return mix(room,vec4f(tone,(1.-stock.a)*room.w+highlight),glass);
}

fn facade(i:Out,noise:vec4f,footprint:vec3f,dist:f32)->vec4f {
    let p=i.world;
    let k=i.size.w;
    let n=normalize(i.normal);
    let detail_mip=material_mip(dist);
    var col=i.tint.rgb;
    var rough=0.77;
    var metal=0.;
    var emit=vec3f(0.);
    var ao=1.;
    let front=abs(i.face.z)>0.5;
    let drum=k>3.85;
    let length_along=select(select(i.size.z,i.size.x,front),(i.size.x+i.size.z)*1.571,drum);
    var around=0.;
    if drum {around=atan2(i.local.z/i.size.z,i.local.x/i.size.x)*0.15915494*length_along;}
    let xy=vec2f(select(select(i.local.z,i.local.x,front),around,drum)+length_along*0.5,i.local.y);
    // High-rise finishes carry the district family above the fractional
    // address variation. A negative value denotes residential floors.
    let high=abs(i.tint.w)>1.;
    let family=select(0.,floor(abs(i.tint.w)),high);
    let t=abs(i.tint.w)-family;
    let homes=i.tint.w<0.;
    let kind=i32(round((k-3.)*10.));
    let tower=kind==4 || drum;
    let landing=family==2. && tower && min(i.size.x,i.size.z)<0.7;
    let works=kind==6 || kind==7;
    let shop=kind==5;
    let office=kind==3 || kind==8;
    let pitched=kind==1 || kind==7;
    let default_height=select(select(3.14,3.7,tower || office || shop),5.4,works);
    let storey=select(default_height,select(3.72,3.12,homes),high);
    // One continuous family of bays per address, anchored to the actual
    // walls. Long masonry windows, paired casements and ribbon glazing
    // have different proportions at the same density.
    let residence=kind==2;
    let formal=kind==0 && t<0.48;
    let ribbon=residence && t>0.69;
    let paired=residence && t<0.37;
    let domestic=select(select(2.9+t*0.78,2.59,formal),4.12,paired || ribbon);
    var pane_width=select(select(domestic,2.12,office || shop),1.31+0.54*t,tower);
    if high && !shop {
        if family==1. {
            let rhythm=select(2.31,2.74,homes)+0.29*t;
            pane_width=select(rhythm,3.54+0.29*t,t>0.67 && t<0.901);
        }
        if family==2. && residence {pane_width=select(2.84,3.58,paired || ribbon);}
        if family==3. && !tower {pane_width=select(2.46,3.32,homes)+0.48*t;}
    }
    let drawing=i.tag>>25u;
    let cottage=drawing==3u;
    let min_bays=select(1.,2.,cottage && front);
    let count=max(vec2f(min_bays,1.),floor(vec2f(length_along,i.size.y)/vec2f(pane_width,storey)+0.5));
    let tile=xy*count/vec2f(length_along,i.size.y);
    let cell=floor(tile);
    let uv=fract(tile);
    let centered=uv-0.5;
    // One row per elevation in the pattern book. Use the bay centre to
    // re-sample the room grid on narrower or wider footprints. Left and
    // right swap on a reflection, the street and garden stay where they are.
    var address=i;
    var use_id=0u;
    // Test the complete pair, even at a cropped corner or next to the
    // lobby. A shared office is only valid across two matching plan cells.
    let pair=floor(cell.x*0.5)*2.;
    let other=2.*pair+1.-cell.x;
    var same_use=true;
    var opening_at=vec4f(0.);
    if drawing==2u {
        address.tag=i.tag&131071u;
        if cell.y==0. && i.face.z<0. {opening_at=staff_cut(i.size.x,i.tag);}
    }
    if public_lobby(k) && cell.y==0. && i.face.z<0. {
        opening_at=lobby_cut();
    }
    if drawing==1u || cottage {
        address.tag=i.tag&131071u;
        let sheet=(i.tag>>17u)&255u;
        let base=3u*(sheet&63u);
        let mirrored=(sheet&64u)!=0u;
        let above=cell.y>0. || (!cottage && (sheet&128u)!=0u);
        let dims=drawings[base];
        if !cottage && !above && front && (shop || kind==0) {
            opening_at=block_door(i.size.x,i.size.y,i.tag,i.face.z>0.);
        }
        let units=select(dims.y,dims.x,front);
        let face=select(select(2u,3u,(i.face.x>0.)!=mirrored),select(0u,1u,i.face.z>0.),front);
        let column=select(cell.x,count.x-cell.x-1.,front && mirrored);
        let slot=min(u32((column+0.5)*f32(units)/count.x),units-1u);
        let packed=drawings[base+select(1u,2u,above)][face];
        use_id=(packed>>(slot*4u))&15u;
        let neighbour=select(other,count.x-other-1.,front && mirrored);
        let next=min(u32(max(0.,neighbour+0.5)*f32(units)/count.x),units-1u);
        same_use=((packed>>(next*4u))&15u)==use_id;
    }
    // Opposite elevations and offset wings should not repeat the same
    // lit rooms. Keep the offset independent of camera and build height.
    let outside_lobby=abs((pair+1.)*length_along/count.x-0.5*length_along-opening_at.x);
    let full_pair=pair+1.<count.x && (opening_at.y<=0. || outside_lobby>=opening_at.y+length_along/count.x+0.17);
    let workspace=use_id==13u || use_id==15u || (use_id==0u && (office || (tower && !homes) || (shop && k==3.5)));
    let joined=workspace && full_pair && same_use && length_along/count.x<2.76 && !drum;
    var room_x=select(cell.x,pair,joined);
    let house=kind<=1 && !high;
    if high || house {
        room_x+=round(length_along*3.)+7.*f32(kind)+select(0.,19.,front && !drum)
                +select(0.,31.,!drum && i.face.x+i.face.z<0.);
    }
    let rand=hash2(vec2f(room_x,cell.y)+floor(t*113.));
    let rand2=hash2(vec2f(room_x,cell.y*4.07+t*130.));
    // Use projected metres on each individual facade. The back of a
    // block and its nearer corner can cross detail bands independently.
    let extent=vec2f(length_along,i.size.y);
    let window=extent/count;
    let sx=select(select(footprint.z,footprint.x,front),length(footprint.xz),drum);
    let px=vec2f(sx,footprint.y);
    let step_uv=px/window;
    let spread=max(step_uv.x,step_uv.y);
    let detailed=1.-smoothstep(0.033,0.164,spread);
    let visibility=1.-smoothstep(0.155,0.72,spread);
    let edge=abs(uv.x-0.5);
    let domestic_size=select(select(select(vec2f(0.24+t*0.09,0.259),vec2f(0.221,0.326),formal),
                               vec2f(0.368,0.301),paired),vec2f(0.449,0.299),ribbon);
    let window_size=select(select(domestic_size,vec2f(0.373,0.303),office),vec2f(0.469,0.405),tower || shop);
    var glass_area=select(window_size,vec2f(0.388,0.114),works);
    let heritage=family==1. && !shop;
    let double_light=heritage && t>0.67 && t<0.901;
    let arched=heritage && !double_light && t>0.187 &&
        (cell.y==count.y-1. || (t>0.355 && cell.y==0.) || t>0.91);
    let plant=family==2. && tower && !homes && !landing && count.y>=12.
                && cell.y==floor(count.y*(0.49+0.28*t));
    if high && !shop {
        if landing {
            glass_area=vec2f(0.477,0.418);
        } else if plant {
            glass_area=vec2f(0.433,0.17);
        } else if family==1. {
            let slender=t<0.196 || t>0.906;
            glass_area=vec2f(select(0.318,0.266,homes || slender),select(0.316,0.379,slender || arched));
            if double_light {glass_area=vec2f(0.366,0.331);}
        } else if family==3. && !tower {
            glass_area=vec2f(select(0.408,0.348,homes && !ribbon),0.332);
        } else if tower {
            // Deep spandrels on ribbon towers, tall lights between fins.
            glass_area=select(vec2f(0.465,0.327),vec2f(0.424,0.411),t>0.41);
        } else if residence {
            glass_area=select(vec2f(0.326,0.304),vec2f(0.407,0.334),paired || ribbon);
        }
    }
    // Keep the rails and storey lines of tall glazed buildings intact.
    // Room use controls their blinds, light and furnishing instead.
    let private_pane=use_id==9u || use_id==14u;
    let living=use_id==5u || use_id==7u;
    let stair=use_id==4u;
    var centre=select(0.041,0.211,works);
    // At the fire and ambulance bays, lift the sill of the watch room
    // above the shutter housing. The side offices keep full-height panes.
    if k==3.82 && i.face.z<0. && cell.y==1. {
        glass_area.y=0.198;
        centre=0.118;
    }
    if !high && !office && !tower && !shop && use_id!=0u {
        if private_pane {
            glass_area=vec2f(0.157,0.146);
            centre=0.176;
        } else if living {
            glass_area=select(vec2f(0.354,0.314),vec2f(0.307,0.345),formal);
        } else if stair {
            glass_area=vec2f(0.156,0.393);
        } else if use_id==6u {
            glass_area=vec2f(0.294,0.197);
            centre=0.115;
        } else if use_id==11u || use_id==2u {
            glass_area=vec2f(0.387,0.418);
            centre=0.;
        }
    }
    let wall_uv=vec2f(xy.x,xy.y-select(0.,0.17,works));
    let aperture=abs(centered-vec2f(0.,centre))-glass_area;
    var border=max(aperture.x,aperture.y);
    if arched {border=arch_distance(centered-vec2f(0.,0.041),glass_area,window);}
    let is_wall=abs(i.face.y)<0.3;
    let antialias=clamp(spread*0.49,0.004,0.22);
    let glazed=1.-smoothstep(-antialias,antialias,border);
    let frame_mask=1.-smoothstep(0.022-antialias,0.022+antialias,border);
    let mullion=1.-smoothstep(0.001,select(0.015,0.043,paired)+0.003*antialias,edge);
    let sill=1.-smoothstep(0.007,0.024,abs(uv.y-0.244));
    let rim=1.-smoothstep(0.002,0.048,min(uv.y,1.-uv.y));
    let plank=1.-smoothstep(0.,0.13,fract(wall_uv.y*5.1));
    let bricks=vec2f(xy.x*2.65+floor(xy.y*7.7)*0.5,xy.y*7.7);
    let mortar=1.-smoothstep(0.01,0.093,min(fract(bricks.x),fract(bricks.y)));
    let iron=1.-smoothstep(0.,0.15,fract(xy.x*3.2));
    let brick_var=hash2(floor(bricks));
    let brick=(1.-0.18*mortar)*(0.92+0.16*brick_var);
    let rib=select(1.-0.2*plank,1.-0.25*iron,works);
    let finish_type=select(select(brick,rib,pitched || works),1.-rim*0.22,office || tower || shop);
    col*=mix(1.,finish_type,detailed);
    col*=0.91+0.12*noise.g+0.078*noise.a;
    var entry=false;
    var door=Door(0.,0.,0.,0u);
    if cottage && front && cell.y==0. {
        door=doorway(i.size.x,count.x,i.tag,i.face.z>0.);
        entry=cell.x==door.column;
    }
    let from_lobby=abs((cell.x+0.5)*window.x-0.5*length_along-opening_at.x);
    let commercial_entry=opening_at.y>0. && (from_lobby<opening_at.y+window.x*glass_area.x+0.09
        || abs(i.local.x-opening_at.x)<opening_at.y+0.158);
    // Shutters and barn doors replace the lower window band. Reserve a
    // complete bay if its sill would cut the door or its overhead rail.
    let sill_height=(cell.y+0.5+centre-glass_area.y)*window.y;
    let loading=i.face.z<0. && (
        ((k==3.61 || k==3.7 || k==3.02 || k==3.31) && sill_height<4.87)
        || (k==3.82 && cell.y==0.));
    if is_wall {
        col*=1.-0.23*rim*visibility;
        if (residence || formal) && !entry && !commercial_entry && !loading {
            let trim=select(vec3f(0.85,0.809,0.738),vec3f(0.19,0.216,0.238),ribbon);
            let head=select(0.041,0.083,formal);
            let relief=abs(abs(centered.y-centre)-glass_area.y-head*0.45);
            let lintel=(1.-smoothstep(head*0.52,head*0.57+antialias,relief))
                      *(1.-smoothstep(glass_area.x+0.035,glass_area.x+0.073+antialias,edge));
            let bay=select(0.,1.,paired && cell.x%3.==1.);
            let reveal=smoothstep(0.35,0.476,edge)*select(0.28,0.05,formal || ribbon);
            col=mix(col,trim,lintel*detailed*0.62);
            col*=1.-(0.34*bay+reveal)*visibility;
            if ribbon {
                col=mix(col,trim,(1.-smoothstep(0.277,0.392,abs(centered.y-0.04)))*visibility*0.78);
            }
        }
        // The panes sit behind the wall. Trace each point back to the
        // opening along the sun, for a crisp lintel and jamb shadow that
        // turns with the hour and is far finer than the shadow map.
        let bay_size=vec2f(length_along,i.size.y)/count;
        if visibility>0. && !drum {
            let across=select(-sign(i.face.x),sign(i.face.z),front)*normalize(vec3f(n.z,0.,-n.x));
            let facing=dot(n,frame.sun.xyz);
            if facing>0.02 {
                let recess=select(select(0.27,0.17,works),select(0.103,0.356,heritage),high || tower);
                let shift=vec2f(dot(across,frame.sun.xyz),frame.sun.y)/facing;
                let pos=centered+clamp(shift*recess,vec2f(-1.1),vec2f(1.1))/bay_size-vec2f(0.,centre);
                let behind=abs(pos)-glass_area;
                var aperture_distance=max(behind.x,behind.y);
                if arched {aperture_distance=arch_distance(pos,glass_area,window);}
                let blocked=smoothstep(-antialias,antialias,aperture_distance);
                // The coping and each projecting course shade the wall.
                let drop=i.size.y-xy.y;
                let eave=1.-smoothstep(0.38*shift.y,0.38*shift.y+0.09+antialias*3.,drop);
                let ledge=select(0.,1.-smoothstep(0.10*shift.y,0.10*shift.y+0.03+antialias*3.,(1.-uv.y)*bay_size.y),office || shop || formal);
                facade_sun=1.-visibility*max(select(blocked*glazed*0.82,0.,entry || commercial_entry || loading),max(eave*0.74,ledge*0.5));
            }
            // Rain carries soot down from sills and copings. Edges catch
            // the light and the lowest courses collect splashed dirt.
            let run=textureSampleLevel(grain,linear_repeat,vec2f(xy.x*0.21+t*7.,xy.y*0.013+t),detail_mip*0.5);
            let streak=smoothstep(0.50,0.74,run.g)*(1.-smoothstep(0.,9.,i.size.y-xy.y)*0.55);
            col*=1.-0.17*streak*visibility;
            let corner=min(xy.x,length_along-xy.x);
            col*=1.+0.13*(1.-smoothstep(0.05,0.24+antialias*3.,corner))*visibility;
            col*=mix(vec3f(0.70,0.66,0.62),vec3f(1.),smoothstep(0.,2.6,xy.y+1.3*(run.b-0.5)));
        }
    }
    if entry {
        let bone=mix(vec3f(0.954,0.95,0.882),vec3f(0.847,0.746,0.644),fract(2.71*t));
        let wall=cladding(col,i.tint.rgb,xy,extent,px,bone,t,pitched);
        let relief=elevation(wall,i,xy,extent,count,px,family,t,false,false);
        let surface=house_door(i,n,relief.tint,door,px,dist);
        col=surface.rgb;
        rough=mix(0.78,0.218,surface.glass);
        metal=0.236*surface.glass;
        emit=surface.lamps;
        ao=0.76+0.24*smoothstep(0.,4.7,xy.y);
    } else if commercial_entry {
        let surface=block_entrance(i,n,col,opening_at,px,dist);
        col=surface.rgb;
        rough=mix(0.682,0.156,surface.glass);
        metal=0.088+0.192*surface.glass;
        emit=surface.lamps;
        ao=0.82;
    } else if loading {
        // Retain the ribs and masonry, including when the roller fades.
        col*=0.89+0.11*smoothstep(0.,1.1,xy.y);
    } else if is_wall {
        let view_dir=normalize(frame.eye_time.xyz-p);
        let refl=reflect(-view_dir,n);
        let pane_variation=0.94+(rand-0.5)*0.38*visibility;
        let reflection=mix(vec3f(0.196,0.249,0.28),vec3f(0.56,0.692,0.806),smoothstep(-0.88,0.51,refl.y+0.08*(rand-0.5)*visibility));
        var glass=mix(vec3f(0.175,0.212,0.26),reflection,select(0.57,0.88,tower))*pane_variation;
        var interior_glow=vec3f(1.);
        var fluorescent=0.;
        var display_light=vec3f(0.);
        if dist<245. && glazed>0.01 && !landing && !plant {
            let near=1.-smoothstep(95.,245.,dist);
            let horizontal=normalize(vec3f(n.z,0.,-n.x));
            let direction=select(-sign(i.face.x),sign(i.face.z),front);
            let rd=vec3f(-dot(view_dir,horizontal)*select(direction,1.,drum),-view_dir.y,max(dot(n,view_dir),0.0001));
            let dims=vec2f(length_along,i.size.y)/count;
            // Podiums without a tenant use the same broad glazing as a
            // shop. Only a named tenant actually has a retail display.
            let retail=shop && k>3.5 && cell.y<0.5;
            let business=shop || office || works || (tower && !homes);
            let fallback=select(select(5u,8u,rand<0.39),13u,business);
            let id=select(use_id,fallback,use_id==0u);
            let inside_uv=select(uv,vec2f(0.5*(tile.x-pair),uv.y),joined);
            let span=select(dims,vec2f(2.*dims.x,dims.y),joined);
            var room=interior(inside_uv,rd,span,rand,rand2,retail,id,spread);
            if retail && i.face.z<0. && frame.params.y<0.5 {
                let tenant=u32(round((k-3.5)*512.))-1u;
                room=shopfront(room,tenant,tile,rd,dims,spread,count.x,t);
                display_light=room.rgb*room.rgb*near*brightness()*0.129;
            }
            let across=xy+vec2f(rd.x,rd.y)*(26./max(rd.z,0.14));
            let block=floor(across.x/23.);
            let heights=9.+hash2(vec2f(block,floor(t*9.)))*select(13.,48.,tower || office);
            let sky=smoothstep(heights-0.46,heights+0.46,across.y);
            let wall=abs(fract(across/vec2f(3.1,3.55))-0.5);
            let opening=1.-smoothstep(0.225,0.254,max(wall.x,wall.y));
            let stone=mix(vec3f(0.45,0.39,0.33),vec3f(0.66,0.69,0.66),hash2(vec2f(block,11.)));
            let opposite=mix(stone*0.72,vec3f(0.27,0.31,0.33),opening*0.55);
            let landscape=mix(vec3f(0.224,0.25,0.24),opposite,smoothstep(-0.92,0.28,across.y));
            let reflected=mix(landscape,vec3f(0.67,0.814,0.965),sky);
            let lite=room.rgb*(0.51+0.28*rand)+room.a*0.48;
            let f=select(0.32,0.63,tower)+0.32*pow(1.-rd.z,2.);
            let pane=mix(lite,reflected,f)*vec3f(0.83,0.917,1.);
            let trim=min(-aperture.x*dims.x,-aperture.y*dims.y);
            let reveal=mix(0.55,1.,smoothstep(-0.005,0.114,trim));
            glass=mix(glass,pane*reveal*pane_variation,near);
            interior_glow=mix(vec3f(1.),(room.rgb*room.rgb*1.68+0.056)*reveal,near);
            fluorescent=room.a*near;
            if shop && cell.y<0.5 && frame.params.y<0.5 {
                let street=across_street(p,refl,px,dist);
                let spec=0.23+0.24*pow(1.-rd.z,2.);
                let shine=mix(glass_reflection(refl),street.rgb,street.a);
                glass=mix(glass,shine*vec3f(0.92,0.976,1.),spec*near*brightness());
            }
        }
        if high && (tower || office) && !landing && !plant && dist<665. && brightness()>0. && frame.params.y<0.5 {
            let street=across_street(p,refl,px,dist);
            let fresnel=pow(1.-saturate(dot(n,view_dir)),2.);
            let spec=select(0.466,0.768,tower);
            let reflectivity=(spec+0.192*fresnel)*street.a*brightness();
            let finish=street.rgb*vec3f(0.815,0.94,1.07)+vec3f(0.044,0.078,0.107);
            glass=mix(glass,finish,reflectivity);
        }
        if tower {
            // Glass takes its transmittance from the same lot as its
            // mullions. Vary the coating, spandrels and vertical fins.
            let coating=select(select(vec3f(0.787,1.102,1.044),vec3f(1.213,1.036,0.82),t<0.29),
                               select(vec3f(0.924,1.034,1.21),vec3f(0.898,0.953,1.017),t>0.83),t>0.63);
            let tinted=dot(i.tint.rgb,vec3f(0.25,0.62,0.13));
            let pane_tone=mix(vec3f(tinted),i.tint.rgb,0.68);
            let body=select(0.69+0.73*pane_tone,min(vec3f(1.49),0.34+1.43*pane_tone),high);
            glass*=coating*body;
            let band=1.-smoothstep(0.13,0.19+antialias,min(uv.y,1.-uv.y));
            if t<0.46 {
                glass=mix(glass,glass*0.55,band*visibility);
                col*=0.62;
            } else if !high {
                let fin=1.-smoothstep(0.0,0.031+antialias,min(uv.x,1.-uv.x));
                let spacing=select(4.,2.,t>0.54);
                let rib=select(0.,fin,round(tile.x)%spacing==0.);
                glass+=vec3f(0.3)*rib*visibility;
                col=mix(col,vec3f(0.91,0.89,0.84),rib*visibility);
            }
            if high {
                // Keep the sky gradient continuous across adjacent panes.
                // The warm reflection follows the sun and cloud cover.
                let clear=brightness()*(1.-frame.weather.x);
                let sunset=1.-smoothstep(0.04,0.36,abs(frame.sun.y));
                let horizon=smoothstep(-0.22,0.18,refl.y);
                let sunward=smoothstep(0.67,1.,dot(refl,frame.sun.xyz));
                glass*=mix(vec3f(1.),vec3f(1.31,1.069,0.94),clear*sunset*horizon);
                glass+=mix(vec3f(0.14,0.175,0.21),vec3f(0.39,0.15,0.045),sunset)*sunward*clear*horizon;
            }
        }
        if use_id!=0u {
            if private_pane {
                glass=mix(glass,vec3f(0.465,0.557,0.586),0.53);
                interior_glow=mix(interior_glow,vec3f(0.81),0.73);
            } else if use_id==8u || use_id==15u {
                // Pleated curtains in private rooms. They hang from the
                // lintel so their position follows the real aperture.
                let closed=0.24+0.68*rand2;
                let drawn=cover(glass_area.x*(1.-closed)-edge,step_uv.x);
                let fold=strips(xy.x,0.172,0.073,px.x);
                let fabric=mix(vec3f(0.529,0.42,0.337),vec3f(0.52,0.592,0.623),rand);
                glass=mix(glass,fabric*(1.-0.27*fold),0.64*drawn*visibility);
                interior_glow*=1.-0.67*drawn*visibility;
            }
        }
        let wall=col;
        var frame_col=select(vec3f(0.88,0.86,0.82),vec3f(0.195,0.2,0.214),tower || shop || office || works || ribbon);
        if heritage {
            frame_col=select(vec3f(0.174,0.139,0.103),vec3f(0.685,0.648,0.578),t>0.471 && t<0.816);
            glass=mix(glass*0.78,glass*vec3f(1.09,1.035,0.91),smoothstep(0.54,0.85,rand));
        }
        col=mix(col,frame_col,frame_mask*visibility);
        col=mix(col,glass,glazed*visibility);
        col=mix(col,frame_col,(mullion+sill*0.42)*glazed*detailed*select(0.63,0.12,tower));
        rough=mix(0.81,0.245,glazed);
        metal=0.23*glazed;
        ao=0.76+0.24*smoothstep(0.,4.7,xy.y);
        let suite=hash2(vec2f(floor(room_x/2.),cell.y+t*37.));
        let floor_active=hash2(vec2f(t*46.,cell.y));
        let gloom=(1.-brightness())*(1.-brightness());
        var schedule:Shift;
        if gloom>0. {
            schedule=working_hours(address.tag,t);
            // Family rooms and kitchens stay busy after dinner. Keep
            // bedrooms and utility rooms quieter at the same hour.
            let family_room=living || use_id==6u;
            let bias=select(0.,0.142*schedule.evening,family_room)
                +select(0.,0.097*schedule.evening,house && !schedule.business)
                -select(0.,0.146,private_pane || use_id==15u);
            var lamp=suite_light(suite,floor_active,rand2,bias,schedule);
            if stair || use_id==3u { lamp=schedule.lamp*0.42; }
            if shop && cell.y<0.5 { lamp=schedule.lamp*mix(0.13,1.,schedule.evening); }
            var room=interior_glow*(0.47+rand*0.437)+vec3f(fluorescent*1.65);
            if house && !schedule.business {
                let shade=select(0.079,0.173,family_room);
                room=(room*1.69+shade)*vec3f(1.,0.928,0.771);
            }
            emit=lamp*glazed*room*gloom*(1.-mullion*0.82);
        }
        emit+=vec3f(0.50,0.55,0.59)*fluorescent*glazed*brightness()*0.74;
        emit+=display_light*glazed*(1.-mullion*0.78);
        let rebate=abs(border-0.031);
        col*=1.-(1.-smoothstep(0.002,0.021,rebate))*detailed*0.29;
        if house && visibility>0. {
            let surround=joinery(wall,i.tint.rgb,glass,xy,extent,(centered-vec2f(0.,centre))*window,
                glass_area*window,window,px,vec2f(rand,rand2),t,pitched);
            let weight=1.-smoothstep(0.081,0.318,spread);
            col=mix(col,surround.rgb,weight);
            emit*=mix(1.,surround.a,weight);
        }
        if high && visibility>0. {
            // Group the bays by structural piers. At grazing distance
            // the joints lose contrast before the larger bays disappear.
            let joint=strips(xy.x,window.x,0.067*window.x,px.x);
            let pier=strips(xy.x,window.x,0.178*window.x,px.x);
            let floor_edge=strips(xy.y,window.y,0.117*window.y,px.y);
            let course=round(tile.y);
            let head=course==count.y || course==0.;
            let bay=round(tile.x);
            let jamb=bay==0. || bay==count.x;
            let group=select(3.,2.,t>0.57);
            let primary=jamb || bay%group==0.;
            let stringer=head || course%select(4.,6.,t>0.54)==0.;
            let fine=detailed*(1.-smoothstep(0.074,0.18,antialias));
            var frame=vec3f(0.);
            var mask=0.;
            if family==1. {
                // Ashlar is laid across the opening, with the fanlight
                // continuing below a radial course of stone voussoirs.
                let dressed=mix(vec3f(0.945,0.879,0.734),i.tint.rgb,0.186);
                let deeper=vec3f(0.114,0.141,0.176);
                let arch_col=select(dressed,vec3f(0.671,0.502,0.276),t>0.87);
                let recess=cover(border-0.062,spread);
                let bevel=cover(abs(border-0.046)-0.018,spread);
                let sill_line=0.541-glass_area.y;
                let shade=cover(abs(uv.y-sill_line+0.068)-0.042,step_uv.y);
                let sill_stone=cover(abs(uv.y-sill_line+0.024)-0.031,step_uv.y);
                let ledge=cover(edge-glass_area.x-0.072,step_uv.x);
                let top_line=0.541+glass_area.y;
                let lintel=cover(abs(uv.y-top_line-0.032)-0.034,step_uv.y);
                let pier_shade=select(0.17*joint,0.274*pier,primary);
                // Reveal a deeper shadow on the underside of the head,
                // bevel the jamb and leave a lip of light on the stool.
                col*=1.-visibility*(pier_shade+(recess-glazed)*0.48+0.255*shade*ledge);
                col=mix(col,dressed,bevel*fine*0.57);
                col=mix(col,dressed,ledge*sill_stone*visibility*0.871);
                let pane=vec2f(centered.x,centered.y-0.041)*window;
                let base=glass_area*window;
                var inner=max(cover(abs(pane.x)-0.029,px.x),cover(abs(pane.y+0.157)-0.031,px.y));
                if double_light {
                    let side=cover(abs(pane.x)-0.134,px.x);
                    let stile=cover(abs(abs(pane.x)-0.5*base.x-0.062)-0.03,px.x);
                    inner=max(inner,max(side,stile));
                }
                if arched {
                    let fan=vec2f(pane.x,pane.y-base.y+base.x);
                    let head=cover(-fan.y,px.y);
                    let spoke=atan2(max(fan.y,0.),select(fan.x,0.001,abs(fan.x)<0.001))*0.31831;
                    let size=max(px.x,px.y);
                    let arcwidth=min(1.,size/(0.01+3.14159*length(fan)));
                    let grille=strips(spoke,0.2,0.023,arcwidth);
                    let muntin=cover(abs(fan.y)-0.042,px.y);
                    inner=max(muntin,mix(inner,grille,head));
                    let trim=cover(abs(length(fan)-base.x-0.118)-0.093,size);
                    let key=cover(abs(fan.x)-0.103,px.x);
                    let joint=strips(spoke,0.091,0.008,arcwidth);
                    let stone=mix(arch_col*(1.-joint*0.376),dressed*1.13,key);
                    col=mix(col,stone,head*trim*visibility);
                } else {
                    let lintel_col=mix(i.tint.rgb,dressed,select(0.49,0.923,stringer || t>0.531));
                    col=mix(col,lintel_col,lintel*ledge*visibility);
                    inner=max(inner,cover(abs(pane.y-base.y+0.373)-0.031,px.y));
                }
                let sash=select(deeper,frame_col,t>0.474);
                col=mix(col,sash,glazed*inner*visibility*0.84);
                emit*=1.-glazed*inner*visibility;
                frame=mix(dressed,i.tint.rgb,0.213);
                mask=select(0.098,0.73,stringer)*floor_edge;
                col*=1.-visibility*0.31*floor_edge*step(0.5,uv.y);
            } else if family==3. {
                // Timber sun screens frame each group of recessed loggias.
                // Across a group the same slab carries the railing and
                // the occasional planted sill. No room ages independently
                // of the bay above it.
                frame=mix(vec3f(0.388,0.203,0.091),vec3f(0.789,0.507,0.284),t);
                mask=select(joint*0.31,pier*0.93,primary);
                let spacing=select(2.,3.,t<0.46);
                let terrace=(cell.y%spacing==0.) && !shop && !drum;
                let porcelain=mix(i.tint.rgb,vec3f(0.96,0.91,0.79),0.788);
                col=mix(col,porcelain,floor_edge*visibility*select(0.32,0.85,stringer));
                col*=1.-0.35*smoothstep(0.74,1.,uv.y)*visibility;
                if terrace {
                    let finish=hash2(vec2f(floor(room_x/group),cell.y+t*43.51));
                    let rail=cover(abs(uv.y-0.372)-0.018,step_uv.y);
                    let post=strips(xy.x,window.x/3.,0.058,px.x);
                    let baluster=cover(abs(uv.y-0.221)-0.163,step_uv.y);
                    let frost=mix(vec3f(0.15,0.263,0.306),vec3f(0.469,0.577,0.571),t);
                    col=mix(col,frost,0.538*baluster*visibility);
                    col=mix(col,porcelain,max(post*baluster,rail)*visibility);
                    emit*=(1.-0.573*baluster*visibility);
                    if finish>0.592 {
                        let urn=cover(abs(uv.y-0.196)-0.058,step_uv.y);
                        let canopy=0.341+0.213*noise.b+0.088*noise.g;
                        let plant=cover(uv.y-canopy,step_uv.y)*cover(0.216-uv.y,step_uv.y);
                        let inset=cover(edge-0.356,step_uv.x);
                        let garden=mix(vec3f(0.165,0.244,0.095),vec3f(0.467,0.571,0.289),noise.r);
                        let bed=max(urn,plant)*inset*visibility;
                        col=mix(col,mix(frame,garden*(0.64+0.52*noise.g),plant),bed);
                        emit*=1.-bed;
                    }
                }
            } else if landing {
                // Switchback flights behind a continuous stair light.
                // Landings align with the slabs, with no flats, blinds
                // or independent office lights in the service enclosure.
                let horizontal=vec3f(n.z,0.,-n.x);
                let behind=xy-vec2f(dot(view_dir,horizontal),view_dir.y)*(0.72/max(dot(view_dir,n),0.25));
                let run=saturate((behind.x/length_along-0.12)*1.32);
                let level=fract(behind.y/storey);
                let flight=select(0.,run*0.5,front);
                let waist=abs(abs(level-0.5)-flight);
                let rail=abs(abs(fract(level-0.275)-0.5)-flight);
                let slab=1.-smoothstep(0.027,0.042+antialias,waist);
                let handrail=1.-smoothstep(0.004,0.013+antialias,rail);
                let stairs=1.-(0.41*slab+0.21*handrail)*fine;
                let light=vec3f(0.86,0.715,0.51)*(0.105+0.085*floor_active);
                col*=mix(1.,stairs,glazed);
                emit=mix(emit,light*(1.-brightness())*glazed*stairs,visibility);
                frame=vec3f(0.139,0.19,0.216);
                mask=select(max(joint,floor_edge),1.,length_along<0.7);
            } else if plant {
                let grille=0.33+0.19*fract(xy.y*5.7)*fine;
                col*=mix(1.,mix(grille,0.84,glazed),visibility);
                emit*=1.-0.82*visibility;
                frame=vec3f(0.42,0.46,0.48);
                mask=max(joint,floor_edge);
            } else {
                let vertical=t>0.41 && !drum;
                let fins=select(0.22*joint,pier,primary);
                let band=select(0.37,0.94,stringer)*floor_edge;
                if t>=0.29 && t<0.52 && !drum {
                    // Bronze surrounds every two or three bays.
                    frame=mix(i.tint.rgb,vec3f(0.78,0.59,0.389),0.68);
                    mask=max(band*0.86,fins*0.81);
                } else {
                    frame=select(vec3f(0.24,0.29,0.33),vec3f(0.83,0.87,0.87),vertical);
                    mask=select(band,fins,vertical);
                }
                let gasket=select(joint,floor_edge,vertical);
                col*=1.-gasket*0.39*visibility;
                let transom=1.-smoothstep(0.007,0.022+antialias,abs(uv.y-0.716));
                col*=1.-0.44*transom*fine*glazed;
            }
            // Shading tracks each suite, including the room lights behind
            // the fabric. Roofs and the shop display stay unobstructed.
            // Pull the blind to one of four stops. A shared floor hue
            // keeps adjoining offices coherent. Individual bays vary
            // their curtains, including how far they admit daylight.
            let occupied=0.54*rand2+0.356*suite+0.104*floor_active;
            let drop=clamp(floor((occupied-0.498)*10.5),0.,4.)*0.178;
            let closed=0.54+glass_area.y-drop;
            let blind=select(0.,cover(closed-uv.y,step_uv.y),
                drop>0. && !shop && !landing && !plant);
            let textile=mix(vec3f(0.63,0.573,0.46),vec3f(0.684,0.773,0.861),floor_active);
            let stop=cover(abs(uv.y-closed)-0.018,step_uv.y);
            let hem=glazed*blind*(1.-smoothstep(0.13,0.43,spread));
            let fabric=textile*(0.79+rand*0.228-0.28*stop);
            col=mix(col,fabric,hem*select(0.594,0.36,tower));
            col=mix(col,frame,mask*visibility);
            emit*=(1.-mask*visibility)*(1.-0.791*hem);
        }
        if visibility<1. {
            // Integrate the actual aperture in both directions. Preserve
            // the view of the sky, depth of the frame and occupied share
            // even when a pixel covers multiple rooms.
            let midpoint=vec2f(0.5,select(0.541,0.711,works));
            let opening=xy-midpoint*window;
            let dims=window*glass_area*2.;
            let panes=strips(opening.x,window.x,dims.x,px.x)*strips(opening.y,window.y,dims.y,px.y);
            let joint=strips(xy.y,window.y,0.207,px.y);
            let spandrel=select(i.tint.rgb,mix(i.tint.rgb,vec3f(0.211,0.269,0.291),0.46),tower);
            let mean_wall=spandrel*(0.86+0.19*noise.g-0.22*joint);
            let average=mix(mean_wall,glass,panes);
            col=mix(average,col,visibility);
            metal=mix(0.175*panes,metal,visibility);
            rough=mix(0.775-0.36*panes,rough,visibility);
            var distant=vec3f(0.);
            if gloom>0. {
                let suites=lit_elevation(tile+vec2f(room_x-cell.x,0.),step_uv,t,schedule);
                let lobby=cover(xy.y-window.y,px.y)*select(0.,1.,shop);
                let shops=vec3f(1.,0.688,0.357)*mix(0.145,1.22,schedule.evening);
                let lamps=mix(suites,shops,lobby)*select(0.91,0.848,schedule.business);
                distant=lamps*gloom*panes;
            }
            emit=mix(distant,emit,visibility);
        }
        if length_along>3.25 && i.size.y>2.28 && !landing {
            let detail=elevation(col,i,xy,extent,count,px,family,t,works,drum);
            col=detail.tint;
            emit=emit*detail.shade+detail.lamps;
        }
    } else {
        col=coping(mix(col,vec3f(0.47,0.46,0.44),0.63),i,noise,footprint.xz);
    }
    return finish_object(address,n,col,rough,metal,ao,emit,0.,noise,dist);
}

// The entrance owns its whole bay, including the shaded reveals. No
// glazing, curtain, shutters or light from a generic window is drawn
// behind it. At long range the same leaf and frame fit the plain shell.
struct EntryFinish { rgb:vec3f, glass:f32, lamps:vec3f }
fn block_entrance(i:Out,n:vec3f,base:vec3f,cut:vec4f,px:vec2f,dist:f32)->EntryFinish {
    let staff=(i.tag>>25u)==2u;
    let rear=i.face.z>0. || staff;
    let x=i.local.x-cut.x;
    let y=i.local.y;
    let side=abs(x)-cut.y;
    let head=y-cut.z;
    let open=cover(side,px.x)*cover(head,px.y);
    let casing=cover(side-0.15,px.x)*cover(head-0.143,px.y);
    let trim=select(vec3f(0.805,0.763,0.672),vec3f(0.52,0.548,0.54),rear);
    if abs(i.face.z)>1.5 {return EntryFinish(trim*0.467,0.,vec3f(0.));}
    let wall=mix(base,trim,casing);
    if open<0.002 {return EntryFinish(wall,0.,vec3f(0.));}
    let jamb=cover(-side-0.086,px.x);
    let frame_col=mix(vec3f(0.163,0.188,0.194),vec3f(0.439,0.383,0.305),fract(i.tint.a*3.75));
    let m=vec3f(0.871,0.836,0.703);
    if rear {
        // A louvred leaf with a small wired light, sill and lever.
        let inside=cover(side+0.069,px.x)*cover(head+0.078,px.y);
        let vent=cover(abs(x)-0.43,px.x)*cover(abs(y-0.425)-0.188,px.y);
        let rib=strips(y,0.073,0.035,px.y);
        let sight=cover(abs(x)-0.218,px.x)*cover(abs(y-1.815)-0.284,px.y);
        let plate=cover(abs(x-0.554)-0.054,px.x)*cover(abs(y-1.15)-0.168,px.y);
        let lever=cover(abs(x-0.473)-0.104,px.x)*cover(abs(y-1.16)-0.027,px.y);
        let enamel=mix(vec3f(0.173,0.416,0.463),vec3f(0.71,0.357,0.168),smoothstep(0.32,0.68,fract(i.tint.a*5.)));
        let paint=select(vec3f(0.41,0.46,0.47),enamel,staff);
        let leaf=mix(frame_col*0.54,paint,inside)*(1.-vent*(0.28+rib*0.47));
        let wire=max(strips(x+y,0.078,0.009,px.x+px.y),strips(x-y,0.078,0.009,px.x+px.y));
        let window=vec3f(0.115,0.178,0.222)+0.134*wire;
        let bezel=cover(abs(x)-0.248,px.x)*cover(abs(y-1.815)-0.314,px.y);
        let tint=mix(mix(mix(leaf,m,bezel*0.62),window,sight),m,max(plate*0.54,lever));
        let glow=vec3f(0.276,0.196,0.138)*(1.-brightness())*sight;
        return EntryFinish(mix(wall,tint,open),sight*open,glow*open);
    }
    // The paired leaves and the fixed sides of the doorway share the
    // recessed opening, but only the leaves carry a lock and a kick plate.
    let kind=hall_kind(i.size.w);
    let seed=fract(abs(i.tint.a));
    let flat=kind==0u;
    let shop=kind==1u;
    let civic=kind==3u;
    let shaft=abs(x-cut.w);
    let door=cover(shaft-0.888,px.x)*cover(y-2.432,px.y);
    let low=cover(y-2.434,px.y);
    let stroke=select(select(0.047,0.029,shop),0.084,flat);
    let upright=min(shaft,abs(shaft-0.888));
    let post=cover(upright-stroke,px.x)*low;
    let sill=cover(y-select(0.163,0.278,flat),px.y);
    let rail=max(cover(abs(y-2.428)-select(0.063,0.101,shop),px.y),cover(-head-0.087,px.y));
    let horizontal_bar=civic || shop;
    let handle_x=select(select(0.166,0.079,flat),0.438,horizontal_bar);
    let handle_y=select(1.18,1.046,horizontal_bar);
    let stem=abs(shaft-handle_x);
    let reach=abs(y-handle_y);
    let half=select(vec2f(0.022,0.398),vec2f(0.347,0.038),horizontal_bar);
    let grip=cover(stem-half.x,px.x)*cover(reach-half.y,px.y);
    let screws=select(vec2f(stem,abs(reach-0.325)),vec2f(abs(stem-0.297),reach),horizontal_bar);
    let foot=cover(length(screws)-0.049,max(px.x,px.y));
    let plate=door*cover(y-0.214,px.y);
    var pane=1.-max(max(sill,max(post,jamb)),max(rail,max(grip,foot)));
    let oak=mix(vec3f(0.633,0.354,0.176),vec3f(0.394,0.197,0.138),seed);
    let walnut=select(oak,vec3f(0.185,0.376,0.346),seed>0.71);
    let enamel=select(vec3f(0.146,0.391,0.408),vec3f(0.173,0.327,0.566),i.size.w==3.01);
    let bronze=select(vec3f(0.789,0.828,0.831),vec3f(0.937,0.718,0.365),flat || (kind==2u && seed>0.68));
    var frame_paint=select(select(frame_col,walnut,flat),enamel,civic);
    frame_paint*=1.+0.32*cover(abs(upright-stroke+0.013)-0.007,px.x)*low;
    if flat {
        // Stained hardwood. Opaque raised panels below the glass,
        // individual lights above and a separate glazed sidelight.
        let panel_x=abs(shaft-0.444);
        let field=cover(panel_x-0.402,px.x)*cover(y-0.95,px.y)*door;
        let cutout=cover(panel_x-0.313,px.x)*cover(abs(y-0.584)-0.265,px.y);
        let moulding=cover(panel_x-0.26,px.x)*cover(abs(y-0.584)-0.213,px.y);
        let face=walnut*(1.-0.43*cutout+0.54*moulding+0.072*strips(shaft,0.049,0.015,px.x));
        frame_paint=mix(frame_paint,face,field);
        let light=cover(panel_x-0.319,px.x)*cover(abs(y-1.631)-0.625,px.y);
        let bars=max(cover(panel_x-0.016,px.x),cover(abs(y-1.646)-0.017,px.y));
        let fixed=strips(y-0.111,0.583,0.031,px.y);
        pane*=mix(1.-fixed,light*(1.-bars),door);
    }
    let roundness=select(stem/half.x,reach/half.y,horizontal_bar);
    let hardware=bronze*mix(0.63,1.23-0.52*saturate(roundness),grip);
    let casing_col=mix(frame_paint,hardware,max(plate,max(grip,foot)));
    pane*=1.-plate;
    let view=normalize(frame.eye_time.xyz-i.world);
    let fresnel=1.-saturate(dot(view,n));
    let reflect_dir=reflect(-view,n);
    var reflected=glass_reflection(reflect_dir);
    var inside=vec3f(0.196,0.211,0.217);
    if dist<210. && pane>0. {
        let horizontal=normalize(vec3f(n.z,0.,-n.x));
        let ray=vec3f(dot(view,horizontal),-view.y,max(dot(view,n),0.0001));
        let span=vec2f(2.*cut.y,cut.z);
        let room=entrance_hall(i.size.w,kind,vec2f(x+cut.y,y),ray,span,px,seed);
        inside=mix(inside,room,1.-smoothstep(85.,210.,dist));
        let across=across_street(i.world,reflect_dir,px,dist);
        reflected=mix(reflected,across.rgb,across.a*0.78);
    }
    let band=abs(y-1.46);
    let opal=cover(band-0.071,px.y)+cover(abs(band-0.132)-0.009,px.y);
    let dots=cover(band-0.031,px.y)*strips(x,0.183,0.062,px.x);
    let frost=select(select(0.298*opal,0.786*dots,shop),0.,flat);
    let glass=mix(inside*vec3f(0.934,0.981,1.),reflected,0.282+fresnel*0.521);
    let film=select(vec3f(0.885,0.941,0.916),vec3f(0.714,0.918,0.993),civic);
    let colour=mix(casing_col,mix(glass,film,frost),pane);
    let clerestory=cover(2.51-y,px.y)*cover(0.851-shaft,px.x);
    let inner_light=vec3f(0.973,0.799,0.565)*(0.049+0.132*clerestory);
    let temperature=select(vec3f(1.,0.717,0.439),vec3f(0.796,0.905,1.),civic || kind==2u);
    let glow=(1.-brightness())*temperature*(0.017+inside*inside*2.13)
        +inside*inner_light*smoothstep(0.16,0.58,brightness());
    return EntryFinish(mix(wall,colour,open),pane*open,glow*pane*open);
}

fn house_door(i:Out,n:vec3f,base:vec3f,door:Door,px:vec2f,dist:f32)->EntryFinish {
    let q=vec2f(i.local.x-door.mid,i.local.y);
    let rear=i.face.z>0.;
    let reveal=abs(i.face.z)>1.5;
    let half=door.half;
    let x=abs(q.x);
    let y=q.y;
    let t=i.tint.w;
    let edge=x-half;
    let head=y-2.74;
    let fine=1.-smoothstep(0.054,0.244,max(px.x,px.y));
    let cream=mix(vec3f(0.944,0.923,0.835),vec3f(0.83,0.807,0.756),t);
    let frame_col=select(cream,vec3f(0.176,0.203,0.22),t>0.817);
    if reveal {return EntryFinish(frame_col*0.6,0.,vec3f(0.));}
    let side=cover(edge,px.x);
    let opening=side*cover(head,px.y);
    let casing=cover(edge-0.123,px.x)*cover(head-0.117,px.y);
    let rebate=cover(edge-0.179,px.x)*cover(head-0.141,px.y)-casing;
    let lintel=cover(abs(head-0.139)-0.068,px.y)*cover(edge-0.19,px.x);
    let trim=cover(abs(head-0.207)-0.032,px.y)*cover(edge-0.226,px.x);
    var wall=base*(1.-rebate*0.38);
    wall=mix(wall,cream,max(casing,lintel));
    wall=mix(wall,frame_col,trim);
    if opening<0.001 {return EntryFinish(wall,0.,vec3f(0.));}
    let view=normalize(frame.eye_time.xyz-i.world);
    let normal=clamp(dot(view,n),0.,1.);
    let reflected=glass_reflection(reflect(-view,n));
    let emissive=1.-brightness();
    var glow=vec3f(0.);
    var pane=0.;
    var door_col=frame_col;
    if rear {
        let french=door.style==2u || (door.style==0u && t>0.56);
        let folding=door.style==3u;
        let joint=select(x,abs(x-half/3.),folding);
        let upright=cover(0.042-joint,px.x)*cover(edge+0.081,px.x);
        let foot=select(0.28,0.686,french);
        let glazed=upright*cover(y-2.639,px.y)*cover(foot-y,px.y);
        let grip=select(0.123,half/3.+0.113,folding);
        let handle=cover(abs(q.x-grip)-0.027,px.x)*cover(abs(y-1.213)-0.188,px.y);
        let horizontal=strips(y-foot,(2.639-foot)/3.,0.036,px.y);
        let bar=cover(abs(x-0.5*half)-0.016,px.x);
        let split=select(0.,max(bar,horizontal),french);
        pane=glazed*(1.-max(split,handle));
        var inside=vec3f(0.201,0.184,0.142);
        if dist<245. {
            let along=normalize(vec3f(n.z,0.,-n.x));
            let ray=vec3f(-dot(view,along),-view.y,max(normal,0.0001));
            let span=vec2f(half*2.,2.74);
            let room=interior(vec2f(q.x+half,y)/span,ray,span,t,fract(t*13.1)*0.61,false,5u,max(px.x/span.x,px.y/span.y));
            inside=mix(room.rgb*0.75+room.a*0.24,inside,smoothstep(96.,245.,dist));
        }
        let glass=mix(inside*vec3f(0.838,0.931,1.),reflected,0.352+0.416*(1.-normal));
        let track=cover(y-0.215,px.y);
        let standard=select(frame_col,mix(cream,vec3f(0.507,0.441,0.329),0.194),french);
        let jamb=select(standard,vec3f(0.217,0.234,0.251),folding);
        let bottom=cover(abs(x-half*0.5)-half*0.359,px.x)*cover(abs(y-0.45)-0.144,px.y);
        let moulding=cover(abs(x-half*0.5)-half*0.299,px.x)*cover(abs(y-0.45)-0.101,px.y);
        let recessed=select(1.,1.-0.41*bottom+0.247*moulding,french);
        door_col=mix(mix(jamb*recessed,vec3f(0.36,0.38,0.389),track),glass,pane);
        door_col=mix(door_col,vec3f(0.727,0.554,0.303),handle);
        glow=vec3f(0.368,0.203,0.082)*emissive*(inside+0.19)*pane;
    } else {
        let solid=door.style==1u;
        let tall=door.style==2u || (door.style==0u && t<0.3);
        let arch=door.style==3u || (door.style==0u && t>0.66);
        let boarded=door.style==4u;
        let modern=door.style==5u;
        let red=vec3f(0.56,0.154,0.101);
        let spruce=vec3f(0.115,0.273,0.221);
        let blue=vec3f(0.134,0.216,0.308);
        let cedar=vec3f(0.503,0.288,0.172);
        var paint=select(select(red,spruce,t>0.239),select(blue,cedar,t>0.774),t>0.487);
        if boarded {paint=mix(cedar,paint,0.35);}
        if modern {paint=mix(vec3f(0.198,0.225,0.233),cedar,select(0.17,1.,t>0.5));}
        let field=cover(x-0.552,px.x)*cover(y-2.554,px.y)*cover(0.284-y,px.y);
        let a=select(1.849,2.129,tall);
        let b=select(0.394,0.212,tall);
        let lower=select(0.874,1.064,tall);
        let f=select(0.347,0.626,tall);
        let brass=vec3f(0.931,0.746,0.336);
        let radius=max(px.x,px.y);
        // Keep all the ironwork on one stile when the plan is mirrored.
        let u=select(q.x,-q.x,(i.tag&8388608u)!=0u);
        let brass_at=vec2f(u-0.451,y-1.268);
        let knob=cover(length(brass_at)-0.065,radius);
        let keyplate=cover(abs(brass_at.x)-0.039,px.x)*cover(abs(brass_at.y+0.055)-0.124,px.y);
        // Place the mail slot on a solid rail, above the long panels.
        let mail=select(1.359,1.783,tall);
        let letter=cover(x-0.184,px.x)*cover(abs(y-mail)-0.044,px.y);
        let slot=cover(x-0.143,px.x)*cover(abs(y-mail+0.012)-0.016,px.y);
        let grain_axis=select(u,y,modern);
        let oak=sin(0.22*y+grain_axis*109.+sin(grain_axis*63.+u*1.07));
        let grain=(0.024*oak+0.022*sin(grain_axis*235.+y))*(1.-smoothstep(0.009,0.045,radius));
        var panel=paint*(1.+grain*select(1.,2.75,modern || boarded));
        let pin=exp(-1650.*dot(brass_at-0.021,brass_at-0.021));
        let polish=0.69+0.34*(brass_at.y/0.065)+0.69*pin;
        let metal=brass*mix(0.84-0.67*slot,clamp(polish,0.4,1.71),knob);
        let nickel=vec3f(0.754,0.773,0.782);
        var clear=0.;
        var rim=0.;
        if modern {
            // Flush horizontal boards, a vertical strip of etched glass
            // beside the pull, and a metal kick plate over the bottom rail.
            let seam=strips(y-0.284,0.3783,0.011,px.y);
            let lip=strips(y-0.299,0.3783,0.013,px.y);
            panel*=1.+fine*(0.169*lip-0.66*seam);
            let gap=max(abs(u-0.194)-0.091,abs(y-1.483)-0.862);
            clear=cover(gap,radius);
            rim=cover(gap-0.026,radius);
            let pull=cover(abs(u-0.403)-0.023,px.x)*cover(abs(y-1.395)-0.477,px.y);
            let shade=cover(abs(u-0.367)-0.029,px.x)*cover(abs(y-1.34)-0.484,px.y);
            let plate=cover(y-0.42,px.y);
            panel=mix(panel*(1.-0.52*shade*fine),nickel*0.747,plate);
            panel=mix(panel,nickel*(0.57+0.62*cover(0.406-u,px.x)),pull);
        } else if boarded {
            // Mortised planks and iron strap hinges. A single small
            // diamond light has its own timber bead.
            let seam=strips(u+0.552,0.184,0.012,px.x);
            let lip=strips(u+0.539,0.184,0.011,px.x);
            panel*=1.+fine*(0.217*lip-0.56*seam);
            let gap=0.7071*(x+abs(y-1.996)-0.238);
            clear=cover(gap,radius);
            rim=cover(gap-0.033,radius);
            let hinge_y=abs(abs(y-1.426)-0.765);
            let band=cover(u+0.214,px.x)*cover(hinge_y-0.043,px.y);
            let boss=cover(length(vec2f(u+0.214,hinge_y))-0.062,radius);
            let iron=vec3f(0.097,0.088,0.079);
            panel=mix(panel,iron,max(band,boss));
            panel=mix(panel,iron*(1.+0.37*pin),max(knob,keyplate));
        } else {
            // Paired raised fields. A panelled leaf has an unbroken oak
            // face with six panels and a knocker in the top centre stile.
            let middle=solid && y>1.402 && y<2.102;
            let upper=solid && y>=2.102;
            let center=select(select(lower,1.783,middle),2.302,upper);
            let span=select(select(f,0.281,middle),0.131,upper);
            let inset=cover(abs(x-0.237)-0.173,px.x)*cover(abs(y-center)-span,px.y);
            let inner=cover(abs(x-0.237)-0.116,px.x)*cover(abs(y-center)-span+0.057,px.y);
            let bevel=cover(abs(x-0.248)-0.15,px.x)*cover(abs(y-center+0.016)-span+0.027,px.y);
            panel*=1.+0.172*inner+(0.638*bevel-0.473)*(inset-inner)*fine;
            panel=mix(panel,metal,max(max(knob,keyplate),letter));
            if solid {
                let ring=cover(abs(length(vec2f(u*1.21,y-1.851))-0.082)-0.016,radius);
                let stud=cover(length(vec2f(u,y-1.941))-0.046,radius);
                panel=mix(panel,brass*0.87,max(ring,stud));
            } else {
                let arch_y=y-a-0.174;
                let head_radius=length(vec2f(x,arch_y*1.73));
                let side_gap=x-0.395;
                let top_gap=select(y-a-b,select(side_gap,head_radius-0.395,arch_y>0.),arch);
                let edge_gap=max(max(top_gap,side_gap),a-b-y);
                rim=cover(edge_gap-0.036,radius);
                let muntin=select(x,abs(x-0.13),tall);
                let crossbar=select(cover(abs(y-a)-0.021,px.y),0.,tall);
                let lattice=max(cover(muntin-0.019,px.x),crossbar);
                let light=cover(edge_gap,radius);
                clear=light*(1.-lattice);
                rim-=light*lattice;
                if tall {
                    let shelf=cover(abs(y-1.866)-0.027,px.y)*cover(x-0.473,px.x);
                    let tooth=cover(abs(y-1.823)-0.024,px.y)*cover(x-0.402,px.x)*strips(u,0.18,0.066,px.x);
                    panel*=1.+0.45*shelf-0.38*tooth;
                }
            }
        }
        pane=clear*field;
        let highlight=vec3f(0.171,0.216,0.271)*saturate((y-a)*0.72+0.46);
        let curtain=mix(vec3f(0.074,0.12,0.159)+highlight,reflected,0.35);
        panel*=1.-0.57*(rim-clear);
        panel=mix(panel,select(curtain,curtain*0.49+0.309,modern),clear);
        door_col=mix(frame_col,panel,field);
        glow=vec3f(0.778,0.422,0.135)*emissive*pane;
        let reach=saturate(1.-length(vec2f(x*0.57,(y-2.74)*0.34)));
        glow+=emissive*vec3f(1.,0.615,0.334)*(0.043*reach*reach+0.164*door_col*reach);
    }
    let shadow=1.-0.353*(1.-cover(edge+0.076,px.x)*cover(head+0.147,px.y));
    return EntryFinish(mix(wall,door_col*shadow,opening),pane*opening,glow*opening);
}

fn cladding(base:vec3f,wall:vec3f,xy:vec2f,extent:vec2f,px:vec2f,
            bone:vec3f,t:f32,siding:bool)->vec3f {
    let depth=min(xy.x,extent.x-xy.x);
    let top=extent.y-xy.y;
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
    return col;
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
    var col=cladding(base,wall,xy,extent,px,bone,t,siding);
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

// Red is the power circuit. Green stores the land use and occupied share
// from render/night.rs. These are statistical shifts. A suite has a fixed
// place in the order the lights go out, at any zoom or frame rate.
struct Shift {
    share:f32,
    evening:f32,
    business:bool,
    lamp:vec3f,
    draw:f32,
}

fn working_hours(tag:u32,seed:f32)->Shift {
    // Civic buildings keep a night crew.
    var usage=5u;
    var filled=1.;
    if tag>0u && tag<131072u && frame.params.y<0.5 {
        let lot=tag-1u;
        let code=u32(round(textureLoad(district_light,vec2u(lot%160u,160u+lot/160u),0).g*255.));
        usage=code>>5u;
        filled=f32(code&31u)/31.;
    }
    // Extend the hour past midnight. The offset belongs to an address,
    // so an entire block needn't shut down together at closing time.
    // Seeds survive a demolition that renumbers the plots.
    let location=hash2(vec2f(157.,floor(seed*1901.)));
    let h=select(frame.sun.w,frame.sun.w+24.,frame.sun.w<12.)+1.83*(location-0.5);
    let evening=1.-smoothstep(21.1,24.96,h);
    let morning=smoothstep(28.3,31.05,h);
    let offices=1.-smoothstep(17.6,22.46,h);
    var rate=0.147+0.309*offices+0.58*morning;
    switch usage {
        case 0u: { rate=0.042+0.493*evening+0.37*morning; }
        case 1u: { rate=0.084+0.383*evening+0.21*morning; }
        case 2u: { rate=0.196+location*0.289+0.088*evening+0.18*morning; }
        case 3u: { rate=0.026+0.229*evening+0.56*morning; }
        case 4u: { rate=0.065+0.57*offices+0.53*morning; }
        default: {}
    }
    let business=usage!=0u && usage!=3u;
    let tint=hash2(vec2f(57.,floor(seed*661.)));
    let warm=mix(vec3f(1.,0.414,0.131),vec3f(1.,0.865,0.704),tint);
    let cool=mix(vec3f(1.,0.831,0.61),vec3f(0.494,0.794,1.),tint);
    let draw=mix(0.59,1.29,hash2(vec2f(floor(seed*473.),70.)));
    return Shift(rate*filled,evening,business,select(warm,cool,business),draw);
}

fn suite_light(suite:f32,storey:f32,pane:f32,bias:f32,shift:Shift)->vec3f {
    let floor_weight=select(0.206,0.419,shift.business);
    let demand=mix(suite,storey,floor_weight)+0.192*(pane-0.5)+bias;
    let threshold=0.847-0.681*shift.share;
    let on=smoothstep(threshold-0.079,threshold+0.079,demand);
    // Desk lamps and curtains vary in temperature within one address.
    let variation=mix(vec3f(1.02,0.62,0.39),vec3f(0.713,0.915,1.05),fract(suite*3.671+storey));
    let hue=mix(shift.lamp,variation,select(0.534,0.328,shift.business));
    let strength=0.24+0.64*fract(suite*3.33+0.37*storey)+0.31*storey;
    return hue*(strength*on*shift.draw);
}

fn lit_suite(id:vec2f,seed:f32,shift:Shift)->vec3f {
    let suite=hash2(vec2f(id.x,id.y+seed*37.));
    let storey=hash2(vec2f(seed*46.,id.y));
    return suite_light(suite,storey,0.5,0.,shift);
}

// Integrate adjacent groups of windows before they become subpixel.
fn lit_elevation(tile:vec2f,pixel:vec2f,t:f32,shift:Shift)->vec3f {
    let groups=vec2f(2.,1.);
    let pos=tile/groups;
    let span=pixel/groups;
    let corner=floor(pos+0.5);
    let part=saturate(vec2f(0.5)+(pos-corner)/max(span,vec2f(0.01)));
    let resolved=1.-smoothstep(0.75,2.1,max(span.x,span.y));
    var lamps=shift.lamp*(shift.share*shift.draw*0.719);
    if resolved>0. {
        let a=lit_suite(corner-vec2f(1.),t,shift);
        let b=lit_suite(corner-vec2f(0.,1.),t,shift);
        let c=lit_suite(corner-vec2f(1.,0.),t,shift);
        let d=lit_suite(corner,t,shift);
        let suites=mix(mix(a,b,part.x),mix(c,d,part.x),part.y);
        lamps=mix(lamps,suites,resolved);
    }
    return lamps;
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
        // Resolve the whole width of the shaft even as it approaches
        // one sample. The soft reconstruction footprint keeps both
        // edges of the rail in view at grazing angles.
        let unresolved=smoothstep(0.22,0.86,px.x);
        let band_px=px.x*(1.+0.56*unresolved);
        let flutes=strips(xy.x,column,0.68,band_px);
        let recess=strips(xy.x-0.63,column,0.65,band_px);
        let penthouse=cover(drop-bay.y*1.07,px.y);
        if family==1. {
            // Vertical ranks of paired windows above a deeply recessed
            // plinth. Stone arches and dentils pick out the taller storeys.
            let dark_brick=dot(i.tint.rgb,vec3f(0.36,0.58,0.06))<0.51;
            let lintel=select(stone,vec3f(0.969,0.941,0.833),!dark_brick);
            let cut=mix(lintel,i.tint.rgb,select(0.196,0.45,dark_brick));
            let vertical=t<0.246 || (t>0.713 && t<0.824);
            trim=mix(cut,bronze,select(0.,0.471,t>0.858));
            let line=bay.y*select(1.,1.87,bays.y>13. && t>0.71);
            let cornice=strips(drop-line-0.16,span.y*2.,0.872,px.y);
            let dentils=strips(xy.x,0.612,0.277,px.x);
            let corbel=cover(abs(drop-line-0.644)-0.249,px.y);
            let cap=cover(abs(drop-line+0.17)-0.076,px.y);
            let edge=mix(corner,flutes,0.296);
            let foot=cover(xy.y-bay.y*select(1.,2.,bays.y>14.),px.y);
            let ribs=max(corner,flutes*select(0.198,0.797,vertical));
            let head=max(max(top,cap),max(cornice,corbel*dentils));
            let reveal_below=cover(abs(drop-line-0.89)-0.452,px.y);
            let casting=0.33*reveal+0.32*reveal_below+0.235*below;
            let iron=select(0.19,0.749,t>0.86 || t<0.11);
            let dark_pier=mix(i.tint.rgb,vec3f(0.159,0.153,0.134),iron);
            relief=max(max(ribs,head),belt*select(0.62,0.18,vertical));
            shadow=casting+select(0.09,0.323,vertical)*recess;
            col*=1.+0.156*penthouse-0.216*foot;
            col=mix(col,dark_pier,edge*0.675);
            if t>0.77 {col=mix(col,sea,penthouse*0.37);}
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
                let edge=abs(xy.x-span.x*offset)-width*0.5;
                let rail=cover(edge-0.34,band_px)-cover(edge+0.34,band_px);
                col=mix(col,select(sea,dark,bronze_work),spine*0.47);
                relief=max(rail,max(corner*0.68,flutes*0.3));
                shadow=spine*0.11+0.21*recess;
            } else {
                col=mix(col,dark,sill*0.67);
                relief=max(strips(xy.y-0.47,step_y,0.46,px.y),0.19*flutes);
                shadow=0.32*below;
            }
            // Triangulated perimeter frame on a few of the glass
            // shafts. Major braces meet at the transfer floors, with a
            // narrow line of shade on the leeward side of each member.
            if !round_tower && t>0.848 && bays.y>7. && span.x>6. {
                let width=span.x/max(1.,round(span.x/12.));
                let slope=width/step_y;
                let dx=px.x+slope*px.y;
                let a=xy.x+xy.y*slope;
                let b=xy.x-xy.y*slope;
                let brace=max(strips(a,width*2.,0.574,dx),strips(b,width*2.,0.574,dx));
                let under=max(strips(a+0.49,width*2.,0.644,dx),strips(b+0.49,width*2.,0.644,dx));
                let iron=select(ice,bronze,t>0.932);
                col=mix(col,dark,under*0.811);
                col=mix(col,iron,brace);
                relief*=1.-0.647*brace;
                shadow*=1.-brace;
                shadow+=0.276*under;
            }
            // Blend the vertical trim with its mean coverage when a
            // whole set of mullions slips between neighbouring samples.
            relief=mix(relief,0.22,select(0.,0.34*unresolved,upright));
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

// A remodel uses explicit windows on an otherwise continuous elevation.
// The panes, locks, fittings and lights belong to the same catalogue as
// the original kit. Each door has a single leaf, even beside a window.
fn remodelled_bay(i:Out,n:vec3f,noise:vec4f,footprint:vec3f,dist:f32)->EntryFinish {
    let k=i.size.w;
    let t=fract(i.tint.w);
    let px=footprint.xy;
    let q=i.local.xy;
    let base=i.tint.rgb*(0.864+0.162*noise.g+0.118*noise.a);
    if k==10.35 {
        let plank=strips(q.y,0.186,0.032,px.y);
        let lip=strips(q.y-0.038,0.186,0.017,px.y);
        let fade=1.-smoothstep(0.045,0.215,px.y);
        let under_eave=cover(i.size.y-q.y-0.216,px.y);
        let streak=textureSampleLevel(grain,linear_repeat,vec2f(i.world.x+i.world.z,i.world.y*0.094)*0.219,material_mip(dist)*0.5);
        let boards=base*(1.-0.211*under_eave+fade*(0.128*lip-0.319*plank)+0.154*(streak.g-0.5));
        return EntryFinish(boards,0.,vec3f(0.));
    }
    if i.face.z> -0.9 {return EntryFinish(base*0.81,0.,vec3f(0.));}
    if k==10.39 {
        let rail=cover(abs(q.y-i.size.y*0.5)-0.061,px.y);
        let inner=cover(abs(q.x)-i.size.x*0.5+0.059,px.x)*
            cover(abs(q.y-i.size.y*0.5)-i.size.y*0.5+0.074,px.y)*(1.-rail);
        let louvers=strips(q.y,0.091,0.044,px.y);
        return EntryFinish(base*(1.18-inner*(0.21+0.448*louvers)),0.,vec3f(0.));
    }
    if k==10.36 {
        let at=q-vec2f(0.,i.size.y*0.5);
        let opening=i.size.xy*0.5-vec2f(0.105,0.109);
        let room=vec2f(floor(i.tint.w),floor(t*64.));
        let die=vec2f(hash2(room+16.1),hash2(room-27.3));
        let look=normalize(frame.eye_time.xyz-i.world);
        let sky=glass_reflection(reflect(-look,n));
        let pane=mix(vec3f(0.101,0.153,0.207),sky,0.25+0.224*(1.-abs(dot(n,look))));
        let frame_finish=joinery(base,base,pane,q+vec2f(i.size.x*0.5,0.),i.size.xy,
            at,opening,i.size.xy,px,die,t,true);
        let glazing=cover(abs(at.x)-opening.x,px.x)*cover(abs(at.y)-opening.y,px.y)*frame_finish.w;
        let lamp=lit_suite(room,t,working_hours(i.tag,t));
        return EntryFinish(frame_finish.rgb,glazing,lamp*glazing*0.891*(1.-brightness()));
    }
    var leaf=i;
    // The selected finish, rather than the side of the house, determines
    // the type of door. Convert its true height to the kit's reveal.
    leaf.face.z=select(-1.,1.,k==10.38);
    leaf.local.y*=2.92/i.size.y;
    let opening=Door(0.,i.size.x*0.5-0.132,0.,select(0u,2u,k==10.38));
    return house_door(leaf,n,base,opening,px,dist);
}
