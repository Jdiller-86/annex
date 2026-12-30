// Annex world materials. Distances in metres, colours authored in display space.
struct Frame {
    vp: mat4x4f,
    inv: mat4x4f,
    light: mat4x4f,
    eye_time: vec4f,
    sun: vec4f,
    params: vec4f,
    camera: vec4f,
    reproject:mat4x4f,
    season:vec4f,  // spring, autumn, winter, settled snow
    weather:vec4f, // cloud depth, rain, falling snow, storm
    air:vec4f,     // low mist, surface wetness, regional cloud offset
    fall:vec4f,    // inverse aspect, vertical pixel pitch, opacity, first snow ID
    lens:vec4f,    // distance scale, planning altitude, focal length, far plane
    raster:vec4f,  // jitter in screen pixels, block range, detail scale
    previous_light:mat4x4f,
    shadow_blend:vec4f,  // previous light extent and contribution
}
@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var heights: texture_2d<f32>;
@group(0) @binding(2) var grain: texture_2d<f32>;
@group(0) @binding(3) var linear_repeat: sampler;
@group(0) @binding(4) var district: texture_2d<f32>;
@group(0) @binding(5) var crowns: texture_2d_array<f32>;
@group(0) @binding(6) var detail_map:texture_2d_array<f32>;
@group(0) @binding(7) var district_light:texture_2d<f32>;
@group(0) @binding(8) var soil_map:texture_2d<f32>;
@group(0) @binding(9) var paving_map:texture_2d<f32>;
@group(0) @binding(10) var earth_map:texture_2d_array<f32>;
@group(0) @binding(11) var erosion_map:texture_2d<f32>;
@group(0) @binding(12) var ground_sampler:sampler;
@group(0) @binding(13) var current_map:texture_2d<f32>;
@group(0) @binding(14) var wave_map:texture_2d_array<f32>;
struct Pier { basis:vec4f, shape:vec4f }
struct Wakes {
    grid: vec4f,
    cells: array<vec4u,256>,
    piers: array<Pier,128>,
}
@group(0) @binding(15) var<uniform> wakes: Wakes;
@group(0) @binding(16) var fronts:texture_2d<u32>;
// Three rows per design. Floor dimensions, street and garden access,
// followed by packed ground floor and upper floor room codes.
@group(0) @binding(17) var<uniform> drawings:array<vec4u,192>;
@group(1) @binding(0) var shade_map: texture_depth_2d;
@group(1) @binding(1) var shade_sampler: sampler_comparison;
@group(1) @binding(2) var moving_map: texture_depth_2d;
@group(1) @binding(3) var previous_shade: texture_depth_2d;

fn street_detail(uv:vec2f,lod:f32)->vec4f {
    return textureSampleLevel(detail_map,linear_repeat,uv,0,lod);
}

struct In {
    @location(0) pos: vec3f,
    @location(1) norm: vec3f,
    @location(2) base: vec4f,
    @location(3) size: vec4f,
    @location(4) tint: vec4f,
    @location(5) lod_end: f32,
    @location(6) tag: u32,
}
struct Out {
    // The wall pre-pass and colour pass rasterise exactly the same positions.
    @invariant @builtin(position) clip: vec4f,
    @location(0) world: vec3f,
    @location(1) normal: vec3f,
    @location(2) tint: vec4f,
    @location(3) local: vec3f,
    @location(4) @interpolate(flat) size: vec4f,
    @location(5) face: vec3f,
    @location(6) @interpolate(flat) lod_end: f32,
    @location(7) @interpolate(flat) tag: u32,
}
struct Sky {
    @builtin(position) clip: vec4f,
    @location(0) dir: vec3f,
}

// Metres through the 49 degree lens that would frame a point equally.
fn view_distance(p:vec3f)->f32 {return distance(p,frame.eye_time.xyz)*frame.lens.x;}

fn rotate(v:vec3f, a:f32)->vec3f {
    let c=cos(a);
    let s=sin(a);
    return vec3f(c*v.x-s*v.z,v.y,v.x*s+v.z*c);
}
// One shared rigid rig, posed from stride distance. The supporting ankle
// moves backwards at sidewalk speed. A two-link solve keeps the knees bent
// forwards as the other shoe clears the pavement.
struct Pose { point:vec3f, axis:vec3f }
fn bend(v:vec2f,cs:vec2f)->vec2f {
    return vec2f(v.x*cs.x-v.y*cs.y,v.y*cs.x+v.x*cs.y);
}
fn walker_detail(tag:u32)->f32 {
    if tag==0u {return 0.;}
    let layers=any(frame.season.xyz>vec3f(0.)) || any(frame.weather.yz>vec2f(0.));
    return select(0.,bitcast<f32>(tag),layers);
}
fn outerwear(style:f32,detail:f32)->f32 {
    let chill=max(frame.weather.z,dot(frame.season.xyz,vec3f(0.34,0.64,1.)));
    let start=0.02+0.34*fract(style*0.431);
    return detail*smoothstep(start,start+0.28,max(chill,frame.weather.y));
}
fn wool_hat(style:f32,detail:f32)->f32 {
    let cold=max(frame.season.z,frame.weather.z);
    return select(0.,detail*smoothstep(0.4,0.96,cold),fract(style*0.247)<0.72);
}
fn umbrella(i:In,grip:vec3f,hand:f32,spread:f32,bone:f32)->Pose {
    // In walker space +X faces the other lane. Keep the compact canopy in
    // metres, even for tall or broad walkers. The palm follows the stride
    // while the shaft angles back to a steadier point above the head.
    let hub=vec3f(0.029/i.size.x,grip.y+0.81,-0.104/i.size.z);
    if bone==17. {
        let slope=(hub-grip)/0.81;
        let arm=vec3f(i.pos.x,0.,i.pos.z)*spread;
        let n=vec3f(i.norm.x,i.norm.y-dot(i.norm.xz,slope.xz),i.norm.z);
        return Pose(grip+slope*i.pos.y+arm,n);
    }
    let arch=0.87+0.26*fract(floor(i.tint.w)*0.283);
    let tilt=vec2f(0.105*hand,0.035+0.13*frame.weather.w);
    let brim=vec3f(i.pos.x,i.pos.y*arch+dot(tilt,i.pos.xz),i.pos.z);
    let n=vec3f(i.norm.x*arch,i.norm.y,i.norm.z*arch)-vec3f(tilt.x,0.,tilt.y)*i.norm.y;
    return Pose(hub+brim*spread/i.size.xyz,n*i.size.xyz);
}

// The two openings are cut into every detached shell. A ground floor
// bay can carry either a door or a window. Narrow and reflected designs
// use exactly the same snap as House::entry and Design::entrance.
struct Door {
    mid:f32,
    half:f32,
    column:f32,
    style:u32,
}
fn doorway(width:f32,count:f32,tag:u32,back:bool)->Door {
    let sheet=(tag>>17u)&255u;
    let data=drawings[3u*(sheet&63u)];
    let fitting=select(data.z,data.w,back);
    let mark=fitting&255u;
    let first=select(0u,(u32(count)+1u)/2u,!back && (sheet&128u)!=0u);
    let idx=min(u32(count)-1u,max(first,(2u*mark+1u)*u32(count)/(data.x*2u)));
    let column=select(f32(idx),count-f32(idx)-1.,(sheet&64u)!=0u);
    let span=width/count;
    let half=select(0.615,min(1.175,0.421*span),back);
    return Door((column+0.5-count*0.5)*span,half,column,fitting>>8u);
}

// The public lobby fits the walk and canopy at the centre of the frontage.
// The pair of leaves moves within that opening towards the drawn E bay.
// G is a narrower, independent service door on the back wall.
fn block_door(width:f32,height:f32,tag:u32,back:bool)->vec4f {
    let sheet=(tag>>17u)&255u;
    let data=drawings[3u*(sheet&63u)];
    let mark=select(data.z,data.w,back);
    let along=((f32(mark)+0.5)/f32(data.x)-0.5)*select(1.,-1.,(sheet&64u)!=0u);
    let mid=select(0.,clamp(along,-0.29,0.29)*width,back);
    let half=min(0.428*width,select(1.73,0.775,back));
    let head=min(height-0.115,select(2.94,2.56,back));
    let offset=clamp(along*width,-0.58,0.58);
    return vec4f(mid,half,head,offset);
}
fn public_lobby(k:f32)->bool {
    return k==3.81 || k==3.01 || k==3.41;
}
fn lobby_cut()->vec4f {
    return vec4f(0.,1.73,2.94,0.);
}
// A works door follows the marked fraction of the wall. It has the same
// reveal in the near mesh as a rear service door on a shop.
fn staff_cut(width:f32,tag:u32)->vec4f {
    return vec4f((f32((tag>>17u)&255u)/256.-0.5)*width,0.775,2.52,0.);
}
fn has_portal(i:In)->bool {
    return public_lobby(i.size.w) || ((i.tag>>25u)==2u && i.size.w>=3. && i.size.w<3.7)
        || ((i.tag>>24u)==2u && (i.size.w==3. || (i.size.w>=3.5 && i.size.w<=3.53125)));
}
fn block_vertex(i:In)->vec3f {
    var p=i.pos;
    if abs(p.x)<0.45 {
        var door=lobby_cut();
        if (i.tag>>25u)==2u {door=staff_cut(i.size.x,i.tag);}
        else if !public_lobby(i.size.w) {door=block_door(i.size.x,i.size.y,i.tag,p.z>0.);}
        p.x=(door.x+sign(p.x)*door.y)/i.size.x;
        if p.y>0. {p.y=door.z/i.size.y;}
        if abs(p.z)<0.49 {p.z=sign(p.z)*(0.5-0.24/i.size.z);}
    }
    return p;
}

fn cottage_vertex(i:In)->vec3f {
    var p=i.pos;
    if abs(p.x)<0.45 {
        let pitch=select(2.9+0.78*i.tint.w,2.59,i.size.w==3. && i.tint.w<0.48);
        let count=max(2.,floor(i.size.x/pitch+0.5));
        let door=doorway(i.size.x,count,i.tag,p.z>0.);
        p.x=(door.mid+sign(p.x)*door.half)/i.size.x;
        if p.y>0. {p.y=2.74/i.size.y;}
        if abs(p.z)<0.49 {p.z=sign(p.z)*(0.5-0.14/i.size.z);}
    }
    return p;
}
fn pose(i:In)->Pose {
    if (i.tag>>25u)==3u && i.size.w>=3. && i.size.w<3.2 {
        return Pose(cottage_vertex(i),i.norm);
    }
    if has_portal(i) {return Pose(block_vertex(i),i.norm);}
    if i.size.w!=18. {return Pose(i.pos,i.norm);}
    let bone=round(length(i.norm));
    let style=floor(i.tint.w);
    let detail=walker_detail(i.tag);
    let gear=bone>=17.;
    var carry=0.;
    if bone>=11. && detail>0. && frame.weather.y>0. {
        // Finish opening between the steady rain levels (0, 0.65, 1).
        // Some walkers wait for a downpour and others keep both hands free.
        let roll=fract(style*0.618034);
        if roll<0.84 {
            let start=select(0.06+0.69*roll,0.67+0.46*(roll-0.56),roll>=0.56);
            carry=detail*smoothstep(start,start+0.19,frame.weather.y);
        }
    }
    if gear && carry<=0.5 {return Pose(vec3f(0.),vec3f(0.,1.,0.));}
    let phase=fract(i.tint.w);
    let cycle=6.2831853*phase;
    let right=(bone%2.)<0.5;
    let t=fract(phase+select(0.,0.5,right));
    let hip=vec2f(0.854+0.052*sin(cycle)*sin(cycle),0.);
    let bob=hip.x-0.926;
    let lean=0.016*sin(cycle);
    var v=i.pos;
    var coat=0.;
    if detail>0. {
        if bone==1. || (bone>=11. && !gear) {coat=outerwear(style,detail);}
        if bone==1. {
            let hem=1.-smoothstep(0.94,1.19+0.08*fract(style*0.73),v.y);
            // Leave the shoulders and chest under the daypack straps.
            let collar=smoothstep(1.42,1.47,v.y);
            let rim=0.013+0.018*max(frame.season.z,frame.weather.z);
            // Flare the lower rings forward over the rising thigh.
            v.x*=1.+coat*(0.17*hem+0.21*collar);
            v.z+=coat*((0.50*v.z-0.016)*hem*hem+0.19*(v.z+0.034)*collar);
            v.y+=coat*(collar*rim-hem*(0.043+0.022*fract(style*0.13)));
        } else if bone==3. {
            let hat=wool_hat(style,detail)*smoothstep(1.626,1.66,v.y);
            let band=1.-smoothstep(1.68,1.72,v.y);
            v.x*=1.+hat*(0.083+0.063*band);
            v.z+=hat*((v.z+0.055)*0.067-0.039*(1.-smoothstep(1.66,1.68,v.y)));
            v.y+=hat*0.039*smoothstep(1.68,1.77,v.y);
        } else if bone>=11. && bone<15. {v.z*=1.+0.135*coat;}
    }
    var x=v.x+lean*max(0.,i.pos.y-0.28);
    var q=v.yz+vec2f(bob,0.);
    var cs=vec2f(1.,0.);
    if bone>=5. && bone<11. {
        let lift=clamp(2.*t-1.,0.,1.);
        let swing=sin(lift*3.14159265);
        let ankle=vec2f(0.09+0.119*swing*swing,select(1.24*t-0.31,0.31-0.62*smoothstep(0.,1.,lift),t>0.5));
        let d=ankle-hip;
        let knee=0.5*(hip+ankle)+vec2f(-d.y,d.x)*sqrt(max(0.,0.420*0.420/dot(d,d)-0.25));
        if bone<7. {
            cs=normalize(hip-knee);
            q=hip+bend(i.pos.yz-vec2f(0.926,0.),cs);
        } else if bone<9. {
            cs=normalize(knee-ankle);
            q=knee+bend(i.pos.yz-vec2f(0.508,0.),cs);
        } else {
            let angle=0.33*swing*cos(3.14159265*lift);
            cs=vec2f(cos(angle),sin(angle));
            q=ankle+bend(i.pos.yz-vec2f(0.09,0.),cs);
        }
    } else if bone>=11. {
        var hand=0.;
        var held=0.;
        if carry>0. {
            let grip_right=fract(style*0.417)>0.3;
            hand=select(-1.,1.,grip_right);
            if gear || right==grip_right {held=smoothstep(0.,0.5,carry);}
        }
        if coat>0. {
            // Swing past the hem within the rig's 0.28 m half-width.
            x+=sign(v.x)*0.033*coat*(1.-held)*(1.-smoothstep(0.86,1.2,v.y));
        }
        let a= -0.34*cos(6.2831853*(t-0.027));
        cs=vec2f(cos(a),sin(a));
        if held>0. {cs=normalize(mix(cs,vec2f(1.,0.31+lean*hand),held));}
        let shoulder=vec2f(1.382+bob,-0.022);
        if bone<13. {
            q=shoulder+bend(v.yz-vec2f(1.382,-0.022),cs);
        }else{
            let elbow=shoulder+bend(vec2f(-0.278,0.022),cs);
            cs=vec2f(cos(a+0.27),sin(a+0.27));
            if held>0. {
                // Curl the fingers and turn the wrist. Locate the handle
                // with the same elbow and forearm transform as the fist.
                // A little give in the elbow damps the bob of the canopy.
                cs=normalize(mix(cs,vec2f(-0.41+1.3*(bob+0.046),1.),held));
                let palm=vec3f(0.214*hand,0.803,-0.006);
                if gear {
                    let grip=vec3f(palm.x+lean*(palm.y-0.28),elbow+bend(palm.yz-vec2f(1.104,0.),cs));
                    return umbrella(i,grip,hand,smoothstep(0.5,1.,carry),bone);
                }
                x+=(palm.x-0.199*hand)*held*(1.-smoothstep(0.86,1.1,v.y));
                if bone>=15. {
                    v.y+=held*0.34*(palm.y-v.y);
                    x+=held*0.17*(v.x-0.199*hand);
                } else if v.y>1.1 {
                    v.z*=1.-0.4*held;
                }
            }
            q=elbow+bend(v.yz-vec2f(1.104,0.),cs);
        }
    }
    if bone==3. && fract(style*0.413)<0.39 {
        let amount=1.-smoothstep(1.575,1.675,i.pos.y);
        q+=vec2f(-0.16,0.044)*amount;
    }
    return Pose(vec3f(x,q),vec3f(i.norm.x,bend(i.norm.yz,cs)));
}
fn turbine(v:vec3f,phase:f32)->vec3f {
    let a=frame.eye_time.w*1.37+phase;
    return vec3f(bend(v.xy,vec2f(cos(a),sin(a))),v.z);
}
fn place(i:In, pos:vec3f)->vec3f {
    var local=pos*i.size.xyz;
    if i.size.w==4.2 {
        local.x=local.x*(1.0-0.8*pos.y)+pos.y*0.7;
        local=turbine(local,i.tint.w);
    }
    let p=rotate(local,i.base.w)+i.base.xyz;
    if i.size.w>=11.125 && i.size.w<=11.14 {
        // Aprons and stairs meet two independent crossfalls. The four
        // colour channels hold the top corners above a buried footing.
        let pair=mix(i.tint.xy,i.tint.zw,pos.z+0.5);
        return vec3f(p.x,i.base.y+mix(pair.x,pair.y,pos.x+0.5)*pos.y,p.z);
    }
    if i.size.w==14.005 {
        let along=floor(i.tint.w/4096.);
        let grade=(vec2f(i.tint.w-4096.*along,along)-2048.)/2047.;
        return p+vec3f(0.,dot(local.xz,grade),0.);
    }
    let sloped=i.size.w==7. || i.size.w==7.1 || i.size.w==13.;
    let follows_z=i.size.w==4.9 || (i.size.w>14. && i.size.w<14.2) || i.size.w==11.1 || i.size.w==10.1 || i.size.w==10.4;
    let rise=select(0.,i.tint.w*i.pos.z*i.size.z,follows_z);
    var lift=select(rise,i.tint.w*i.pos.x*i.size.x,sloped);
    // A negative range marks a part which takes up the shape of the ground.
    if i.lod_end<0. {lift+=terrain_at(p.xz).x-terrain_at(i.base.xz).x;}
    return p+vec3f(0.,lift,0.);
}
// Height and lean of the ground between the lattice points, over the same
// diagonal as the terrain triangles.
fn terrain_at(p:vec2f)->vec3f {
    let at=clamp((p+5120.)/8.,vec2f(0.),vec2f(1279.999));
    let far=fract(at.x)+fract(at.y)>1.;
    let w=select(fract(at),1.-fract(at),far);
    let corner=vec2i(floor(at))+select(vec2i(0),vec2i(1),far);
    let s=select(1,-1,far);
    let h=textureLoad(heights,corner,0).xyz;
    let x=textureLoad(heights,corner+vec2i(s,0),0).xyz;
    let z=textureLoad(heights,corner+vec2i(0,s),0).xyz;
    return h+(x-h)*w.x+(z-h)*w.y;
}

fn lattice(i:In)->vec2i {
    return vec2i((i.base.xz+5120.0)*0.125+i.pos.xz);
}

fn parent_sample(base:vec2i,packed:f32)->vec4f {
    let key=i32(packed);
    let id=key/16;
    let weight=f32(key%16)*0.125;
    return textureLoad(heights,base+vec2i(id%33,id/33),0)*weight;
}
fn terrain_sample(i:In,grid:vec2i)->vec4f {
    let h=textureLoad(heights,grid,0);
    if i.tint.x<=0. {return h;}
    let center=vec3f(i.base.x+128.,i.tint.y,i.base.z+128.);
    let fade=smoothstep(0.71,0.93,view_distance(center)/i.tint.x);
    if fade<=0. {return h;}
    let base=grid-vec2i(i.pos.xz);
    let parent=parent_sample(base,i.norm.x)+parent_sample(base,i.norm.y)+parent_sample(base,i.norm.z);
    return mix(h,parent,fade);
}
@vertex fn terrain_vertex(i:In)->Out {
    let grid=lattice(i);
    let h=terrain_sample(i,grid);
    let xz=vec2f(grid)*8.0-5120.0;
    let pos=vec3f(xz.x,h.x,xz.y);
    let n=vec3f(h.y,sqrt(max(0.0,1.0-dot(h.yz,h.yz))),h.z);
    return Out(frame.vp*vec4f(pos,1.0),pos,n,h,vec3f(0),i.size,n,i.lod_end,i.tag);
}
@vertex fn surround_vertex(@location(0) p:vec3f,@location(1) surface:vec3f)->Out {
    let n=vec3f(surface.x,sqrt(max(0.,1.-dot(surface.xy,surface.xy))),surface.y);
    return Out(frame.vp*vec4f(p,1.),p,n,vec4f(p.y,surface),vec3f(0.),vec4f(-1.),n,0.,0u);
}
// In tree space a tall fir seen at 45 degrees is still mostly a side
// view. Undo the instance aspect ratio before choosing adjacent views.
struct CrownView { point:vec3f, angles:vec2f }
fn crown_view(i:In,look:vec3f)->CrownView {
    let right=normalize(vec3f(look.z+0.00001,0.,-look.x));
    let up=normalize(cross(look,right));
    let sides=vec2f(i.size.y*length(look.xz),i.size.x*look.y);
    let local=rotate(look,-i.base.w);
    let yaw=atan2(local.x,local.z)*1.273239545;
    let elevation=atan2(max(sides.y,0.),sides.x)*1.909859317;
    let center=i.base.xyz+vec3f(0.,i.size.y*0.5,0.);
    let point=center+right*i.pos.x*i.size.x+up*(i.pos.y-0.5)*length(sides);
    return CrownView(point,vec2f(yaw,clamp(elevation,0.,3.)));
}

// Texture repeat closes the ring of eight views. Interpolate in premultiplied
// colour, so open sky on one side cannot darken the next sunlit branch.
fn crown_map(uv:vec2f,angles:vec2f,layer:i32,mip:f32)->vec4f {
    let index=vec2f(floor(angles.x),min(2.,floor(angles.y)));
    let f=angles-index;
    let at=(index+uv)*vec2f(0.125,0.25);
    let a=textureSampleLevel(crowns,linear_repeat,at,layer,mip);
    let b=textureSampleLevel(crowns,linear_repeat,at+vec2f(0.125,0.),layer,mip);
    let c=textureSampleLevel(crowns,linear_repeat,at+vec2f(0.,0.25),layer,mip);
    let d=textureSampleLevel(crowns,linear_repeat,at+vec2f(0.125,0.25),layer,mip);
    return mix(mix(a,b,f.x),mix(c,d,f.x),f.y);
}

@vertex fn object_vertex(i:In)->Out {
    let skin=pose(i);
    var p=place(i,skin.point);
    var n=normalize(rotate(skin.axis/i.size.xyz,i.base.w)+vec3f(0.,0.000001,0.));
    if i.size.w==4.2 {
        n=rotate(turbine(i.norm,i.tint.w),i.base.w);
    } else if i.size.w>=1. && i.size.w<1.3 {
        let center=i.base.xyz+vec3f(0.,i.size.y*0.5,0.);
        let view=crown_view(i,normalize(frame.eye_time.xyz-center));
        p=view.point;
        n=vec3f(view.angles,1.);
    } else if i.size.w==15.9 && i.size.y>0.15 {
        // The spray opens out as it rises. Gravity draws the two low
        // waterfalls into thinner curtains where they reach the pool.
        let jet=i.size.y<1.;
        let fraction=i.pos.y;
        let phase=frame.eye_time.w*3.2+i.tint.w*6.28;
        let width=select(0.68+0.32*fraction,0.38+1.14*fraction,jet);
        p+=vec3f(p.x-i.base.x,0.,p.z-i.base.z)*(width-1.);
        if jet {
            let wave=0.081*sin(phase)+0.033*sin(phase*3.13);
            p+=vec3f(frame.weather.w*0.08+0.016*sin(phase),wave,-0.02*frame.weather.w)*fraction;
        }
    } else if i.size.w==1.6 || i.size.w==1.61 {
        if i.size.w==1.61 { p.y=terrain_at(p.xz).x+i.pos.y*i.size.y-0.008; }
        let wave=sin(frame.eye_time.w*1.4+p.x*0.37+p.z*0.23+i.tint.w*5.);
        let wind=select(wave,1.18*wave+1.69*sin(0.57*p.x+p.z*0.19),i.size.w==1.61);
        p+=vec3f(0.081,0.,-0.036)*wind*i.pos.y*i.pos.y*i.size.y;
    } else if i.size.w==1.8 || (i.size.w>=1.3 && i.size.w<1.5 && dot(i.norm,i.norm)<5.) {
        n=rotate(i.pos-vec3f(0.,0.53,0.),i.base.w);
    }
    if frame.weather.w>0. && i.size.w>=1. && i.size.w<1.9 && i.size.w!=1.7 {
        // Wind crosses the meadow in broad gusts. Keep the foot of each
        // plant fixed and use the same phase for its near and distant crown.
        let delta=i.base.xyz-frame.eye_time.xyz;
        let near=1.-smoothstep(10404.,90000.,dot(delta,delta)*frame.lens.x*frame.lens.x);
        if near>0. {
            let phase=frame.eye_time.w*0.81+frame.air.z*5.+dot(i.base.xz,vec2f(0.083,-0.048));
            let force=0.66+0.49*cos(phase)+0.20*sin(phase*2.18+i.tint.w*4.1);
            let height=saturate(i.pos.y);
            let bend=select(0.026,0.31,i.size.w==1.6 || i.size.w==1.61)*i.size.y*height*height;
            p+=vec3f(-0.854,0.,0.52)*(frame.weather.w*force*bend*near);
        }
    }
    var face=select(i.norm,vec3f(round(length(i.norm)),i.pos.xy),i.size.w==18.);
    var local=i.pos;
    if ((i.tag>>25u)==3u && i.size.w>=3. && i.size.w<3.2) || has_portal(i) {
        local=skin.point;
        if abs(i.pos.x)<0.45 && abs(i.norm.z)<0.5 {
            // Identify the inside of each jamb while retaining the actual
            // transformed surface normal for oblique lighting and shadow.
            face=vec3f(0.,0.,2.*sign(i.pos.z));
        }
    }
    var seen=p;
    if i.lod_end<0. && i.size.y<0.45 {
        // Lawns and drives lie on the terrain. Draw them a little nearer, so
        // that a fold in the ground never shows through.
        let eye=frame.eye_time.xyz-p;
        let away=length(eye);
        // The field and its verge have independent tessellation. Keep
        // the finish above the turf, without a distance-proportional
        // push that could cover cars and fences at overview distances.
        let finish_lift=select(0.,0.065,i.size.w>=9. && i.size.w<=9.3);
        seen+=eye/away*min(away*0.5,0.12+finish_lift+min(0.15,away*0.00018));
        if i.norm.y>0.9 {
            let lean=terrain_at(p.xz).yz;
            n=vec3f(lean.x,sqrt(max(0.,1.-dot(lean,lean))),lean.y);
        }
    }
    return Out(frame.vp*vec4f(seen,1.0),p,n,i.tint,local*i.size.xyz,i.size,face,abs(i.lod_end),i.tag);
}
@vertex fn shadow_terrain(i:In)->@builtin(position) vec4f {
    let grid=lattice(i);
    let h=terrain_sample(i,grid).x;
    let xz=vec2f(grid)*8.0-5120.0;
    return frame.light*vec4f(xz.x,h,xz.y,1.0);
}
// The indoor stream has centred pivots. Three stored quaternion components
// carry the full orientation; since q and -q agree, W is non-negative.
fn home_rotate(i:In,v:vec3f)->vec3f {
    let q=vec3f(i.base.w,i.tint.w,bitcast<f32>(i.tag));
    let w=sqrt(max(0.,1.-dot(q,q)));
    let twice=2.*cross(q,v);
    return v+w*twice+cross(q,twice);
}

// Box-like solids carry the kind of their edge in the length of the normal.
// Its radius is in metres, so a drawer and a wardrobe have the same edges.
// The twin of Edge::shape in mesh/home.rs.
struct Shaped { at:vec3f, normal:vec3f }
fn home_shape(i:In)->Shaped {
    let size=i.size.xyz;
    let kind=length(i.norm);
    let n=i.norm/kind;
    if kind<1.5 {return Shaped(i.pos*size,normalize(n/size));}
    let k=i.size.w-32.;
    let m=min(size.x,min(size.y,size.z));
    var r=min(0.24*m,0.006);
    if kind>2.5 {r=min(0.3*m,0.021);}
    if kind>3.5 {r=min(0.46*m,0.08);}
    if k==15.||k==17.||k>=20.||i.lod_end<0. {r=0.;}
    let half=size*0.5;
    var at=(i.pos-n*0.1)/0.4*(half-r)+n*r;
    var normal=n;
    if kind>3.5 {
        var thin=vec3f(0.,0.,1.);
        if size.x<min(size.y,size.z) {thin=vec3f(1.,0.,0.);}
        else if size.y<=size.z {thin=vec3f(0.,1.,0.);}
        let q=at/half*(1.-thin);
        let e=1.-q*q;
        let rise=min(0.17*dot(size,thin),0.027);
        let crown=e.x*e.y*e.z;
        at+=thin*(dot(at,thin)/dot(half,thin)*rise*crown);
        normal=normalize(n+2.*rise*q/half*crown*abs(dot(n,thin)));
    }
    return Shaped(at,normal);
}
fn home_position(i:In)->vec3f {
    return i.base.xyz+home_rotate(i,home_shape(i).at);
}
@vertex fn shadow_object(i:In)->@builtin(position) vec4f {
    if i.size.w>=32. {return frame.light*vec4f(home_position(i),1.);}
    // Spray is translucent and the pumps are off while the pond is frozen.
    if i.size.w==15.9 && i.size.y>0.15 {return vec4f(0.,0.,-1.,1.);}
    // The static map can survive another 22% of zoom. Retire small
    // casters just ahead of the fade, so a cached shadow cannot outlive
    // its shed or dormer and vanish in a single frame at the next redraw.
    let turn=fract(52.982*fract(dot(i.base.xz,vec2f(0.6711056,0.583715))));
    let dist=view_distance(i.base.xyz+vec3f(0.,i.size.y*0.5,0.));
    if dist>abs(i.lod_end)*(0.65+0.12*turn) {return vec4f(0.,0.,-1.,1.);}
    return frame.light*vec4f(place(i,pose(i).point),1.0);
}

struct LeafShadow {
    @builtin(position) clip:vec4f,
    @location(0) uv:vec2f,
    @location(1) @interpolate(flat) view:vec2f,
    @location(2) @interpolate(flat) kind:f32,
}

@vertex fn shadow_leaf(i:In)->LeafShadow {
    let kind=i.size.w;
    let brush=kind==1.8;
    let distant=kind<1.3;
    let turn=fract(52.982*fract(dot(i.base.xz,vec2f(0.6711056,0.583715))));
    let dist=view_distance(i.base.xyz);
    let limit=clamp(i.size.y*23.,40.,380.)*(0.91+0.18*i.tint.w);
    // Both versions of a tree are present during the handover. Project
    // just one of them into the cached light map.
    let overlap=!brush && distant!=(dist>limit*(0.84+0.14*turn));
    if overlap || dist>abs(i.lod_end)*(0.65+0.12*turn) {
        return LeafShadow(vec4f(0.,0.,-1.,1.),vec2f(0.),vec2f(0.),-1.);
    }
    if distant {
        let sun=normalize(vec3f(frame.sun.x,max(0.14,frame.sun.y),frame.sun.z));
        let view=crown_view(i,sun);
        return LeafShadow(frame.light*vec4f(view.point,1.),i.norm.xy,view.angles,kind);
    }
    let p=frame.light*vec4f(place(i,i.pos),1.);
    if !brush && dot(i.norm,i.norm)>5. {
        return LeafShadow(p,vec2f(0.),vec2f(0.),-1.);
    }
    let species=select(round((kind-1.3)*20.),step(0.68,i.tint.w),brush);
    let uv=vec2f((species+i.norm.x)*0.25,(i.norm.y+1.)*0.5);
    return LeafShadow(p,uv,vec2f(0.),kind);
}

@fragment fn shadow_mask(i:LeafShadow) {
    let distant=i.kind<1.3;
    let extent=select(vec2f(2048.,1024.),vec2f(256.),distant);
    let footprint=fwidth(i.uv*extent);
    let mip=clamp(log2(max(1.,0.54*max(footprint.x,footprint.y))),0.,5.05);
    if i.kind<0. {return;}
    if distant {
        let species=i32(round((i.kind-1.)*20.));
        let leaf=crown_map(i.uv,i.view,2*species,mip);
        let fall=select(0.,frame.season.z,species<2);
        if leaf.a<0.43+0.47*fall*(1.-leaf.g) {discard;}
    } else {
        let leaf=textureSampleLevel(crowns,linear_repeat,i.uv,8,mip);
        let fall=select(0.,frame.season.z,i.kind<1.375 || i.kind==1.8);
        if leaf.a<0.43+0.45*fall*(1.-leaf.g) {discard;}
    }
}

@vertex fn sky_vertex(@builtin(vertex_index) id:u32)->Sky {
    let xy=array<vec2f,3>(vec2f(-1,-1),vec2f(3,-1),vec2f(-1,3))[id];
    let p=frame.inv*vec4f(xy,0.5,1.0);
    return Sky(vec4f(xy,0.0,1.0),p.xyz/p.w-frame.eye_time.xyz);
}

fn brightness()->f32 {
    return smoothstep(-0.19,0.17,frame.sun.y);
}
fn spill(pos:vec2f)->vec3f {
    let uv=pos/10240.+0.5;
    let beyond=max(abs(pos.x),abs(pos.y));
    let portion=vec2f(1.,160./f32(textureDimensions(district_light).y));
    let flux=textureSampleLevel(district_light,linear_repeat,clamp(uv,vec2f(0.0032),vec2f(0.9968))*portion,0.).rg;
    // The two irradiance channels contain a different mix of homes and
    // workplaces. Dim the reflected light as each district closes down.
    let h=select(frame.sun.w,frame.sun.w+24.,frame.sun.w<12.);
    let waking=smoothstep(28.1,30.8,h);
    let warm=1.-0.382*smoothstep(21.5,25.,h)+0.286*waking;
    let cool=1.-0.464*smoothstep(18.,23.5,h)+0.419*waking;
    let adjacent=vec3f(1.,0.491,0.184)*(flux.x*warm)+vec3f(0.64,0.786,1.)*(flux.y*cool);
    return adjacent*(1.-smoothstep(5060.,5170.,beyond));
}
fn horizon()->vec3f {
    let warmth=1.0-smoothstep(0.0,0.41,abs(frame.sun.y));
    let day=brightness();
    let clear=mix(vec3f(0.022,0.042,0.090),mix(vec3f(0.60,0.75,0.88),vec3f(1.04,0.52,0.26),warmth),day);
    let overcast=mix(vec3f(0.51,0.60,0.69),vec3f(0.24,0.319,0.39),frame.weather.w);
    let mist=overcast+vec3f(0.13,0.118,0.106)*frame.air.x+vec3f(0.236,0.027,-0.112)*warmth;
    let night=vec3f(0.028,0.045,0.075)+vec3f(0.033,0.032,0.027)*frame.air.x;
    return mix(clear,mix(night,mist,day),frame.weather.x);
}
fn finish(rgb:vec3f)->vec4f {
    let luminous=max(rgb,vec3f(0.0));
    if frame.params.y>0.5 {
        // Planning maps keep their legend colours at every hour.
        let flat_film=clamp(luminous*(1.0+luminous*0.22)/(1.0+luminous*0.72),vec3f(0.),vec3f(1.));
        return vec4f(sqrt(flat_film),1.0);
    }
    // A long shoulder holds colour in sunlit roofs and clouds. The day is
    // exposed for the ground rather than the sky.
    let x=luminous*mix(1.,1.22,brightness());
    let film=(x+0.27*x*x)/(1.+0.80*x+0.27*x*x);
    return vec4f(sqrt(film),1.0);
}

fn sky_color(dir:vec3f)->vec3f {
    let a=clamp(dot(frame.sun.xyz,dir),0.,1.);
    let y=clamp(dir.y,0.,1.);
    let day=brightness();
    let top=mix(vec3f(0.002,0.006,0.022),vec3f(0.037,0.172,0.456),day);
    let warmth=1.-smoothstep(0.0,0.42,abs(frame.sun.y));
    let haze=mix(horizon(),vec3f(0.396,0.404,0.56),warmth*day*(1.-a));
    let sky=mix(haze,top,pow(y,0.56)*(1.42-0.42*y));
    let glow=mix(vec3f(1.0,0.90,0.72),vec3f(1.40,0.58,0.226),warmth)*
        (pow(a,12.)*0.36+pow(a,480.)*1.12+smoothstep(0.99992,0.99996,a)*8.);
    let deck=mix(vec3f(0.013,0.022,0.047),vec3f(0.17,0.26,0.38)*(1.-0.53*frame.weather.w),day);
    let cover=frame.weather.x;
    let diffuse=mix(sky,deck,cover*smoothstep(0.01,0.52,y));
    return diffuse+glow*day*(1.-cover)*(1.-0.91*cover);
}

// One slowly advected cloud deck. Sample its top toward the sun to distinguish
// bright edges from the denser, self-shaded bases. The curved horizon prevents
// a compressed stack of repeating clouds at grazing angles.
fn cloud_uv(pos:vec3f,dir:vec3f)->vec2f {
    let y=max(dir.y,0.);
    let ray=(1.04-pos.y/1950.)*inverseSqrt(y*y+0.0092);
    return pos.xz*0.000054+dir.xz*ray*0.1053+frame.eye_time.w*vec2f(0.00029,-0.00013)+frame.air.zw;
}
fn sunlight_at(pos:vec3f)->f32 {
    let deck=textureSampleLevel(grain,linear_repeat,cloud_uv(pos,frame.sun.xyz),2.).r;
    let cover=smoothstep(0.48,0.68,deck+frame.weather.x*0.105);
    let light=1.-0.24*cover*smoothstep(0.05,0.42,frame.sun.y)*(1.-smoothstep(850.,2000.,pos.y));
    return light*(1.-0.94*frame.weather.x*frame.weather.x);
}

// Trace a shallow band of cumulus only in pixels left uncovered by the
// city. Sample the same continuous field as the ground shadows. The large
// lobes are vertically coherent, with faster lofting on their outer skin.
// Return optical coverage and the fraction receiving direct sunlight.
fn cumulus(uv:vec2f,dir:vec3f,lod:f32)->vec2f {
    let y=max(dir.y,0.);
    let air=dir.xz*0.0157*inverseSqrt(y*y+0.074);
    let sunlight=frame.sun.xz*(0.025-0.014*saturate(frame.sun.y));
    let rise=vec2f(0.000061,0.00012)*frame.eye_time.w;
    // Filter the deep layer to the distance between slices. Fine wisps
    // follow their column through its full height instead of repeating
    // at the spacing of the integration steps along the skyline.
    let fringe=textureSampleLevel(grain,linear_repeat,bend(uv,vec2f(0.8,0.6))*4.71+rise,lod+2.27).rg;
    let billow=textureSampleLevel(grain,linear_repeat,uv*12.3+fringe*0.049-rise,lod+3.65).rg;
    let filaments=textureSampleLevel(grain,linear_repeat,bend(uv+billow*0.002,vec2f(0.6,0.8))*32.4+rise*3.7,lod+5.);
    let bend_ray=uv+(billow-0.5)*0.0091+(fringe-0.5)*0.018+(filaments.gr-0.5)*0.0038;
    let shell=0.073*(fringe.g-0.5)+0.058*(billow.r-0.5)+0.039*(filaments.g-0.5);
    let level=max(lod,log2(max(1.,length(air)*73.)));
    var transparent=1.;
    var lit=0.;
    for(var j=0;j<9;j++) {
        let h=(f32(j)+0.5)/9.;
        let at=bend_ray+(h-0.41)*air;
        let base=textureSampleLevel(grain,linear_repeat,at,level).rg;
        let curl=bend(uv+0.31*(at-uv),vec2f(0.8,0.6))*3.63+base.gr*0.021+vec2f(0.016,-0.011)*h;
        let cap=textureSampleLevel(grain,linear_repeat,curl+rise,level+0.7).g;
        let body=0.734*base.r+0.266*cap+shell+frame.weather.x*0.165;
        let taper=0.122*pow(abs(h-0.326)*1.46,2.3)+0.03*(1.-smoothstep(0.,0.226,h));
        let density=smoothstep(0.496,0.691,body-taper);
        let opacity=1.-exp2(-1.71*density);
        let weight=transparent*opacity;
        let along=at+sunlight;
        let occluder=textureSampleLevel(grain,linear_repeat,along,level+0.41).r;
        let forward=body-occluder;
        let thickness=smoothstep(0.47,0.73,occluder+0.36*max(body-0.54,0.)-0.156*h);
        let gleam=0.151+0.82*h+1.265*forward-0.232*thickness+0.10*(1.-density)+0.23*(billow.g-0.5);
        lit+=weight*saturate(gleam);
        transparent*=1.-opacity;
    }
    return vec2f(1.-transparent,lit/max(0.001,1.-transparent));
}

@fragment fn sky_fragment(i:Sky)->@location(0) vec4f {
    let dir=normalize(i.dir);
    let uv=cloud_uv(frame.eye_time.xyz,dir);
    let top=textureSample(grain,linear_repeat,uv);
    let wisps=textureSample(grain,linear_repeat,bend(uv,vec2f(0.80,0.60))*4.17+top.gr*0.041);
    let detail=textureSample(grain,linear_repeat,uv*12.9+wisps.gr*0.084);
    let vapor=top.r*0.74+wisps.g*0.19+detail.g*0.07;
    let overcast=frame.weather.x;
    let pixel=max(length(dpdx(uv)),length(dpdy(uv)));
    let lod=log2(max(0.0625,512.*pixel));
    let deck=cumulus(uv,dir,lod);
    let clouds=deck.x*smoothstep(0.011,0.177,dir.y)*(1.-smoothstep(1350.,2050.,frame.lens.y));
    let back=pow(max(dot(frame.sun.xyz,dir),0.),5.);
    let edge_light=saturate(deck.y+0.155*(1.-deck.x)+0.19*back);
    let warmth=1.-smoothstep(0.02,0.49,frame.sun.y);
    let pale=mix(vec3f(1.82,1.84,1.91),vec3f(2.246,1.083,0.42),warmth);
    let base=mix(vec3f(0.366,0.452,0.619),vec3f(0.412,0.272,0.352),warmth);
    let daylight=mix(base,pale,edge_light)*(1.+1.23*back*(1.-deck.x));
    let cloud_light=mix(vec3f(0.016,0.033,0.065)*(0.61+edge_light*0.78),daylight,smoothstep(-0.16,0.125,frame.sun.y));
    var rgb=mix(sky_color(dir),cloud_light,clouds*0.96);
    if overcast>0. {
        // A broken lower ceiling moves faster than the sunlit deck. Warp its
        // windward contours with the same field used for the cloud shadows.
        let low_uv=uv*1.82+top.gr*0.074+frame.eye_time.w*vec2f(0.00067,-0.00028);
        let low=textureSample(grain,linear_repeat,low_uv);
        let curl=textureSample(grain,linear_repeat,bend(low_uv,vec2f(0.6,-0.8))*4.38+low.rg*0.093);
        let column=0.38*vapor+0.46*low.r+0.16*curl.g;
        let storm=frame.weather.w;
        let body=smoothstep(0.30,0.68,column+0.08*storm);
        let shade=mix(vec3f(0.726,0.787,0.867),vec3f(0.165,0.227,0.292),body)*(1.-0.53*storm);
        let rim=vec3f(0.875,0.695,0.535)*edge_light*(0.12+0.65*back)*(1.-body)*(1.-0.64*storm);
        let base=mix(vec3f(0.014,0.023,0.046)*(1.46-0.82*body),shade+rim,brightness());
        let layer=smoothstep(0.435,0.536,column+overcast*0.165)*(1.-smoothstep(950.,1520.,frame.lens.y));
        let ceiling=mix(horizon(),base,smoothstep(0.0,0.223,dir.y));
        rgb=mix(rgb,ceiling,layer*overcast);
        rgb=mix(rgb,horizon(),frame.air.x*(1.-smoothstep(0.0,0.59,dir.y))*0.88);
    }
    if dir.y>0.01 && frame.sun.y<0.1 {
        let celestial=dir.xz*530./(dir.y+0.63);
        let sq=fract(celestial)-0.5;
        let magnitude=hash2(floor(celestial));
        let stars=smoothstep(0.998,1.,magnitude)*exp(-dot(sq,sq)*18.)*0.94;
        let moon=dot(dir,-frame.sun.xyz);
        let disc=smoothstep(0.99984,0.99988,moon)+0.145*pow(max(0.,moon),710.);
        let clear=(1.-brightness())*(1.-clouds)*smoothstep(0.,0.18,dir.y)*(1.-overcast);
        rgb+=vec3f(0.80,0.86,0.97)*(disc+stars)*clear;
        if frame.params.y<0.5 && frame.lens.y<1350. {
            // Distant urban glow along this line of sight. Samples are
            // further apart toward the horizon, then lost in the air mass.
            var scatter=vec3f(0.);
            var d=66.;
            for(var i=0;i<9;i++) {
                let look=frame.eye_time.xyz+dir*d;
                scatter+=spill(look.xz)*exp(-max(look.y,0.)*0.0035);
                d*=1.79;
            }
            rgb+=scatter*vec3f(0.012,0.009,0.006)*(1.-brightness())*(0.59+1.65*clouds+0.71*overcast)*(1.-smoothstep(0.03,0.48,dir.y));
        }
    }
    rgb=mix(rgb,vec3f(0.034,0.075,0.119)*(0.31+0.69*brightness()),smoothstep(0.06,0.55,-dir.y)*smoothstep(2000.,7200.,frame.lens.y));
    return finish(rgb);
}

// Each ID describes a persistent trajectory in a periodic volume. Wrap
// relative to the camera beyond the visible sphere, never in screen space.
// The ordinary depth attachment hides drops which fall behind a roof or car.
struct Drop {
    @builtin(position) clip:vec4f,
    @location(0) coord:vec2f,
    @location(1) @interpolate(flat) tint:vec4f,
}
@vertex fn fall_vertex(@builtin(instance_index) id:u32,@builtin(vertex_index) corner:u32)->Drop {
    let snow=id>=u32(frame.fall.w);
    var key=vec4u(id)+vec4u(0u,273701u,620839u,959429u);
    key=(key^(key>>vec4u(16u)))*0x7feb352du;
    key=(key^(key>>vec4u(15u)))*0x846ca68bu;
    let r=vec4f((key^(key>>vec4u(16u)))>>vec4u(8u))*(1./16777216.);
    let t=frame.eye_time.w;
    let eye=frame.eye_time.xyz;
    let gust=frame.weather.w;
    let angle=t*0.81+frame.air.z*5.+r.x*0.39;
    let wind=vec3f(-1.76,0.,1.07)+vec3f(0.36,0.,-0.25)*(r.z-0.5);
    let sweep=vec3f(-3.6,0.,2.6)*gust;
    var motion=wind+vec3f(0.,-8.1-3.1*r.w,0.);
    var travel=t*motion+sin(angle)*sweep;
    motion+=0.81*cos(angle)*sweep;
    if snow {
        // Slow, tumbling flakes. Orient their short blur along the local
        // tangent to avoid rotating the whole shower with the camera.
        let phase=t*(1.08+r.y)+r.z*6.283185;
        motion=wind*0.42+vec3f(0.,-1.05-0.96*r.w,0.);
        travel=t*motion+vec3f(0.36*sin(phase),0.076*cos(phase),0.24*cos(phase));
        motion+=vec3f(0.36*cos(phase),-0.076*sin(phase),-0.24*sin(phase))*(1.08+r.y);
    }
    let width=select(68.,61.,snow);
    let offset=(fract(r.xyz+frame.air.zwz+(travel-eye)/width+0.5)-0.5)*width;
    let dist=length(offset);
    let p=eye+offset;
    let clip=frame.vp*vec4f(p,1.);
    if clip.w<1. || dist>width*0.50 || any(abs(clip.xy)>vec2f(clip.w*1.05)) {
        return Drop(vec4f(2.,2.,2.,1.),vec2f(0.),vec4f(0.));
    }
    let aspect=vec2f(frame.fall.x,1.);
    let slope=frame.vp*vec4f(motion,0.);
    let velocity=(slope.xy-clip.xy*(slope.w/clip.w))/aspect;
    let along=normalize(velocity+vec2f(0.,0.00001));
    let across=vec2f(along.y,-along.x);
    let pixel=frame.fall.y*clip.w;
    let size=select(0.0085+0.0055*r.w,0.026+0.036*r.w,snow);
    let radius=clamp(size,pixel*0.78,pixel*select(1.41,3.58,snow));
    let trail=length(velocity)*select(0.0108,0.0049,snow);
    let half_length=min(radius+trail,pixel*select(19.,4.2,snow));
    let uv=vec2f(vec2u(corner&1u,corner>>1u))*2.-1.;
    let shift=(across*radius*uv.x+along*half_length*uv.y)*aspect;
    let fade=smoothstep(1.8,4.3,dist)*(1.-smoothstep(0.26,0.50,dist/width))*frame.fall.z;
    let rain=frame.weather.y*(0.17+0.18*r.w);
    let flakes=frame.weather.z*(0.44+0.44*r.w);
    let alpha=select(rain,flakes,snow)*fade;
    var light=mix(vec3f(0.453,0.545,0.68),vec3f(0.851,0.921,0.985),brightness());
    if frame.sun.y<0.17 {
        light+=spill(p.xz)*(1.-brightness())*0.31;
    }
    return Drop(clip+vec4f(shift,0.,0.),uv,vec4f(light+select(0.,0.084,snow),alpha));
}
@fragment fn fall_fragment(i:Drop)->@location(0) vec4f {
    let softness=1.-smoothstep(0.027,1.,dot(i.coord,i.coord));
    return vec4f(i.tint.rgb,i.tint.a*softness);
}

const DISC=array<vec2f,8>(
    vec2f(-0.4463,-0.8593),vec2f(0.6996,-0.4450),vec2f(-0.2340,0.8705),vec2f(-0.7385,-0.1306),
    vec2f(0.4024,0.5249),vec2f(0.0489,-0.5569),vec2f(-0.3193,0.2925),vec2f(0.2500,0.0000));
fn shadow_tap(uv:vec2f,spin:vec2f,at:vec2f,depth:f32)->f32 {
    let q=vec2f(at.x*spin.x-at.y*spin.y,at.x*spin.y+at.y*spin.x);
    return textureSampleCompareLevel(shade_map,shade_sampler,uv+q,depth);
}
// Sample on the sunlit surface of distant crowns and admit dappled
// light through the actual gaps between near branches.
var<private> crown_depth:f32=0.;
// Direct light left after a facade's own reveals and ledges, below the size
// of a shadow texel, and the ambient light left at the foot of a street.
var<private> facade_sun:f32=1.;
var<private> canyon:f32=0.;
fn sun_shadow(p:vec3f,n:vec3f)->f32 {
    let point=frame.light*vec4f(p+n*(0.04+frame.params.x*0.00026)+frame.sun.xyz*crown_depth,1.);
    let uv=point.xy*vec2f(0.5,-0.5)+0.5;
    let border=max(abs(point.x),abs(point.y));
    if border>0.997 {return 1.;}
    let depth=point.z-0.000017;
    // Resolve a rotating disc over several frames. At street level the
    // sun can be cut off by a window sill or by a tower across the road.
    // Estimate the separation in metres using the same rotation to avoid
    // a second, stationary grid at the edge of a moving shadow.
    let turn=6.2831853*fract(52.982*fract(dot(floor(p.xz*37.+p.y*11.),vec2f(0.0671,0.00584))+frame.camera.y*0.618));
    let unit=vec2f(cos(turn),sin(turn));
    let dim=f32(textureDimensions(shade_map).x);
    let radius=frame.params.x;
    var penumbra=1.55;
    if radius<610. {
        let at=uv*dim;
        let x=unit*3.25;
        let y=vec2f(-x.y,x.x);
        let a=textureLoad(shade_map,vec2i(at+x),0);
        let b=textureLoad(shade_map,vec2i(at-x),0);
        let c=textureLoad(shade_map,vec2i(at+y),0);
        let d=textureLoad(shade_map,vec2i(at-y),0);
        // Match the light's orthographic depth interval in Shadow::update.
        // Project the solar half-angle onto the receiving surface. By the
        // time a texel is nearly half a metre wide PCF alone is enough.
        let separation=max(0.,depth-min(min(a,b),min(c,d)))*(2.*radius+3599.);
        let width=min(3.65,0.0047*separation*dim/(2.*radius));
        penumbra=sqrt(penumbra*penumbra+width*width*(1.-smoothstep(340.,610.,radius)));
    }
    let spin=unit*(penumbra/dim);
    var s=0.;
    for(var i=0;i<4;i++) {s+=shadow_tap(uv,spin,DISC[i],depth);}
    // Most of the picture is fully lit or fully shaded. Only a penumbra
    // needs the second half of the disc.
    if s>0.001 && s<3.999 {
        for(var i=4;i<8;i++) {s+=shadow_tap(uv,spin,DISC[i],depth);}
        s*=0.5;
    }
    s*=0.25;
    if frame.shadow_blend.y>0. {
        // The old texel grid can carry a different crown or roof detail
        // from the new one. Compare both at the same receiver, leaving
        // cars and pedestrians in the current frame only.
        let height=0.04+frame.shadow_blend.x*0.00026;
        let old=frame.previous_light*vec4f(p+n*height+frame.sun.xyz*crown_depth,1.);
        let edge=max(abs(old.x),abs(old.y));
        if edge<0.996 {
            let at=old.xy*vec2f(0.5,-0.5)+0.5;
            let x=spin*0.68;
            let y=vec2f(-x.y,x.x);
            let z=old.z-0.000017;
            let a=textureSampleCompareLevel(previous_shade,shade_sampler,at+x,z);
            let b=textureSampleCompareLevel(previous_shade,shade_sampler,at-x,z);
            let c=textureSampleCompareLevel(previous_shade,shade_sampler,at+y,z);
            let d=textureSampleCompareLevel(previous_shade,shade_sampler,at-y,z);
            s=mix(s,(a+b+c+d)*0.25,frame.shadow_blend.y*(1.-smoothstep(0.81,0.996,edge)));
        }
    }
    let m=textureSampleCompareLevel(moving_map,shade_sampler,uv,depth);
    return mix(min(s,m),1.0,smoothstep(0.86,0.997,border));
}

fn atmosphere(c:vec3f,dist:f32,height:f32)->vec3f {
    // A temperature inversion traps mist in the valley. Above the ceiling it
    // thins quickly so the survey and the tops of towers remain legible.
    // A planning view looks through mostly clear air above the buildings.
    // A low, long view still looks through the entire valley. Keep weather
    // mist and the horizon roll-off independent of the survey lens.
    let survey=smoothstep(55.,1020.,frame.lens.y);
    let clear=mix(0.000048,mix(0.000012,0.000004,smoothstep(1800.,6900.,frame.lens.y)),survey);
    // The flat film curve and the overlay legend are calibrated together.
    // Preserve their scene contrast independently of the aerial camera.
    let mapping=mix(0.000088,0.000009,smoothstep(470.,5420.,frame.lens.y));
    let base=select(clear,mapping,frame.params.y>0.5);
    let layer=1.-smoothstep(39.,386.,0.47*frame.lens.y+0.53*height);
    let fog=1.-exp(-dist*(base+frame.air.x*0.00164*layer));
    return mix(c,horizon(),fog*0.85);
}

fn data_color(rgb:vec3f,p:vec3f,tag:u32)->vec3f {
    if frame.params.y<0.5 { return rgb; }
    let uv=clamp(p.xz/10240.+0.5,vec2f(0.002),vec2f(0.998))*vec2f(320./512.,320./832.);
    var sample=textureSampleLevel(district,linear_repeat,uv,0.);
    if tag>0u && tag<262144u {
        sample=textureLoad(district,vec2u(tag%512u,320u+tag/512u),0);
    } else if tag>=0x80000000u && tag<0x8000f000u {
        let site=tag-0x80000000u;
        sample=textureLoad(district,vec2u(320u+site%192u,site/192u),0);
    }
    let lum=dot(rgb,vec3f(0.25,0.65,0.1));
    let base=vec3f(lum*0.63+0.058)*vec3f(0.84,0.92,1.0);
    // Show the network under plot and service layers, even after dark.
    // Tagged roads in Traffic have their own load tint and stay untouched.
    if tag>=131072u && tag<262144u && sample.a<0.001 {
        return vec3f(0.21,0.24,0.28)+base*0.5;
    }
    return mix(base,sample.rgb*sample.rgb*(0.70+0.65*lum),sample.a);
}

// Dielectric GGX microfacet with Smith masking, Schlick Fresnel and a sky irradiance term.
fn lit(p:vec3f,n:vec3f,col:vec3f,rough:f32,metal:f32,ao:f32,emit:vec3f)->vec3f {
    let v=normalize(frame.eye_time.xyz-p);
    let l=frame.sun.xyz;
    let h=normalize(l+v);
    let nl=clamp(dot(n,l),0.,1.);
    let nv=max(dot(n,v),0.005);
    let nh=max(dot(n,h),0.);
    let hv=max(dot(h,v),0.);
    let a=rough*rough;
    let a2=a*a;
    let den=nh*nh*(a2-1.)+1.;
    let d=a2/(3.14159*den*den+0.00003);
    let k=(rough+1.)*(rough+1.)/8.;
    let gg=0.25/((nv*(1.-k)+k)*(nl*(1.-k)+k));
    let base=col*col;
    let f0=mix(vec3f(0.036),base,metal);
    let fresnel=f0+(1.-f0)*pow(1.-clamp(hv,0.,1.),5.);
    let spec=min(vec3f(3.),fresnel*d*gg);
    let day=brightness();
    let planning=frame.params.y;
    let irradiance=mix(vec3f(0.041,0.08,0.181),mix(vec3f(0.255,0.312,0.476),vec3f(0.44,0.51,0.64),planning),day);
    let afterglow=vec3f(0.17,0.076,0.092)*(1.-smoothstep(0.,0.33,abs(l.y)))*day*(1.-planning);
    let sky_fill=mix(irradiance+afterglow,mix(vec3f(0.055,0.094,0.164),vec3f(0.601,0.688,0.79),day),frame.weather.x);
    // Down between the buildings, daylight comes from a narrow strip of sky
    // and is warmed by the walls and paving it has already touched.
    let enclosed=canyon*(1.-planning);
    let bounce=mix(vec3f(1.),vec3f(0.66,0.61,0.55),enclosed);
    let ambient=base*sky_fill*bounce*(0.68+n.y*0.32)*ao*(1.-0.22*frame.weather.w);
    // Light returned by the sunlit side of the city. It gives the shaded
    // faces of a building their own form instead of one flat tone.
    let away=normalize(vec3f(-l.x,0.42,-l.z)+vec3f(0.31*l.z,0.,-0.31*l.x));
    let wrap=saturate(0.38+0.62*dot(n,away));
    let returned=base*vec3f(0.27,0.201,0.175)*(1.-0.77*max(n.y,0.))*wrap*day*(1.-planning)*(1.-0.62*frame.weather.x)*ao*(1.-0.45*canyon);
    let sunshine=mix(mix(vec3f(2.35,1.02,0.40),vec3f(2.64,2.31,1.843),smoothstep(0.03,0.47,l.y)),
                     vec3f(1.15,1.065,0.95),planning);
    var visibility=0.;
    if nl>0. && l.y>-0.015 {
        visibility=sun_shadow(p,n)*smoothstep(-0.015,0.12,l.y)*sunlight_at(p)*facade_sun;
    }
    let direct=(base*(1.-metal)*(1.-fresnel)+spec*3.14159)*sunshine*nl*visibility;
    let reflectance=fresnel*sky_color(reflect(-v,n))*(1.-rough)*(1.-rough);
    var indirect=vec3f(0.);
    if frame.params.y<0.5 && day<1. {
        let regional=smoothstep(450.,4200.,frame.lens.y);
        let irradiance=spill(p.xz);
        // Urban bounce, local haze and the warm cast on roofs seen from
        // above. Retain the direction of the underlying sky illumination.
        indirect=(1.-day)*irradiance*(base*0.159*ao+0.007+regional*0.052+0.021*frame.air.x);
        // A snow-covered valley scatters light back onto walls and under
        // tree crowns. Overcast nights return more of that light to the ground.
        let bounce=frame.season.w*(0.60+0.40*frame.weather.x)*(1.-day)*ao*(1.-0.23*n.y);
        indirect+=base*vec3f(0.043,0.049,0.056)*bounce;
    }
    return ambient+returned+direct+reflectance+indirect+emit;
}

// Preserve the differences between cultivated lawns, forest floors and
// open pasture. Their original value and moisture still lead the palette.
fn pasture(color:vec3f,humidity:f32)->vec3f {
    let v=dot(color,vec3f(0.20,0.67,0.13));
    // Cool-season grasses stay green on moist flats after the high
    // meadows have turned. Keep the transition continuous over a slope.
    let damp=smoothstep(0.255,0.831,humidity);
    let young=mix(vec3f(1.011,1.125,0.581),vec3f(0.692,1.082,0.592),damp)*v+vec3f(0.012,0.02,0.013);
    let dried=mix(vec3f(1.39,1.104,0.631),vec3f(0.894,0.967,0.524),damp)*v+vec3f(0.022,0.021,0.008);
    let straw=vec3f(1.08,1.014,0.85)*v;
    return color+(young-color)*frame.season.x+(dried-color)*frame.season.y+(straw-color)*frame.season.z;
}

// A stand turns together in the autumn. The tree and the ground
// beneath share this low-frequency field as the crowns lose coverage.
fn fall_stand(at:vec2f)->vec3f {
    let band=textureSampleLevel(grain,linear_repeat,at/647.,3.).r;
    let amber=smoothstep(0.395,0.637,band);
    return mix(vec3f(0.686,0.219,0.094),vec3f(0.87,0.632,0.209),amber);
}

fn canopy(color:vec3f,seed:f32,pine:bool,cluster:f32)->vec3f {
    if pine {
        return color*(1.+vec3f(0.13,0.18,0.08)*frame.season.x-vec3f(0.10,0.087,0.01)*frame.season.z);
    }
    // Both the branch mesh and far crown have the same persistent tree seed.
    // Some broadleaf varieties blossom. Others retain their leaves later.
    let species=fract(seed*17.315+0.193);
    let value=0.75+0.59*color.g;
    let buds=mix(vec3f(0.26,0.509,0.183),vec3f(0.602,0.72,0.25),species);
    let blossom=smoothstep(0.87,0.99,species)*smoothstep(0.3,0.62,cluster);
    let spring=mix(buds,vec3f(1.023,0.773,0.801),blossom)*value;
    let autumn=mix(vec3f(0.59,0.152,0.088),vec3f(0.914,0.481,0.101),smoothstep(0.03,0.63,species));
    let gold=mix(autumn,vec3f(0.906,0.731,0.217),smoothstep(0.63,0.91,species));
    let fall=mix(gold,color,smoothstep(0.88,1.,species))*value;
    let winter=vec3f(0.354,0.298,0.257)*value;
    return color+(spring-color)*frame.season.x+(fall-color)*frame.season.y+(winter-color)*frame.season.z;
}

// Oak, birch, fir and pine.
fn trunk_color(species:f32)->vec3f {
    if species==1. {return vec3f(0.66,0.64,0.59);}
    if species==3. {return vec3f(0.43,0.27,0.18);}
    return vec3f(0.32,0.24,0.18);
}

// Filter the union of the block in map coordinates. Four bilinear taps
// integrate a cubic B-spline over a 4 x 4 neighbourhood, including across
// chunk boundaries. Full cover on both sides stays exactly full. The two
// channels are hard surface and tended ground, never individual lot IDs.
fn block_surface(pos:vec2f)->vec2f {
    let size=vec2f(textureDimensions(paving_map));
    let p=clamp((pos+5120.)/10240.*size,vec2f(0.5),size-0.5)-0.5;
    let t=fract(p);
    let u=1.-t;
    let a=u*u*u/6.;
    let b=(4.-6.*t*t+3.*t*t*t)/6.;
    let d=t*t*t/6.;
    let c=(4.-6.*u*u+3.*u*u*u)/6.;
    let left=a+b;
    let right=c+d;
    let origin=floor(p)+0.5;
    let lo=clamp((origin-a/left)/size,0.5/size,1.-0.5/size);
    let hi=clamp((origin+1.+d/right)/size,0.5/size,1.-0.5/size);
    let sw=textureSampleLevel(paving_map,linear_repeat,lo,0.).rg;
    let se=textureSampleLevel(paving_map,linear_repeat,vec2f(hi.x,lo.y),0.).rg;
    let nw=textureSampleLevel(paving_map,linear_repeat,vec2f(lo.x,hi.y),0.).rg;
    let ne=textureSampleLevel(paving_map,linear_repeat,hi,0.).rg;
    return mix(mix(sw,se,right.x),mix(nw,ne,right.x),right.y);
}

// The same aggregate and stains continue through courts, alleys and
// frontages. Break up repairs with worn areas, without a grid of tiles.
fn pavement_ground(at:vec2f,dist:f32,small:vec4f,flecks:vec4f,tuft:vec4f)->vec3f {
    let level=clamp(log2(max(1.,dist*0.064)),0.,8.);
    let grit=street_detail(at/15.1,level).rg;
    let grime=earth_at(1,at,23.,dist);
    let dust=0.50*small.g+0.26*flecks.b+0.24*flecks.r;
    let binder=smoothstep(0.30,0.76,dust+grime.r*0.12);
    let asphalt=vec3f(0.36,0.365,0.38)*(0.84+0.32*grit.r);
    let concrete=vec3f(0.556,0.548,0.52)*(0.79+0.40*grit.g);
    let worn=mix(concrete,asphalt,binder)*(1.+0.148*grime.r+0.11*(tuft.g-0.5));
    return worn*(1.-0.19*smoothstep(0.49,0.72,flecks.a*0.5+small.b*0.5+0.14*grime.r));
}

// Brightness, warmth and slope of one tiling ground material, around zero.
fn earth(kind:i32,at:vec2f,metres:f32)->vec4f {
    let bias=mix(-0.45,0.26,smoothstep(64.,490.,frame.lens.y));
    return textureSampleBias(earth_map,ground_sampler,at/metres,kind,bias)*2.-1.;
}

// The same materials on the lots, where the mip has to be worked out.
fn earth_at(kind:i32,at:vec2f,metres:f32,dist:f32)->vec4f {
    let level=log2(max(1.,frame.fall.y*dist*1024./metres))+0.15;
    return textureSampleLevel(earth_map,linear_repeat,at/metres,kind,level)*2.-1.;
}

// Trace the short grass in the last few metres along the ground. Sample
// stationary strips in two directions. Stems are rooted in world space,
// so even a grazing view ends at paths without a second lawn surface.
fn lawn_strip(at:vec2f,span:vec2f,level:f32,wind:f32)->vec3f {
    let side=sign(span.y);
    let reach=abs(span.y)*20.;
    let front=at.y*side*20.+reach+0.375;
    let row=floor(front);
    var out=vec3f(0.83,0.84,0.80);
    for (var i=5; i>=0; i--) {
        let k=row-f32(i);
        let jitter=fract(k*side*0.61939)*0.75;
        let t=1.-(front-k-jitter)/max(reach,0.01);
        if t>0. && t<1. {
            let x=(at.x+t*(span.x-wind*t))*0.432+k*side*0.3776;
            let uv=vec2f(x,(k*side+t)*0.0625);
            let blade=textureSampleLevel(earth_map,linear_repeat,uv,5,level);
            let a=blade.a;
            let tint=vec3f(0.45,0.50,0.35)*a+vec3f(0.97,0.83,0.91)*blade.r+
                vec3f(0.34,0.13,-0.28)*(blade.g-0.5*a)+vec3f(0.11,0.072,0.08)*blade.b;
            let fade=smoothstep(0.,0.138,t)*(1.-smoothstep(0.85,1.,t))*min(1.,k-row+6.-fract(front));
            out+=(tint-out*a)*fade;
        }
    }
    return out;
}

fn grass_relief(p:vec3f,up:vec3f,dist:f32,city:f32,stem:f32)->vec3f {
    let ray=normalize(frame.eye_time.xyz-p);
    let angle=max(0.13,dot(up,ray));
    let rise=mix(0.115,0.056,city)*(0.91+0.25*stem);
    let span=ray.xz*rise/angle;
    let dir=abs(ray.xz);
    let f=smoothstep(-0.37,0.37,dir.y-dir.x);
    let level=clamp(log2(201.*dist*frame.fall.y),0.,3.);
    let wind=rise*0.24*sin(0.81*p.x-0.56*p.z+1.05*frame.eye_time.w)*frame.weather.w;
    var fore=vec3f(1.);
    var side=vec3f(1.);
    if f>0. { fore=lawn_strip(p.xz,span,level,wind); }
    if f<1. { side=lawn_strip(p.zx,span.yx,level,-0.62*wind); }
    return mix(vec3f(1.),mix(side,fore,f),1.-smoothstep(0.68,0.98,angle));
}

// Mown grass, the same on a lawn as on the verge beside it.
fn mown(at:vec2f,dist:f32)->vec3f {
    let sway=textureSampleLevel(grain,linear_repeat,at/1190.,5.);
    let sward=earth_at(0,at,8.7,dist);
    let clump=earth_at(0,bend(at+(sway.rg-0.5)*170.,vec2f(0.8,0.6)),46.,dist);
    let patches=textureSampleLevel(grain,linear_repeat,at/206.,2.);
    let grass=vec3f(0.237,0.359,0.151)*(0.96+0.108*sward.r+0.065*clump.r+0.13*(patches.r-0.5))*(1.+vec3f(0.08,0.,-0.06)*clump.g);
    return pasture(grass,0.55);
}

struct Cliff { tone:vec2f, lean:vec3f }
// Rock is projected onto the face it belongs to. Its beds stay level around
// a mountain, and a steep wall shows as much detail as a flat summit.
fn cliff(p:vec3f,n:vec3f,dx:vec3f,dy:vec3f,metres:f32)->Cliff {
    let w0=pow(abs(n),vec3f(5.));
    let w=w0/(w0.x+w0.y+w0.z);
    let q=p/metres;
    let a=dx/metres*0.74;
    let b=dy/metres*0.74;
    let x=textureSampleGrad(earth_map,ground_sampler,q.zy,2,a.zy,b.zy)*2.-1.;
    let y=textureSampleGrad(earth_map,ground_sampler,q.xz,2,a.xz,b.xz)*2.-1.;
    let z=textureSampleGrad(earth_map,ground_sampler,q.xy+0.37,2,a.xy,b.xy)*2.-1.;
    return Cliff(x.rg*w.x+y.rg*w.y+z.rg*w.z,
        vec3f(0.,x.a,x.b)*w.x+vec3f(y.b,0.,y.a)*w.y+vec3f(z.b,z.a,0.)*w.z);
}

@fragment fn terrain_fragment(i:Out)->@location(0) vec4f {
    let p=i.world;
    let d=view_distance(p);
    // Climate is sampled in world space. Keep the dark woodland floor beneath
    // the same seeded groves at every geometry LOD, including at survey scale.
    let soil_uv=(clamp(p.xz,vec2f(-5120.),vec2f(5120.))+5124.)/10248.;
    let mapped=textureSampleLevel(soil_map,linear_repeat,soil_uv,0.);
    let beyond=max(abs(p.x),abs(p.z))-5120.;
    let soil=mix(mapped,vec4f(0.,0.,0.5,0.48),smoothstep(0.,246.,beyond));
    let large=textureSample(grain,linear_repeat,p.xz/1730.);
    let small=textureSample(grain,linear_repeat,bend(p.xz,vec2f(0.8,0.6))/206.);
    let flecks=textureSample(grain,linear_repeat,p.xz/27.1);
    let tuft=textureSample(grain,linear_repeat,p.xz/5.7);
    let across=dpdx(p);
    let down=dpdy(p);
    // Three sizes of each material: tufts, clumps, and stands of growth.
    // The largest carries the ground's texture up to planning height.
    // Drifting coordinates keep the tiles from lining up into rows.
    let sway=textureSampleLevel(grain,linear_repeat,p.xz/1190.,5.);
    let drifted=p.xz+(sway.rg-0.5)*170.;
    // Fine sward has a separate, mip-filtered family of bent leaves.
    // The undergrowth is longer and catches light further up its stem.
    let shoots=earth(4,p.xz,3.9);
    let blades=earth(4,bend(p.xz+0.14*(drifted-p.xz),vec2f(0.6,-0.8)),12.9);
    let sward=earth(0,p.xz,5.61);
    let clump=earth(0,bend(p.xz+0.18*(drifted-p.xz),vec2f(0.8,0.6)),18.8);
    let stands=earth(0,bend(drifted,vec2f(0.28,-0.96)),79.1)*(1.-0.75*smoothstep(1800.,6500.,d));
    let gravel=earth(1,p.xz,19.);
    let scree=earth(1,bend(drifted,vec2f(0.6,-0.8)),137.)*(1.-0.6*smoothstep(1500.,5500.,d));
    let duff=earth(3,p.xz,23.);
    let brush=earth(3,bend(drifted,vec2f(0.6,0.8)),121.);
    let glades=textureSample(grain,linear_repeat,bend(p.xz,vec2f(0.6,-0.8))/503.+0.31);
    let carved=textureSample(erosion_map,ground_sampler,(p.xz+5120.)/10240.);
    let wind=textureSample(grain,linear_repeat,bend(p.xz,vec2f(0.96,-0.28))*vec2f(0.0024,0.0065)+large.rg*0.09);
    // The gullies of a hillside, finer than its geometry.
    let inside=1.-smoothstep(-90.,0.,beyond);
    let gully=(carved.b*2.-1.)*inside;
    let shape=normalize(i.normal/max(i.normal.y,0.2)-vec3f(carved.r*2.-1.,0.,carved.g*2.-1.)*2.3*inside);
    let slope=1.-i.normal.y;
    let cut=1.-shape.y;
    let aspect=dot(i.normal.xz,vec2f(0.17,-0.39));
    let moisture=i.tint.w+0.25*(large.r-0.5)+0.41*(small.g-0.5)+0.25*(wind.r-0.49)
        +0.17*(soil.b-0.5)+0.13*aspect+0.065*(flecks.b-0.5)-0.30*gully+0.05*stands.r;
    // Lowland grass follows drainage and the prevailing direction of
    // growth. Reserve warm seed heads for the driest ground.
    let fertile=smoothstep(0.19,0.82,moisture+0.20*(wind.b-0.5));
    let grass=mix(vec3f(0.383,0.437,0.213),vec3f(0.183,0.325,0.149),fertile);
    let stalks=mix(vec3f(0.534,0.457,0.204),vec3f(0.627,0.557,0.315),smoothstep(0.1,0.8,soil.a));
    let gold=0.61*(1.-smoothstep(0.07,0.33,moisture+0.14*(wind.b-0.5)));
    let meadow=mix(grass,stalks,gold);
    let leaf_litter=mix(vec3f(0.288,0.286,0.153),vec3f(0.124,0.23,0.167),smoothstep(0.19,0.78,moisture));
    let grove=soil.r*(0.73+0.27*small.r);
    // Windbreaks and drainage produce patches of dry seed heads in
    // open land. These use the same mip-filtered fields at every LOD.
    let pocket=0.37*(small.g-0.5)+0.31*(flecks.r-0.5)+0.10*(small.b-0.5)+0.12*(wind.g-0.5);
    let growth=moisture+pocket;
    let seed_heads=(1.-smoothstep(0.22,0.415,growth))*(1.-grove);
    let hay=mix(meadow,stalks,seed_heads*0.147);
    let floor_color=pasture(mix(hay,leaf_litter,grove),saturate(growth));

    // Worn earth shows between the clumps on dry ground, on banks, and
    // wherever a slope is too steep to hold its turf.
    let worn=0.045-0.64*growth+1.41*cut+0.24*gully+0.68*(glades.r-0.5)+0.32*(small.r-0.5)-0.25*grove;
    let bare=0.74*smoothstep(0.09,0.25,worn+0.08*scree.r-0.092*clump.r+0.045*gravel.r-0.035*sward.r);
    let loam=mix(vec3f(0.424,0.367,0.272),vec3f(0.548,0.500,0.394),smoothstep(0.2,0.8,soil.a+0.16*scree.g));
    // Aerial views read the swathes of growth and moisture, with less
    // contrast in the fine strands that would sparkle against the roads.
    let survey=smoothstep(73.,715.,d);
    let flow=textureSample(grain,linear_repeat,bend(drifted,vec2f(0.96,0.28))*vec2f(0.006,0.021)+0.19*wind.rg);
    let velvet=0.21*(glades.g-0.5)+0.37*(wind.r-0.5)+0.26*(large.r-0.5);
    let tuft_tone=0.13*sward.r+0.086*clump.r+0.038*stands.r;
    let strands=blades.r*(0.26+0.10*wind.b)+0.17*shoots.r;
    let turf_tone=0.997+tuft_tone*(1.-0.20*survey)+velvet+0.17*(flow.b-0.5)+strands;
    let floor_tone=0.96+0.24*duff.r+0.28*brush.r;
    let warm=0.29*clump.g+0.29*stands.g+0.28*sward.g+0.56*blades.g;
    let sod=floor_color*mix(turf_tone,floor_tone,grove)*(1.+vec3f(0.10,0.02,-0.10)*warm);
    let dirt=loam*(0.86+0.42*gravel.r+0.44*scree.r)*(1.+vec3f(0.07,0.,-0.07)*gravel.g);
    let ground=mix(sod*(1.+vec3f(0.10,0.02,-0.05)*gully),dirt*(1.+0.22*gully),bare);

    // Cliffs and crags.
    let height=p.y+117.*(large.r-0.5)+63.*(small.g-0.5)+26.*stands.r;
    let snow=smoothstep(408.,527.,height+39.*soil.b)*smoothstep(0.56,0.90,shape.y+0.06*scree.r);
    let expose=cut*1.05+slope*0.45+max(height-168.,0.)*0.00115+0.11*gully-0.10*soil.b
        +0.17*(small.g-0.5);
    var rock=0.;
    var stone=vec3f(0.);
    var ledge=vec3f(0.);
    if expose>0.10 {
        let bent=p+vec3f(sway.g-0.5,0.2*(sway.r-0.5),sway.r-0.5)*90.;
        let near=cliff(p,shape,across,down,31.);
        let far=cliff(bent,shape,across,down,173.);
        rock=smoothstep(0.215,0.315,expose+0.075*far.tone.r+0.035*near.tone.r-0.03*clump.r);
        let tone=0.90+0.40*near.tone.r+0.50*far.tone.r+0.34*gully;
        let hue=mix(vec3f(0.545,0.470,0.385),vec3f(0.468,0.470,0.462),smoothstep(0.19,0.747,soil.a+0.10*far.tone.g));
        stone=hue*max(tone,0.16)*(1.+vec3f(0.12,0.01,-0.13)*(far.tone.g+0.5*near.tone.g));
        // Lichen and dust settle on the tops of the ledges.
        stone=mix(stone,floor_color*0.84,0.40*smoothstep(0.72,0.93,shape.y)*(1.-smoothstep(260.,390.,height)));
        ledge=near.lean*0.62+far.lean*0.80;
    }
    let alpine=mix(mix(ground,stone,rock),vec3f(0.824,0.872,0.92)*(0.93+0.05*clump.r+0.05*scree.r),snow);

    // Let deposits build up in sheltered coves. The waterline stays dark
    // and wet, with a discontinuous strip of pale dry sand above it.
    let bank=p.y+1.56*(small.r-0.5)+0.56*(flecks.g-0.5);
    let moisture_edge=1.-smoothstep(0.14,0.97,bank);
    // Open beaches alternate with reaches where turf grows to the water.
    let beach=smoothstep(0.40,0.60,0.66*glades.r+0.34*small.b+0.30*(soil.a-0.5));
    let shore=smoothstep(mix(0.22,0.72,beach),mix(0.92,1.75+soil.a*2.6,beach),bank);
    let silt=mix(vec3f(0.478,0.419,0.324),vec3f(0.752,0.676,0.524),
                 smoothstep(0.15,0.74,soil.a+0.24*(wind.r-0.5)))*(1.-0.40*moisture_edge)
        *(0.93+0.24*gravel.r+0.22*scree.r);
    // Turf ends in a ragged lip where the bank has crumbled away.
    let held=smoothstep(0.34,0.62,shore+0.20*clump.r+0.10*sward.r);
    let dry=mix(silt,alpine,held)*(0.80+0.13*large.g+0.10*wind.g+0.10*small.r);
    // Snow settles into a continuous mantle in open country but breaks up
    // on cliffs, beneath trees, and down to the waterline. Use the existing
    // mipped relief so that a far hillside has the same drifts as a near one.
    let drift=frame.season.w+0.48*(large.g-0.5)+0.36*(small.r-0.5)+0.24*(flecks.g-0.5)
        +0.12*(tuft.a-0.5)+0.27*(soil.b-0.5)-0.35*grove+0.13*smoothstep(45.,361.,height);
    let powder=smoothstep(0.22,0.824,drift)*smoothstep(0.58,0.946,i.normal.y)
        *smoothstep(0.18,1.54,bank)*saturate(frame.season.w*3.);
    let frost=vec3f(0.808,0.859,0.918)*(0.747+0.188*small.g+0.17*wind.b+0.086*tuft.g+0.05*clump.r+0.04*sward.r);
    // Read one continuous substrate, including between neighbouring
    // lots and outside the town. No lawn geometry, per-lot tint or UVs.
    let city=block_surface(p.xz)*step(beyond,0.);
    let tended=city.g*held*(1.-rock);
    let wear=0.24*(flecks.g-0.5)+0.09*(tuft.b-0.5)+0.13*gravel.r;
    let town=smoothstep(0.15,0.84,city.r+wear*city.r*(1.-city.r)*4.);
    var turfed=dry;
    // The same distribution field plants the woodland and locates its
    // understorey. Rocks, dunes, paving and tended lawns take precedence.
    let closed=smoothstep(520.,2820.,d/frame.raster.w)*smoothstep(0.12,0.79,grove)*held*(1.-rock);
    if closed>0. {
        let pine=saturate(0.62-0.62*moisture+height*0.0019+0.91*(wind.r-0.5));
        let leaf=mix(vec3f(0.279,0.358,0.16),vec3f(0.15,0.247,0.185),pine);
        let shade=mix(leaf,fall_stand(p.xz)*0.73,frame.season.y*(1.-pine)*0.74);
        let filtered=shade*(0.83+0.63*brush.r+0.45*duff.r+0.37*glades.r);
        turfed=mix(dry,filtered,0.76*closed*(1.-frame.season.z));
    }
    // The verges retain the local soil, hue, moisture and seasonal
    // changes. Short grass just has fewer bare spots and seed heads.
    let lawn=mix(vec3f(0.293,0.376,0.157),vec3f(0.178,0.318,0.144),smoothstep(0.10,0.83,moisture));
    let cut_grass=pasture(mix(grass,lawn,0.81),saturate(growth+0.11));
    // A roller turns the short grass over on alternate runs. Follow
    // the contours across neighbouring yards and fade on rough ground.
    let rows=sin(dot(p.xz,vec2f(1.21,1.67))+1.5*glades.g+0.21*wind.b);
    let mown_light=(smoothstep(-0.45,0.45,rows)-0.5)*(1.-smoothstep(212.,710.,d));
    let cut_tone=1.+tuft_tone*0.69+0.58*velvet+0.084*(flow.r-0.5)+0.084*mown_light;
    let short=cut_grass*(cut_tone+0.34*shoots.r+0.075*blades.r)*(1.+vec3f(0.13,0.02,-0.16)*(warm+shoots.g));
    turfed=mix(turfed,short,tended*0.957);
    let close=(1.-smoothstep(11.,32.,d/frame.raster.w))*held*(1.-max(rock,max(bare,grove)));
    if close>0. && town<1. {
        turfed*=mix(vec3f(1.),grass_relief(p,i.normal,d,tended,tuft.g),close);
    }
    if town>0. {
        turfed=mix(turfed,pavement_ground(p.xz,d,small,flecks,tuft),town);
    }
    let albedo=mix(turfed*(1.-frame.air.y*0.128),frost,powder*(1.-0.45*town));
    let fibres=mix(0.31*blades.ba+0.16*shoots.ba,0.23*shoots.ba+0.065*blades.ba,tended);
    let bumps=mix(fibres+sward.ba*0.116+clump.ba*0.097+stands.ba*0.029,gravel.ba*0.34+scree.ba*0.44,bare)
        +(duff.ba*0.25+brush.ba*0.36)*grove;
    let sand=(1.-held)*(gravel.ba*0.2+scree.ba*0.15);
    let grasses=vec3f(bumps.x,0.,bumps.y)*held*(1.-0.90*town)*(1.-0.41*survey)+vec3f(sand.x,0.,sand.y);
    let n=normalize(shape+mix(grasses*(1.-0.34*tended),ledge,rock*held)*(1.-0.62*max(powder,snow)));
    let ao=clamp(1.-soil.g*0.89-0.14*grove+0.34*min(gully,0.),0.35,1.);
    let rough=mix((0.89-0.47*moisture_edge)*(1.-0.255*frame.air.y),0.69,powder);
    let metres=max(0.12,fwidth(beyond));
    if i.size.w<0. {
        // Preserve the horizon when orbiting. In survey view, mute the
        // surrounding country and trace the buildable boundary in mint.
        let sea=i.tint.w<0.;
        var landscape=lit(p,n,albedo,rough,0.,ao,vec3f(0.));
        if sea {landscape=water(p,d).rgb;}
        let sky=sky_color(normalize(p-frame.eye_time.xyz));
        let distant=mix(atmosphere(landscape,d,p.y),sky,smoothstep(7500.,32700.,d));
        let survey=smoothstep(950.,7050.,frame.lens.y);
        let luma=dot(landscape,vec3f(0.21,0.72,0.07));
        let shade=vec3f(0.022,0.054,0.083)*(0.34+0.66*brightness())+sqrt(luma)*vec3f(0.114,0.146,0.168);
        let pale=mix(landscape,shade,0.93);
        var region=mix(distant,pale,survey);
        region=mix(region,shade*0.67,frame.params.y*0.58);
        let dash=step(0.33,fract((p.x+p.z+5120.)/160.));
        let line=(1.-smoothstep(0.45,1.8,beyond/metres))*mix(0.20,0.81,dash);
        region=mix(region,vec3f(0.49,0.95,0.78),line*max(survey,0.75*frame.params.z));
        return vec4f(finish(region).rgb,select(1.,0.25,sea));
    }
    canyon=town*0.55;
    var c=lit(p,n,albedo,rough,0.,ao,vec3f(0.));
    // A thin, moving wash reaches onto the bank itself. No second
    // surface sits on the sand, even when seen from street level.
    if p.y>=0. && p.y<0.38 && d<1800. {
        let shore_uv=clamp((p.xz+5120.)/10240.,vec2f(0.0008),vec2f(0.9992));
        let open=textureSampleLevel(current_map,linear_repeat,shore_uv,0.).a;
        let shade=(0.51+0.49*sun_shadow(p,vec3f(0.,1.,0.)))*sunlight_at(p);
        let wet=wash_at(p.xz,-p.y,open,d,shade);
        c=mix(c,wet,(1.-smoothstep(0.,0.38,p.y))*(1.-smoothstep(900.,1800.,d)));
    }
    if frame.params.z>0. {
        // The building grid. Bolder lines every 64 m still read from higher up.
        let fine=grid_line(p.xz/8.)*0.30*(1.-smoothstep(330.,900.,d));
        let bold=grid_line(p.xz/64.)*0.30*(1.-smoothstep(1500.,3400.,d));
        c=mix(c,vec3f(0.78,0.91,1.),max(fine,bold)*frame.params.z);
    }
    return finish(atmosphere(data_color(c,p,i.tag),d,p.y));
}

fn grid_line(p:vec2f)->f32 {
    let lines=abs(fract(p-0.5)-0.5)/max(fwidth(p),vec2f(0.0001));
    return 1.-smoothstep(0.15,1.15,min(lines.x,lines.y));
}

// The bed and the bank share a material across the geometric water
// plane. Depth is negative on dry land, so the actual waterline can lap
// past a triangle edge and retreat with the next wave.
fn wash_at(xz:vec2f,depth:f32,open:f32,dist:f32,shade:f32)->vec3f {
    let t=frame.eye_time.w;
    let level=max(0.,log2(max(1.,dist/48.)));
    let along=textureSampleLevel(grain,linear_repeat,xz/171.,2.).r;
    let small=textureSampleLevel(grain,linear_repeat,xz/19.,level).gb;
    let sand=textureSampleLevel(earth_map,linear_repeat,xz/18.,1,level).rg*2.-1.;
    let swell=0.5+0.5*sin(t*0.72+along*21.);
    let top=-0.014+open*(0.04+0.18*swell)+0.25*(small.x-0.5)+0.095*sand.y+0.05*sin(1.3*t+small.x*17.);
    let edge=depth+top;
    let wet=smoothstep(-0.065,0.066,edge);
    let foam=(0.19+0.81*open)*smoothstep(0.39,0.62,small.y)*(1.-smoothstep(0.012,0.094,abs(edge)));
    let silt=vec3f(0.30,0.253,0.181)*(0.96+0.36*sand.x);
    let tint=mix(silt,0.65*silt+vec3f(0.11,0.16,0.19),wet)+foam*0.31;
    return tint*(0.15+0.87*brightness()*shade);
}

// Use the same diagonal as the terrain triangles and Land::sample. Shore
// foam and water absorption should track the physical edge of the bank.
fn water_depth(p:vec2f)->f32 {
    let bed=terrain_at(p).x;
    return mix(max(0.,-bed),8.,smoothstep(0.,18.,max(abs(p.x),abs(p.y))-5120.));
}

// One transient circular wave per jittered cell, in metres. Only close
// puddles and open water need to resolve individual impacts.
fn impact(xz:vec2f,t:f32)->vec2f {
    let uv=bend(xz,vec2f(0.8,0.6))*1.55;
    let tile=floor(uv);
    let r=hash2(tile);
    let phase=fract(t*(1.52+0.56*r)+13.4*r);
    let delta=fract(uv)-0.5+vec2f(r-0.5,fract(r*31.734)-0.5)*0.44;
    let radius=length(delta);
    let edge=radius-0.24*phase;
    let amp=(1.-smoothstep(0.007,0.056,abs(edge)))*phase*(1.-phase);
    return delta*(0.68*amp*clamp(edge*64.,-1.,1.)/max(radius,0.026));
}

// Slope of the water and its mean square, from tiles `metres` wide.
fn waves(layer:i32,at:vec2f,metres:f32,pixel:f32)->vec4f {
    let level=log2(max(1.,pixel*512./metres));
    let s=textureSampleLevel(wave_map,linear_repeat,at/metres,layer,level);
    return vec4f(s.rgb*2.-1.,s.a);
}
struct Slope { lean:vec2f, square:f32 }
fn join(a:Slope,w:vec4f,turn:vec2f,amount:f32)->Slope {
    return Slope(a.lean+bend(w.xy,turn)*amount,a.square+w.w*amount*amount);
}

// Water shares the world attachment with opaque materials. Values below
// 0.5 encode the reflected ray's change in elevation for the composite.
fn water(p:vec3f,dist:f32)->vec4f {
    let t=frame.eye_time.w;
    let v=normalize(frame.eye_time.xyz-p);
    let depth=water_depth(p.xz);
    let map=textureSampleLevel(current_map,linear_repeat,clamp((p.xz+5120.)/10240.,vec2f(0.0008),vec2f(0.9992)),0.);
    let flow=(map.rg*2.-1.-0.0039)*2.2;
    let speed=length(flow);
    // One pixel covers more water at a shallow angle, mostly away from us.
    let pixel=frame.fall.y*dist*inverseSqrt(clamp(v.y,0.05,1.))*1.15;
    let storm=max(frame.weather.w,0.42*frame.weather.y);
    let open=smoothstep(0.02,1.,map.a);
    // Gusts wander over the surface and leave calm slicks between them.
    let blow=vec2f(0.89,0.456);
    let gusts=textureSampleLevel(grain,linear_repeat,(p.xz-blow*t*5.2)/870.,2.).r*0.6
        +textureSampleLevel(grain,linear_repeat,(bend(p.xz,vec2f(0.6,0.8))-blow.yx*t*3.7)/310.,2.5).g*0.4;
    let gust=smoothstep(0.36,0.64,gusts);
    let calm=mix(0.42+0.75*gust,1.45,storm)*(1.-0.45*frame.season.z);
    // Wind waves cross each other. Their longest reach the open sea only.
    var s=Slope(vec2f(0.),0.);
    let downwind=vec2f(blow.x,-blow.y);
    let q=bend(p.xz,downwind);
    let shallow=smoothstep(0.05,1.6,depth);
    let crests=waves(0,q-vec2f(2.3*t,0.),43.,pixel);
    s=join(s,crests,blow,0.33*calm*(0.55+0.45*open)*shallow);
    let turned=vec2f(0.921,0.390);
    let across=waves(0,bend(q,turned)-vec2f(1.45*t,7.),17.3,pixel);
    s=join(s,across,bend(blow,vec2f(turned.x,-turned.y)),0.36*calm);
    let swell=waves(0,bend(q,vec2f(0.955,-0.296))-vec2f(5.6*t,31.),211.,pixel);
    s=join(s,swell,bend(blow,vec2f(0.955,0.296)),0.30*open*(0.7+0.9*storm)*shallow);
    // The current carries its own eddies. Two copies take turns, each
    // drifting for a few seconds before it starts again unseen.
    let shift=textureSampleLevel(grain,linear_repeat,p.xz/390.,3.).b;
    let turn=fract(vec2f(t/7.+shift,t/7.+shift+0.5));
    let share=1.-abs(2.*turn.x-1.);
    let a=p.xz-flow*(turn.x-0.5)*7.;
    let b=p.xz-flow*(turn.y-0.5)*7.+vec2f(37.,61.);
    let run=smoothstep(0.05,1.3,speed);
    let fine=mix(waves(1,b,12.7,pixel),waves(1,a,12.7,pixel),share);
    let broad=mix(waves(1,b,49.,pixel),waves(1,a,49.,pixel),share);
    s=join(s,fine,vec2f(1.,0.),0.10+0.21*run);
    s=join(s,broad,vec2f(1.,0.),0.05+0.24*run);
    // Slicks and lines of froth drawn out along the current.
    var streak=0.;
    if speed>0.05 {
        let way=flow/speed*4.6;
        let mip=max(0.,log2(max(1.,pixel*512./88.)));
        for(var i=-1;i<=1;i++) {
            let off=way*f32(i);
            streak+=mix(textureSampleLevel(grain,linear_repeat,(b+off)/88.,mip).g,
                textureSampleLevel(grain,linear_repeat,(a+off)/88.,mip).g,share);
        }
        streak=(streak/3.-0.5)*run;
    }
    var lean=s.lean*(1.-0.55*streak);
    var froth=0.;
    // Read each active wake once. Their foam and slopes combine on the
    // same surface even below two rows of supports on adjacent spans.
    if dist<1300. {
        let cell=vec2u(clamp((p.xz-wakes.grid.xy)*wakes.grid.z,vec2f(0.),vec2f(15.)));
        let piers=wakes.cells[cell.y*16u+cell.x];
        for(var j=0u;j<4u;j++) {
            var mask=piers[j];
            while mask!=0u {
                let id=countTrailingZeros(mask)+32u*j;
                mask=mask & (mask-1u);
                let base=wakes.piers[id].basis;
                let pier=wakes.piers[id].shape;
                let e=bend(p.xz-base.xy,base.zw);
                if pier.w==0. || abs(e.x)>=0.5*pier.z || abs(e.y)>0.5*pier.y+0.23*pier.z+1. {continue;}
                // A cushion of water in front of the pier, a pair of shoulders that
                // open downstream, and churned water in its lee.
                let body=pier.xy*0.5;
                let nose=-0.5*pier.z+2.5;
                let x=e.x-nose;
                let side=abs(e.y)-body.y;
                let after=max(x-2.*body.x,0.);
                let tail=pier.z-2.*body.x-2.5;
                let taper=1.-smoothstep(0.23*pier.z-0.5,0.23*pier.z+0.95,side);
                let fade=(1.-smoothstep(0.1,1.,after/tail))*smoothstep(0.,2.2,e.x+0.5*pier.z)*taper*(1.-smoothstep(975.,1300.,dist));
                let churn=0.58+0.46*fine.z+0.86*(textureSampleLevel(grain,linear_repeat,(p.xz-flow*t*0.6)/9.,max(0.,log2(pixel*50.))).r-0.5);
                let sway=0.9*(textureSampleLevel(grain,linear_repeat,(p.xz-flow*t*0.5)/23.,2.).g-0.5)*min(after,6.);
                let arm=abs(side-0.4-0.20*max(x,0.)+sway);
                let shoulders=(1.-smoothstep(0.1,0.7+0.035*max(x,0.),arm))*step(-0.6,x);
                let lee=(1.-smoothstep(-2.2,0.7,side))*smoothstep(body.x,2.*body.x,x)*(1.-smoothstep(0.,0.45,after/tail));
                let bow=1.-smoothstep(0.3,1.7,length(vec2f(min(x,0.),max(side,0.))));
                froth=max(froth,fade*(0.72*shoulders*smoothstep(0.20,0.84,churn)*(1.-0.55*after/tail)+0.27*lee*smoothstep(0.32,0.94,churn)
                +0.61*bow*smoothstep(0.23,0.78,churn))*mix(0.35,1.,smoothstep(0.12,1.1,pier.w)));
                let way=flow/max(speed,0.08);
                lean+=fade*(shoulders*bend(vec2f(0.10,0.16*sign(e.y)),way)+lee*fine.xy*0.35);
            }
        }
    }
    if frame.weather.y>0. && dist<76. {
        lean+=impact(p.xz,t)*(1.-smoothstep(19.,76.,dist))*frame.weather.y;
    }
    // Roughness which the pixel can no longer show as separate waves.
    let hidden=max(0.,s.square-dot(s.lean,s.lean));
    let n=normalize(vec3f(-lean.x,1.,-lean.y));
    let angle=clamp(dot(n,v),0.,1.);
    let grazing=clamp(mix(angle,v.y,0.35)+0.55*sqrt(hidden),0.,1.);
    let fresnel=0.022+0.90*pow(1.-grazing,4.6);
    // Mirror the sky in a calmer surface, or the image breaks into specks.
    let mirror=normalize(vec3f(-lean.x*0.55,1.,-lean.y*0.55));
    var r=reflect(-v,mirror);
    r.y=abs(r.y)+0.02;
    let day=brightness();
    let transmission=exp(-vec3f(0.92,0.44,0.40)*depth/max(0.70,angle));
    // The bed shows through the first metres: pale sand, then weed.
    let level=max(0.,log2(max(1.,dist/48.)));
    let bed_uv=(p.xz-v.xz*min(depth,3.)*0.55-lean*min(depth,1.6)*2.4)/61.;
    let bed=textureSampleLevel(earth_map,linear_repeat,bed_uv,1,max(0.,level+0.4)).rg*2.-1.;
    let weed=smoothstep(0.45,0.63,textureSampleLevel(grain,linear_repeat,p.xz/143.,level).r+0.09*bed.r);
    // Sunlight gathers under the crests in the shallows.
    let caustic=smoothstep(0.05,0.55,across.z+0.6*fine.z)*(1.-smoothstep(0.7,2.6,depth))*(1.-smoothstep(130.,420.,dist));
    let shallows=mix(vec3f(0.330,0.305,0.205),vec3f(0.105,0.168,0.098),weed*smoothstep(0.15,1.1,depth))
        *(0.90+0.34*bed.r+0.42*caustic);
    // Rivers carry silt and run green. The sea is clear and blue.
    let deep=mix(vec3f(0.021,0.090,0.092),vec3f(0.010,0.070,0.102),open)*(0.92+0.20*gust+0.28*streak);
    let bottom=mix(deep,shallows,transmission)*(1.+vec3f(0.39,0.11,-0.12)*frame.season.x
        +vec3f(-0.24,-0.11,0.07)*frame.season.z);
    let cloud=textureSampleLevel(grain,linear_repeat,cloud_uv(p,r),2.2).r;
    let reflected=mix(sky_color(r),mix(vec3f(0.021,0.036,0.051),horizon()*1.18,day),
        0.62*smoothstep(0.44,0.70,cloud+frame.weather.x*0.147)*smoothstep(0.05,0.36,r.y));
    // The sun spreads into a path of light as the waves become too small.
    let half_way=normalize(v+frame.sun.xyz);
    let slope=half_way.xz/max(half_way.y,0.05)+lean;
    let width=0.0011+hidden*0.55;
    let glint=min(exp(-dot(slope,slope)/(2.*width))*0.0019/width,2.6)*(0.25+fresnel*3.);
    // Shore. A river laps in one thin thread. On an exposed coast rollers
    // steepen over the shelf, break, and run up the beach.
    let tatter=textureSampleLevel(grain,linear_repeat,p.xz/33.+t*vec2f(0.004,-0.003),level*0.8);
    let lace=textureSampleLevel(grain,linear_repeat,(p.xz+tatter.rg*7.)/11.3-t*vec2f(0.006,0.004),level).r;
    let reach=depth+0.30*(tatter.r-0.5)+0.05*sin(t*0.9+tatter.g*19.);
    var foam=(1.-smoothstep(0.015,0.12,abs(reach-0.07)))*smoothstep(0.40,0.66,lace)*0.42;
    if open>0.01 && depth<5. {
        let along=textureSampleLevel(grain,linear_repeat,p.xz/171.,2.).r;
        let phase=depth*0.62+along*2.6+t*0.115;
        let roll=fract(phase);
        let strength=hash2(vec2f(floor(phase),3.));
        let face=smoothstep(0.,0.07,roll)*(1.-smoothstep(0.10,0.62,roll));
        let height=open*(0.45+0.4*strength+0.5*storm);
        let breaking=1.-smoothstep(1.1+2.2*height,2.0+3.2*height,depth);
        let torn=smoothstep(0.30+0.55*roll,0.52+0.55*roll,0.55*lace+0.45*tatter.b+0.13*height);
        foam=max(foam,face*breaking*torn*min(1.,height*1.6));
        // A thin sheet runs up the sand and slides back.
        let wash=(1.-smoothstep(0.02,0.30,depth-0.12*sin(t*0.72+along*21.)))*smoothstep(0.34,0.60,lace);
        foam=max(foam,wash*0.75*open);
    }
    foam*=mix(1.,0.55,smoothstep(500.,2600.,dist));
    // Froth gathers along the slicks, and whitecaps in a strong wind.
    foam+=0.17*smoothstep(0.17,0.32,streak)*smoothstep(0.45,0.66,lace);
    let caps=smoothstep(0.52-0.30*storm,0.95-0.28*storm,crests.z*0.6+across.z*0.4+0.30*gust);
    foam+=caps*(0.06*open*gust+0.55*storm*(0.35+0.65*open))*smoothstep(0.35,0.6,lace);
    foam=clamp(foam+froth,0.,1.);
    // The pattern on the bed shifts through the rippled surface.
    let light=lean*min(1.65,depth)*1.3;
    let shade=(0.51+0.49*sun_shadow(p+vec3f(light.x,0.,light.y),n))*sunlight_at(p);
    let lift=1.+0.9*dot(-lean,frame.sun.xz)+0.10*(crests.z+broad.z);
    let scatter=bottom*(0.093+day*0.93*max(lift,0.2))*mix(shade,0.69,frame.weather.x*0.79);
    var surface=mix(scatter,reflected,fresnel)+glint*vec3f(1.25,1.10,0.926)*day*shade;
    surface=mix(surface,vec3f(0.52,0.57,0.57)*(0.07+0.93*day*shade),foam*0.86);
    if frame.season.z>0. && depth<3. {
        // Keep moving channels open. The shallows have a fixed, ragged
        // collar of thin ice, denser and whiter where the bed is visible.
        let bank=textureSampleLevel(grain,linear_repeat,p.xz/51.,level);
        let edge=depth+1.78*(bank.r-0.5)+0.69*(bank.b-0.5)+0.7*run+0.9*open;
        let ice=(1.-smoothstep(0.43,1.67,edge))*smoothstep(0.28,0.98,frame.season.z);
        let slush=vec3f(0.407,0.535,0.637)*(0.52+bank.g*0.36+bank.r*0.42)*(day+0.103);
        surface=mix(surface,slush,ice);
        if ice>0.54 {return vec4f(surface,1.);}
    }
    // A shallow film thins to the saturated colour of the bank.
    if depth<0.28 && dist<1800. {
        let wet=wash_at(p.xz,depth,map.a,dist,shade);
        surface=mix(surface,wet,(1.-smoothstep(0.,0.28,depth))*(1.-smoothstep(900.,1800.,dist)));
    }
    let pitch=clamp((r.y-v.y)*0.36,-0.15,0.15)*(1.-0.6*foam);
    return vec4f(surface,0.25+pitch*1.6);
}

// Broken skyline and sky bands in glazing at close range.
fn glass_reflection(r:vec3f)->vec3f {
    let h=atan2(r.z,r.x)*8.5;
    let silhouette=fract(sin(floor(h)*11.46)*823.53);
    let sky=smoothstep(0.10,0.13,r.y-silhouette*0.34);
    let band=0.27+0.24*silhouette+0.29*abs(fract(r.y*19.)-0.5);
    return mix(vec3f(0.48,0.50,0.53)*band,vec3f(0.63,0.79,0.94),sky);
}

fn hash2(x:vec2f)->f32 {
    let p=fract(vec3f(x.xyx)*vec3f(0.1031,0.1030,0.0973));
    let q=p+dot(p,p.yzx+33.33);
    return fract((q.x+q.y)*q.z);
}

// Four pairs of painted surfaces and freestanding fittings per use.
// The index is the four-bit room code in the editable plan (plans.rs).
fn room_suite(id:u32)->u32 {
    // Hall, stairs, living room, kitchen, dining, bedroom, study,
    // office and meeting space. Balcony doors open into a living room.
    switch id {
        case 5u,11u: {return 0u;}
        case 6u: {return 1u;}
        case 7u: {return 2u;}
        case 8u: {return 3u;}
        case 10u: {return 4u;}
        case 13u: {return 5u;}
        case 15u: {return 6u;}
        default: {return 7u;}
    }
}

// Intersect the viewing ray with the actual bay. Clip the second plane
// against the first surface (including the floor) before compositing.
fn interior(uv:vec2f,ray:vec3f,dims:vec2f,r:f32,seed:f32,retail:bool,use_id:u32,spread:f32)->vec4f{
    let depth=select(4.3,6.4,retail);
    let rd=ray/vec3f(dims,depth);
    let side=select(uv,1.-uv,rd.xy>vec2f(0.))/max(abs(rd.xy),vec2f(0.0001));
    let back=1./max(0.0001,rd.z);
    let t=min(back,min(side.x,side.y));
    let hit=clamp(vec3f(uv,0.)+t*rd,vec3f(0.),vec3f(1.));
    let is_side=side.x<back && side.x<side.y;
    let is_horizontal=side.y<back && side.y<side.x;
    let coord=select(hit.x,hit.z,is_side);
    let warm=mix(vec3f(0.68,0.58,0.49),vec3f(0.59,0.70,0.78),r);
    let suite=room_suite(use_id);
    let slot=suite*8u+min(u32(r*4.),3u)*2u;
    let lod=clamp(log2(max(0.5,spread*117.)/max(0.35,ray.z)),0.,2.38);
    let detail=select(1.-smoothstep(0.031,0.068,spread),0.,retail || use_id==9u || use_id==14u);
    let office=suite==5u || suite==6u;
    let mirror=seed<0.5;
    var room=warm*(0.84-0.32*hit.z);
    var lamp=0.;
    if is_horizontal {
        let metres=vec2f(hit.x*dims.x,hit.z*depth);
        let px=max(0.003,spread*max(dims.x,dims.y)/max(0.24,abs(ray.y)));
        if ray.y>0. {
            let grid=max(strips(metres.x,0.75,0.018,px),strips(metres.y,0.75,0.018,px));
            room=vec3f(0.773,0.754,0.698)*(1.-0.27*grid);
            let light=cover(abs(hit.x-0.5)*dims.x-0.54,px)*strips(metres.y+0.91,2.25,0.4,px);
            lamp=select(0.,light,office || retail);
        } else {
            let boards=strips(metres.x,0.21,0.01,px);
            let floor=select(vec3f(0.52,0.347,0.218),vec3f(0.389,0.412,0.431),office);
            room=floor*(1.-0.214*boards)*(0.92-0.33*hit.z);
            let rug=cover(abs(hit.x-0.5)-0.34,spread)*cover(abs(hit.z-0.54)-0.262,spread);
            if suite==0u || suite==3u {room=mix(room,vec3f(0.37,0.243,0.173),rug);}
        }
    } else {
        let edge=min(min(coord,1.-coord),min(hit.y,1.-hit.y));
        if detail>0. {
            let u=select(coord,1.-coord,mirror!=(is_side && ray.x<0.));
            // A passage on one return, wall art on the other. In an
            // office the passage becomes a glazed partition. Keep the
            // focal piece (the bed, stove, etc.) on the back wall only.
            let passage=mirror!=(ray.x<0.);
            let office_wall=select(33u,34u,passage)+min(3u,u32(seed*4.))*4u;
            let house_wall=select(2u+min(3u,u32(seed*4.))*4u,56u+(slot&6u),passage);
            let side_slot=select(house_wall,office_wall,office);
            let slot_id=select(slot,side_slot,is_side);
            let sheet=select(3,2,is_side && (office || !passage));
            let ink=room_panel(slot_id,vec2f(u,hit.y),lod,sheet);
            let bright=select(0.768,0.776,is_side)*(1.-0.29*hit.z);
            let corner=0.71+0.29*smoothstep(0.,0.062,edge);
            room=mix(room,ink.rgb*bright*corner,detail);
        }
        if use_id==4u && hit.y<floor(coord*12.)*0.059+0.12 {
            room=vec3f(0.268,0.207,0.139)*(1.-0.32*strips(hit.y,0.059,0.008,spread));
        }
    }
    let distance_m=select(0.97+0.71*seed,1.5+0.72*seed,office);
    if detail>0. && t*ray.z>distance_m {
        var at=uv+rd.xy*(distance_m/max(0.0001,ray.z));
        if mirror {at.x=1.-at.x;}
        let near=room_panel(slot+1u,at,lod,3)*detail;
        room=room*(1.-near.a)+near.rgb*0.887;
        lamp*=1.-near.a;
    }
    if seed>0.71 && !retail {
        let rolled=1.-(seed-0.69)*1.88;
        let textile=1.-0.22*strips(uv.y,0.019,0.004,spread);
        let blind=cover(rolled-uv.y,spread);
        room=mix(room,mix(warm,vec3f(0.95),0.39)*textile,blind);
        lamp*=1.-blind;
    }
    return vec4f(room,lamp);
}

// Distance across the seat and height above the window sill.
fn vehicle_seat(seat:f32,y:f32)->f32 {
    let head=length(max(vec2f(seat-0.017,abs(y-0.508)*0.41-0.013),vec2f(0.)));
    let back=max(seat*0.41,(y-0.34)*0.45+seat*seat*2.3);
    return smoothstep(0.026,0.058,min(head,back));
}

// Apparent depth behind the existing opaque shell. The view shifts the
// seats relative to the frame while the seals and blades stay on the glass.
fn vehicle_glass(body:vec3f, h:f32, edge:f32, screen:bool, bus:bool, fleet:f32,
                 n:vec3f, look:vec3f, sky:vec3f, fine:f32)->vec4f {
    let grazing=1.-saturate(dot(n,look));
    let side=abs(body.x);
    let shade=smoothstep(0.72,0.97,h);
    let open=smoothstep(0.08,0.44,h)*(1.-0.62*shade);
    var cabin=vec3f(0.044,0.057,0.066)+vec3f(0.16,0.185,0.195)*open;
    let shift=dot(look.xz,vec2f(-n.z,n.x));
    var glow=0.;
    if bus {
        let row=floor(body.z*8.+0.5);
        let bay=body.z*8.+0.5-row;
        let rail=select(abs(bay-0.26)<0.015,abs(body.x-0.055)<0.008,screen);
        let deck=smoothstep(0.08,0.76,h);
        // Stagger the seat backs, with gaps at the boarding and exit doors.
        let stagger=fract(row*0.382+fleet)-0.5;
        let door=body.x>0. && (row== -3. || row==1.);
        let seat=select(abs(bay-0.56+stagger*0.21+shift*0.1)*0.47,
                        abs(select(abs(body.x)-0.197,body.x+0.197,body.z<0.)+shift*0.116),screen);
        let y=h*1.22+select(stagger*0.216+select(0.,0.237,stagger>0.29),select(0.16,0.,body.z<0.),screen);
        let clear=mix(1.,vehicle_seat(seat,y),select(fine,0.,door));
        cabin*=select(0.51+0.49*clear,0.25,rail);
        glow=(1.-brightness())*(0.15+0.85*deck)*(1.-shade*0.64)*select(0.136,0.039,screen);
        glow*=select(0.37+0.63*clear,0.08,rail);
    } else if fine>0. {
        let x=body.x+sign(body.z)*shift*0.34;
        let seat=select(abs(fract(body.z*4.25+0.51+shift*0.26)-0.5)*0.57,abs(abs(x)-0.204),screen);
        let y=h+look.y*0.51+fleet*0.096+select(0.057,0.,x<0.);
        cabin*=1.-0.56*fine*(1.-vehicle_seat(seat,y));
    }
    let tint=0.12+0.32*grazing*grazing+0.073*h+0.052*fleet;
    let glare=1.-smoothstep(0.036,0.235,abs(shift*1.33+h*0.19+body.x*0.67-0.22));
    var glass=cabin+sky*(tint+glare*0.082);
    if screen && body.z<0. && fine>0. {
        let blade=fract(body.x*2.63)-0.5;
        let angle=select(0.081+fleet*0.055,0.26,bus);
        let wiper=max(abs(blade)-0.39,abs(h-select(0.107,0.168,bus)-blade*angle)-0.005);
        let mirror=max(side-0.049,abs(h-0.852)*0.4-0.012);
        let mount=max(side-0.006,0.855-h);
        let ink=select(min(wiper,min(mount,mirror)),wiper,bus);
        glass*=1.-0.71*fine*(1.-smoothstep(0.,0.009,ink));
    }
    let seal=smoothstep(0.007,0.015,min(edge,min(h,1.-h)*0.37));
    return vec4f(mix(vec3f(0.049,0.06,0.07),glass,seal),glow*seal);
}

// Group the six digits into two runs. Screen-sized ink fades to a neutral
// plate before the 3 x 5 cells become smaller than a pixel.
fn vehicle_plate(uv:vec2f, fleet:f32, pixel:f32)->vec3f {
    let border=max(abs(uv.x),abs(uv.y));
    let paper=select(vec3f(0.885,0.9,0.882),vec3f(0.923,0.782,0.487),fleet<0.29);
    var col=paper*mix(1.,0.27,smoothstep(0.86,0.98,border));
    if pixel<0.032 {
        let fade=smoothstep(0.012,0.032,pixel);
        if uv.x< -0.77 {col*=mix(vec3f(0.227,0.471,0.68),vec3f(1.),fade);}
        let across=(uv.x+0.744)*15.25;
        let at=vec2f(across-step(12.,across),2.5-4.15*uv.y);
        if all(at>=vec2f(0.)) && all(at<vec2f(23.,5.)) {
            let digits=array<u32,10>(0x7b6fu,0x749au,0x73e7u,0x79e7u,0x49edu,
                                     0x79cfu,0x7bcfu,0x24a7u,0x7befu,0x79efu);
            let index=(u32(fleet*991751.)>>(u32(at.x)/4u*3u))%10u;
            let x=u32(at.x)%4u;
            let ink=x<3u && (digits[index] & (1u<<(3u*u32(at.y)+x)))!=0u;
            if ink {col*=mix(0.14,1.,fade);}
        }
    }
    return col;
}

// q is the signed position within a tapered light unit. Keep the lens
// darker than the projector at night. The road beam is a separate pass.
fn vehicle_lens(q:vec2f, rim:f32, aspect:f32, front:bool, single:bool, fine:f32, lights:f32)->vec4f {
    let frame_mask=1.-smoothstep(0.492,0.986,rim);
    var glass=vec3f(0.819,0.045,0.024);
    var power=0.041+1.72*lights;
    if front {
        let centres=select(abs(q.x)-0.31,q.x+0.15,single);
        let optic=length(vec2f(centres*aspect,q.y+0.048))*select(1.16,1.,single);
        let bulb=1.-smoothstep(0.095,0.78,optic);
        let ring=1.-smoothstep(0.048,0.18,abs(optic-0.661));
        let strip=1.-smoothstep(0.047,0.175,abs(q.y-select(-0.591,0.553,single)));
        let silver=0.376+0.526*bulb+0.33*ring+0.41*strip+0.061*q.y;
        glass=vec3f(0.90,0.947,1.)*mix(0.89,silver,fine);
        power=mix(0.179+1.65*lights,0.098+0.297*bulb+lights*(0.46+2.68*bulb+1.46*strip),fine);
    } else {
        let line=min(abs(q.y-0.464),max(abs(q.x-0.59)*1.7,q.y-0.46));
        let bar=1.-smoothstep(0.061,0.216,line);
        glass*=mix(0.95,0.73+0.41*bar,fine);
        power=mix(power,0.042+0.125*bar+(1.09+1.22*bar)*lights,fine);
    }
    if q.x>0.641 && q.y> -0.18 {
        glass=vec3f(1.,0.524,0.086);
        power=0.072+0.88*lights;
    }
    let inside=mix(1.,frame_mask,fine);
    return vec4f(mix(vec3f(0.084,0.089,0.103),glass,inside),power*inside);
}

// Painted and worn surfaces behind and beside city buildings. All spacing is
// in metres from the middle of the yard, matching the parked cars.
fn yard_surface(k:f32,i:Out,base:vec3f,noise:vec4f,grit:f32,dist:f32)->vec3f {
    let at=i.local.xz;
    let e=i.size.xz*0.5;
    let soft=0.02+0.55*frame.fall.y*dist;
    let near=1.-smoothstep(260.,900.,dist);
    let rim=min(e.x-abs(at.x),e.y-abs(at.y));
    var col=base;
    if k<11.25 {
        // Asphalt. The code gives one row, two rows, or bays along a flank.
        col=i.tint.rgb*(0.55+0.50*grit)*(0.80+0.24*noise.r+0.16*noise.b);
        let code=i.tint.w;
        var row=vec2f(at.x,e.y-0.35-at.y);
        var span=2.*e.x-0.8;
        if abs(code)>2.5 {
            row=vec2f(at.y,e.x-0.35+sign(code)*at.x);
            span=2.*e.y-3.;
        } else if code>1.5 && at.y<0. {row.y=e.y-0.35+at.y;}
        let count=floor(span/2.6);
        let bay=row.x/2.6+count*0.5;
        if code!=0. && row.y>0. && row.y<5.2 && bay> -0.03 && bay<count+0.03 {
            let line=abs(fract(bay+0.5)-0.5)*2.6;
            let paint=1.-smoothstep(0.045,0.055+soft,line);
            let worn=0.55+0.45*smoothstep(0.32,0.6,noise.b);
            col=mix(col,vec3f(0.80,0.79,0.74),paint*worn*near*0.86);
            // Engine oil under the middle of each bay.
            let spot=length(vec2f(fract(bay)-0.5,(row.y-3.1)*0.24)*vec2f(2.6,1.));
            col*=1.-0.30*(1.-smoothstep(0.1,0.62,spot))*near*hash2(vec2f(floor(bay),i.size.x));
        }
    } else if k<11.35 {
        // Broom-finished slabs with saw cuts, tyre tracks and a drain.
        let cuts=abs(fract((at+e)/4.4+0.5)-0.5)*4.4;
        let joint=1.-smoothstep(0.02,0.03+soft,min(cuts.x,cuts.y));
        let tone=hash2(floor((at+e)/4.4)+floor(e*7.));
        col*=(0.90+0.17*tone)*(1.-0.42*joint*near);
        let stain=smoothstep(0.52,0.70,noise.g*0.55+noise.a*0.45);
        col=mix(col,col*vec3f(0.62,0.59,0.55),stain*0.55);
        if i.tint.w>0.5 {
            let track=abs(abs(at.y+e.y*0.45)-0.85);
            col*=1.-0.20*(1.-smoothstep(0.10,0.34,track))*near;
        }
        if i.tint.w>1.5 {
            col=mix(col,vec3f(0.33,0.225,0.15),0.20*smoothstep(0.45,0.72,noise.b));
        }
    } else if k<11.42 {
        // Small court setts in a running bond with a darker border course.
        let bond=vec2f(at.x/0.62+0.5*floor(at.y/0.31),at.y/0.31);
        let gap=abs(fract(bond+0.5)-0.5)*vec2f(0.62,0.31);
        let fine=1.-smoothstep(60.,210.,dist);
        col*=1.-0.36*fine*(1.-smoothstep(0.012,0.02+soft,min(gap.x,gap.y)));
        col*=mix(1.,0.86+0.28*hash2(floor(bond)),fine);
        let band=abs(fract((at+e)/5.4+0.5)-0.5)*5.4;
        let border=max(1.-smoothstep(0.30,0.32+soft,min(band.x,band.y)),1.-smoothstep(0.55,0.57+soft,rim));
        col*=1.-0.24*border*near;
    } else if k>11.46 {
        let px=max(0.008,frame.fall.y*dist);
        if k>11.475 {return practice(at,e,i.tint.rgb,noise,grit,px);}
        return pitch(at,e,i.tint.rgb,noise,grit,px);
    } else {
        let q=abs(at);
        let centre=min(abs(at.x),abs(length(at)-1.6));
        let key_box=max(abs(q.x-e.x+2.5)-2.2,q.y-1.75);
        let line=min(min(abs(rim-0.35),centre),abs(key_box));
        col=i.tint.rgb*(0.66+0.34*grit)*(0.88+0.2*noise.g);
        col=mix(col,vec3f(0.89,0.885,0.84),(1.-smoothstep(0.035,0.045+soft,line))*step(0.3,rim)*near);
    }
    return col;
}

// Planted surfaces remain in local metres so that rows meet their trees.
// Standing crops and the blended bed beneath them share the same pitch.
fn crop_colour(i:Out,noise:vec4f,footprint:vec3f,dist:f32,detail_mip:f32)->vec3f {
    let k=i.size.w;
    let p=i.world;
    let n=normalize(i.normal);
    var col=i.tint.rgb;
    let blades=street_detail((p.xz+p.y*vec2f(0.06,0.83))/4.37,detail_mip+0.8).b;
    let patches=textureSampleLevel(grain,linear_repeat,p.xz/111.,max(0.,detail_mip-3.65)).g;
    let growth=earth_at(0,p.xz,16.,dist);
    let soil=earth_at(0,p.xz,67.,dist);
    let water=smoothstep(0.22,0.76,patches+soil.r*0.65);
    col=pasture(col,water);
    col*=0.76+0.13*blades+0.19*growth.r+noise.a*0.085+patches*0.17+soil.r*0.21;
    col*=mix(vec3f(1.07,0.94,0.78),vec3f(0.79,0.955,0.856),water);
    if k>=9.2 {
        // The orchard and vineyard beds take over the row pattern as
        // their individual trees, mulch and trellises lose coverage.
        // Vineyard beds are turned so the pitch is along X in both.
        let orchard=k==9.2;
        let pitch=i.size.x/max(1.,floor(i.size.x/select(3.85,6.2,orchard)));
        let rows=strips(i.local.x+(i.size.x-pitch)*0.5,pitch,
                        select(1.92,4.28,orchard),footprint.x);
        let step_z=i.size.z/max(1.,floor(i.size.z/6.05));
        let fruit=strips(i.local.z+(i.size.z-step_z)*0.5,step_z,4.25,footprint.z);
        let branch=select(1.,0.48+0.52*fruit,orchard);
        let leaf=pasture(select(vec3f(0.292,0.385,0.18),vec3f(0.37,0.47,0.206),orchard),patches);
        let straw=pasture(vec3f(0.492,0.484,0.251),water);
        col=mix(col,straw,water*0.61);
        col=mix(col,leaf*(0.88+0.26*growth.r),rows*branch*smoothstep(0.51,0.84,dist/frame.raster.z));
    } else if k==9.1 || i.size.x>4. {
        // Wheel tracks, turning strips and lighter heads follow the
        // pitch and centre lines of the planted geometry in fields.rs.
        let grain_crop=k==9.1;
        let pitch=i.size.x/max(1.,floor(i.size.x/select(1.7,2.26,grain_crop)));
        let x=i.local.x+(i.size.x-pitch)*0.5;
        let crown=strips(x,pitch,select(0.86,1.54,grain_crop),footprint.x);
        let run=select(5.,6.,i.tint.w>0.37)*pitch;
        let lane=x-3.*pitch;
        let track=strips(lane+0.94,run,0.396,footprint.x)+strips(lane-0.94,run,0.396,footprint.x);
        let gap=i.size.xz*0.5-abs(i.local.xz);
        let edge=max(cover(gap.x-0.47,footprint.x),cover(gap.y-0.82,footprint.z));
        let swathe=strips(x,run,run*0.47,footprint.x);
        col*=0.847+0.152*crown+0.068*swathe-0.28*track-0.27*edge;
        if grain_crop {
            let mulch=vec3f(0.436,0.324,0.187)*(0.43+0.61*blades+0.37*noise.r+0.24*noise.b);
            col=mix(mulch,col,smoothstep(24.,104.,dist/frame.raster.w));
        }
    }
    if abs(n.y)<0.6 && i.size.y>2. {col=vec3f(0.42,0.326,0.196)*(0.72+noise.g*0.48);}
    return col;
}

// Thin finishes are colour only. Their edges lose opacity on the same
// patch of terrain that runs through the next lot. The paint also fades
// continuously under snow and with distance, with no screen-door gaps.
@fragment fn paint_fragment(i:Out)->@location(0) vec4f {
    let k=i.size.w;
    let p=i.world;
    let noise=object_grain(p);
    let footprint=max(fwidth(i.local),vec3f(0.011));
    let dist=view_distance(p);
    let edge=i.size.xz*0.5-abs(i.local.xz);
    let rim=min(edge.x,edge.y);
    let pixel=select(footprint.x,footprint.z,edge.y<edge.x);
    let mip=clamp(log2(max(1.,dist*0.064)),0.,8.);
    let field=k<10.;
    let gravel=k==11.05;
    var col=i.tint.rgb;
    var strength=1.;
    var feather=1.1;
    if field {
        col=crop_colour(i,noise,footprint,dist,mip);
        col=mix(vec3f(dot(col,vec3f(0.27,0.63,0.10))),col,0.80)*vec3f(0.99,0.945,0.96);
        feather=0.86;
    } else {
        let grit=street_detail(p.xz/14.1,mip).g;
        col*=(0.82+noise.r*0.18+noise.b*0.15)*(0.13+1.09*grit);
        if gravel {
            feather=1.4;
        } else {
            col=yard_surface(k,i,col,noise,grit,dist);
            let stripe=smoothstep(0.43,0.69,col.b);
            let asphalt=k==11.2;
            strength=select(0.50,mix(0.58,1.,stripe),asphalt);
            feather=select(2.6,mix(2.25,0.32,stripe),asphalt);
            // Visitor parking has grass underneath. Its aisle must read
            // as asphalt all the way to the narrow ramp at the kerb.
            if asphalt && abs(i.tint.w)==4. {
                strength=1.;
                let lane=abs(i.local.x-sign(i.tint.w)*(i.size.x*0.5-3.24));
                let inlet=lane<1.94 && i.local.z<0.;
                feather=select(0.66,0.009,inlet);
            }
        }
    }
    // Use a shorter roll-off in narrow strips. Irregular edges stay in
    // world space while the camera moves and meet zero at the boundary.
    let span=min(feather,min(i.size.x,i.size.z)*0.40);
    let width=span*(0.67+0.63*noise.g)+0.27*pixel;
    let fade=(1.-smoothstep(0.70,0.987,dist/i.lod_end))*smoothstep(0.,width,rim);
    let snow=smoothstep(0.10,0.81,frame.season.w+0.34*(noise.r-0.5));
    strength*=fade*(1.-select(0.80,1.,field)*snow);
    if strength<0.001 {discard;}
    let normal=normalize(i.normal);
    let rain=frame.air.y;
    col*=1.-rain*0.13;
    canyon=select(0.55,0.,field||gravel);
    let colour=lit(p,normal,col,0.87*(1.-rain*0.27),0.,1.,vec3f(0.));
    return vec4f(finish(atmosphere(colour,dist,p.y)).rgb,strength);
}

// Colour writes are disabled. The wall and colour pipelines share the vertex stage.
@fragment fn depth_fragment()->@location(0) vec4f {
    return vec4f(0.);
}

fn object_grain(p:vec3f)->vec4f {
    return textureSample(grain,linear_repeat,(p.xz+p.y*vec2f(0.6,1.))/13.);
}
fn material_mip(dist:f32)->f32 {
    return clamp(log2(max(1.,dist*0.064)),0.,8.);
}

// Map fills use a uniform paper tone. Two addresses with the same
// supply must not get different grades from lawn, asphalt or snow.
@fragment fn map_plot_fragment(i:Out)->@location(0) vec4f {
    let base=data_color(vec3f(0.187),i.world,i.tag);
    return finish(atmosphere(base,view_distance(i.world),i.world.y));
}

// One permanent water plane. Land has already written depth, so the
// fragment stage runs only where the surface can actually be seen.
@fragment fn water_fragment(i:Out)->@location(0) vec4f {
    let dist=view_distance(i.world);
    let liquid=water(i.world,dist);
    return vec4f(finish(atmosphere(liquid.rgb,dist,i.world.y)).rgb,liquid.a);
}

// Keep cutout and leaf shading separate from the full street and vehicle
// program. The entry points share the exact same materials and lighting.
@fragment fn crown_fragment(i:Out)->@location(0) vec4f {
    return object_colour(i,true,i.size.w);
}
@fragment fn object_fragment(i:Out)->@location(0) vec4f {
    return object_colour(i,false,i.size.w);
}

// The four largest groups of cuboids in a built-up city. Giving the
// compiler a constant material removes branches for unrelated objects
// while preserving the same LOD, shading and weather as the general pass.
@fragment fn slab_fragment(i:Out)->@location(0) vec4f {
    return object_colour(i,false,0.);
}
@fragment fn metal_fragment(i:Out)->@location(0) vec4f {
    return object_colour(i,false,4.);
}
@fragment fn pavement_fragment(i:Out)->@location(0) vec4f {
    return object_colour(i,false,11.);
}
@fragment fn street_fragment(i:Out)->@location(0) vec4f {
    return object_colour(i,false,7.);
}
// Cut stone under the downhill edge of the pavement. Use the same
// courses on the cheek walls of the garden steps. Joints converge to
// their area average when the camera pulls back.
fn retaining(i:Out,drop:f32,footprint:vec3f,grainy:vec4f)->vec3f {
    let axis=select(i.local.z,i.local.x,abs(i.face.z)>0.5);
    let pixel=select(footprint.z,footprint.x,abs(i.face.z)>0.5);
    let course=drop-0.143;
    let row=floor(max(0.,course)/0.276);
    let band=axis+0.346*(row%2.);
    let mortar=max(strips(course,0.276,0.018,footprint.y),strips(band,0.692,0.022,pixel));
    let ridges=strips(course-0.026,0.276,0.022,footprint.y);
    let cut=hash2(vec2f(floor(band/0.692),row));
    let tint=mix(vec3f(0.414,0.418,0.399),vec3f(0.55,0.495,0.447),cut);
    let stonework=tint*(0.66+grainy.a*0.33+grainy.b*0.34-0.46*mortar+0.14*ridges);
    let sill=vec3f(0.592,0.568,0.537)*(0.82+0.31*grainy.g-0.37*strips(axis,1.8,0.022,pixel));
    let reveal=strips(course,4.,0.043,footprint.y);
    let wall=mix(stonework,sill,cover(course,footprint.y))*(1.-0.46*reveal);
    return mix(wall,vec3f(0.453,0.449,0.427),smoothstep(0.082,0.471,max(pixel,footprint.y)));
}
fn object_colour(i:Out,planting:bool,k:f32)->vec4f {
    let p=i.world;
    let dist=view_distance(p);
    let noise=object_grain(p);
    let detail_mip=material_mip(dist);
    // Derivatives must be taken before any fragments are discarded.
    let footprint=max(fwidth(i.local),vec3f(0.011));
    let rock_dx=dpdx(p);
    let rock_dy=dpdy(p);
    // Sub-pixel details dissolve over a distance band. Large volumes persist
    // to the map view. Interleaved gradient noise keeps partial coverage stable.
    let threshold=fract(52.982*fract(dot(i.clip.xy+frame.camera.y*5.588,vec2f(0.06711056,0.00583715))));
    if dist>0.75*i.lod_end && smoothstep(0.75*i.lod_end,i.lod_end,dist)>threshold {discard;}
    if k>=1. && k<1.5 {
        let limit=clamp(i.size.y*23.,40.,380.)*(0.91+0.18*i.tint.w);
        let coarse=smoothstep(limit*0.79,limit*1.03,dist)>threshold;
        if coarse!=(k<1.3) {discard;}
    }
    var n=normalize(i.normal);
    var col=i.tint.rgb;
    let species=select(round((k-1.)*20.),round((k-1.3)*20.),k>1.25);
    let broad=species<1.5;
    if k>=1. && k<1.5 {
        col=canopy(col,i.tint.w,!broad,noise.g);
        if frame.season.y>0. && i.tag==0u && broad {
            let stand=smoothstep(417.,1920.,dist/frame.raster.w);
            col=mix(col,fall_stand(p.xz),0.47*frame.season.y*stand);
        }
        crown_depth=select(i.size.x*0.052,i.size.x*0.69,k<1.3);
    }
    var rough=0.77;
    var metal=0.;
    var emit=vec3f(0.);
    var ao=1.;
    var film=0.;
    if k>=1. && k<1.3 {
        let look=normalize(frame.eye_time.xyz-p);
        let layer=2*i32(species);
        let mip=clamp(log2(max(1.,dist*frame.fall.y*88./i.size.x)),0.,5.05);
        let leaves=crown_map(i.face.xy,i.normal.xy,layer,mip);
        let wood=leaves.g/max(leaves.a,0.001);
        let bare=select(0.,frame.season.z*(1.-wood),broad);
        if leaves.a<mix(0.427,0.28,smoothstep(112.,470.,dist/i.size.x))+bare*(0.37+0.26*noise.b) {discard;}
        let leaf=leaves.rgb/leaves.a;
        let form=crown_map(i.face.xy,i.normal.xy,layer+1,mip).rgb/leaves.a;
        let right=normalize(vec3f(look.z+0.00001,0.,-look.x));
        let up=normalize(cross(look,right));
        let lean=form.rg*2.-1.;
        let ripple=vec3f(noise.b-0.5,noise.r-0.42,noise.a-0.5)*0.41;
        n=normalize(right*lean.x+up*lean.y+look*sqrt(max(0.06,1.-dot(lean,lean)))*0.62+vec3f(0.,0.21,0.)+ripple);
        let height=clamp(i.local.y/i.size.y,0.,1.);
        let open=smoothstep(0.16,0.82,form.b);
        let bark=mix(col,trunk_color(species),wood);
        col=bark*(0.34+leaf.r*1.08)*(0.72+noise.b*0.30+noise.a*0.26)*mix(0.68,1.14,open);
        col*=1.+vec3f(0.16,0.08,-0.09)*(open-0.54);
        ao=mix(0.51,1.,open)*(0.66+0.34*smoothstep(0.05,0.75,mix(height,0.80,saturate(i.normal.y*0.49))));
        emit=col*col*(0.10+max(0.,-dot(n,frame.sun.xyz))*0.42)*open*brightness();
    } else if k>=1.3 && k<1.5 {
        let height=clamp(i.local.y/i.size.y,0.,1.);
        if dot(i.face,i.face)>5. {
            // At branch height the lens can pass through a tree.
            // Withdraw the twigs along with their leaves. At pavement
            // level the main trunk remains visible right up to the bark.
            let limit=mix(0.62,5.4,smoothstep(0.11,0.44,height));
            if dist<limit*1.45 && smoothstep(limit*0.66,limit*1.45,dist)<threshold {discard;}
            // Birch bark is ringed with dark scars at uneven heights.
            let scar=textureSampleLevel(grain,linear_repeat,vec2f(i.tint.w*7.+i.local.y*0.19,i.local.x*0.05),0.).b;
            col=trunk_color(species)*(0.57+0.62*noise.b+0.22*noise.a);
            if species==1. {col*=mix(1.,0.34,smoothstep(0.60,0.72,scar));}
            ao=0.72;
        } else {
            // Resolve the actual leaves and twigs on this bough. The
            // scale varies by species, projection and output resolution.
            let uv=vec2f((species+i.face.x)*0.25,(i.face.y+1.)*0.5);
            let mip=clamp(log2(max(1.,dist*frame.fall.y*658./i.size.x)),0.,5.0);
            let leaf=textureSampleLevel(crowns,linear_repeat,uv,8,mip);
            let bare=select(0.,frame.season.z*(1.-leaf.g),broad);
            let mask=0.314+0.21*noise.b+0.126*(noise.a-0.45)+0.117*(noise.r-0.5);
            // Make room for low fly-throughs. Open individual sprays
            // from their edges inward as the camera passes a bough.
            // Shadows retain the intact silhouette on the ground.
            let nearby=1.-smoothstep(4.,10.,dist);
            if leaf.a<mask+bare*0.43+nearby {discard;}
            let look=normalize(frame.eye_time.xyz-p);
            let perturb=vec3f(noise.b-0.5,noise.g-0.41,noise.a-0.5)*0.39;
            n=normalize(n+perturb+vec3f(0.,0.18,0.)+look*(leaf.b-0.48));
            let open=smoothstep(0.19,0.98,length(i.normal)*0.91+height*0.62+0.47*(noise.r-0.5));
            let bark=mix(col,trunk_color(species),leaf.g);
            let tint=mix(vec3f(0.82,0.92,1.05),vec3f(1.025,1.00,0.91),open);
            col=bark*(0.28+leaf.r*1.03)*(0.57+noise.r*0.33+noise.b*0.21+noise.a*0.25)*i.face.z*tint;
            ao=0.57+0.46*open;
            let back=0.23+max(0.,-dot(n,frame.sun.xyz))*0.53;
            emit=col*col*back*brightness()*open;
        }
    } else if k==1.6 {
        let t=saturate(i.local.y/i.size.y);
        n=normalize(n+vec3f(0.,1.83,0.));
        let tip=smoothstep(0.68,1.05,t);
        let stalk=mix(col*vec3f(0.84,0.95,0.84),col+vec3f(0.118,0.092,0.019),tip);
        col=pasture(stalk,noise.r)*(0.83+t*0.27+noise.b*0.15);
        ao=0.77+t*0.24;
        emit=col*col*(0.24+0.12*t)*brightness();
    } else if k==1.61 {
        let edge=1.-smoothstep(0.,0.26,min(i.face.x,1.-i.face.x));
        let t=i.face.y*(1.+0.45*edge);
        if t>0.91 { discard; }
        let row=i.face.z+floor(i.tint.a*16.);
        let uv=vec2f(i.face.x*0.142+0.931*i.tint.a,(row+t)*0.0625);
        let level=clamp(log2(27.*dist*frame.fall.y/i.size.y),0.,3.);
        let blade=textureSampleLevel(earth_map,linear_repeat,uv,5,level);
        if blade.a<0.36+0.15*threshold+0.27*edge { discard; }
        let tip=blade.b/blade.a;
        let tint=vec3f(0.64)+0.61*blade.r/blade.a+vec3f(0.31,0.18,-0.14)*(blade.g/blade.a-0.5);
        n=normalize(vec3f(0.,1.,0.)+vec3f(i.local.x,0.,i.local.z)*0.68);
        col=pasture(mix(col,vec3f(0.206,0.347,0.146),0.43),noise.r)*tint;
        ao=0.82+0.20*tip;
        emit=col*col*(0.08+0.19*tip)*brightness();
    } else if k==1.7 {
        // Same fractured stone as the surrounding escarpment. Use two
        // world scales so the ridges break up as well on a small pebble
        // as on a boulder. The silhouette and large facets stay fixed.
        let height=saturate(i.local.y/i.size.y);
        let plane=cross(rock_dx,rock_dy);
        let face=plane*inverseSqrt(max(1e-18,dot(plane,plane)));
        let axis=normalize(mix(n,face*sign(dot(face,n)),0.225));
        let bed=cliff(p,axis,rock_dx,rock_dy,17.7);
        let cracks=cliff(p+vec3f(31.7),axis,rock_dx,rock_dy,4.8);
        let close=1.-smoothstep(0.012,0.162,max(length(rock_dx),length(rock_dy)));
        let mineral=bed.tone+(0.23+0.38*close)*cracks.tone;
        let seams=max(0.44,0.97+0.42*mineral.r+0.247*(noise.g-0.5));
        let damp=1.-smoothstep(0.04,0.76,p.y+0.41*(noise.r-0.5));
        let upper=smoothstep(0.32,0.93,axis.y);
        let speckle=0.46*noise.r+0.54*noise.g-0.291*mineral.r;
        let green=smoothstep(0.556,0.745,speckle)*(1.-smoothstep(220.,362.,p.y));
        let moss=green*(0.26+0.74*upper)*(1.-0.62*damp);
        let oxide=col*(1.+vec3f(0.147,0.057,-0.165)*mineral.g);
        let lichen=mix(vec3f(0.222,0.291,0.128),vec3f(0.453,0.451,0.275),noise.b);
        let earth=vec3f(0.267,0.242,0.168)*clamp(1.32-height,0.,1.);
        let base=mix(earth,oxide,smoothstep(0.17,0.58,height+0.141*mineral.r));
        col=mix(base,lichen,0.53*moss)*seams*(1.-0.337*damp);
        n=normalize(axis+0.393*bed.lean+(0.091+0.182*close)*cracks.lean);
        rough=mix(0.852,0.373,damp);
        ao=0.58+0.42*smoothstep(0.183,0.597,height);
    } else if k==1.8 {
        let uv=vec2f(i.face.x*0.25+select(0.,0.25,i.tint.a>0.68),(i.face.y+1.)*0.5);
        let leaf=textureSampleLevel(crowns,linear_repeat,uv,8,clamp(log2(max(1.,frame.fall.y*dist*428./i.size.x)),0.,5.6));
        if leaf.a<0.26+0.197*noise.b+frame.season.z*0.22 {discard;}
        let height=saturate(i.local.y/i.size.y);
        n=normalize(n+vec3f(noise.b-0.5,noise.g+0.07,noise.r-0.5)*0.72);
        col=canopy(col,i.tint.w,false,noise.g)*(0.36+0.94*leaf.r)*i.face.z*(0.74+0.43*noise.b);
        if i.tag!=0u && i.tint.w<0.68 && i.size.y<1.92 {
            col=blossom(i,p.xz+p.y*vec2f(0.713,-0.941),col,detail_mip);
        }
        ao=0.65+0.37*height;
        emit=col*col*brightness()*height*0.19;
    }
    if planting {return finish_object(i,n,col,rough,metal,ao,emit,film,noise,dist);}
    if k>=3. && k<4. {return facade(i,noise,footprint,dist);}
    if k==0. && i.size.y>8. && max(i.size.x,i.size.z)<1.25 {
        // A bright pier may still run for 80 vertical pixels when its
        // width drops below one. Blend in the shade of the neighbouring
        // recess rather than flashing a white line on each jitter step.
        let span=min(i.size.x,i.size.z);
        col*=mix(1.,0.44,smoothstep(0.34,1.25,dist*frame.fall.y/span));
    } else if k==0. && n.y>0.7 && i.size.y>0.18 && min(i.size.x,i.size.z)>3.4 {
        // Cap substantial slabs, leaving the painted sports courts alone.
        col=coping(mix(col,vec3f(0.53,0.515,0.485),0.54),i,noise,footprint.xz);
    } else if k==4. || k==4.2 || k==4.9 {
        metal=0.51;
        rough=0.36;
        col*=0.87+0.24*noise.g;
        if k==4. && i.face.y>0.94 && min(i.size.x,i.size.z)>4. && i.tag!=0u {
            col=coping(col,i,noise,footprint.xz);
            metal=0.2;
        }
        if abs(i.tint.w)>1. && abs(i.face.y)<0.3 && dist<1250. {
            // Folded metal cassettes and ventilated lift overruns. These
            // faces stay opaque, even when the stair beside them is lit.
            let front=abs(i.face.z)>0.5;
            let width=select(i.size.z,i.size.x,front);
            let x=select(i.local.z,i.local.x,front)+width*0.5;
            let t=fract(abs(i.tint.w));
            let pitch=select(3.72,3.12,i.tint.w<0.);
            let panels=max(1.,round(width/(1.05+0.76*t)));
            let tile=vec2f(x*panels/width,i.local.y/pitch);
            let seam=abs(fract(tile+0.5)-0.5)*vec2f(width/panels,pitch);
            let fade=1.-smoothstep(295.,1250.,dist);
            let fine=1.-smoothstep(85.,430.,dist);
            let blur=min(0.24,0.36*frame.fall.y*dist);
            let joint=1.-smoothstep(0.014,0.038+blur,min(seam.x,seam.y));
            let cut=1.-smoothstep(0.047,0.093+blur,seam.y);
            col=mix(col,i.tint.rgb*(0.976+0.054*noise.g),fade);
            col*=1.+fade*(0.12*(hash2(floor(tile))-0.5)-0.13*cut)-0.42*joint*fine;
            let top=i.size.y-i.local.y;
            let height=select(0.42,i.size.y*0.29,i.size.y<7.);
            let centre=select(0.95,i.size.y*0.47,i.size.y<7.);
            let louvre=1.-smoothstep(0.01,0.056+blur,max(abs(top-centre)-height,0.38-min(x,width-x)));
            let upright=1.-smoothstep(0.024,0.063+blur,seam.x);
            let slat=1.-smoothstep(0.18,0.73,fract(top*6.));
            col*=1.-louvre*fade*(0.65+0.21*slat*fine-0.32*upright);
            if panels>=4. && i.size.y>22. {
                // Small paired extract grilles sit in the end cassettes.
                let end=abs(min(tile.x,panels-tile.x)-0.5);
                let vent=max((end-0.32)*width/panels,abs((tile.y%4.)-2.74)*pitch-0.29);
                col*=1.-(1.-smoothstep(0.,0.061+blur,vent))*fine*(0.54+slat*0.23);
            }
        }
    } else if k==4.3 {
        col=chiller(i,footprint);
        rough=0.6;
        metal=0.21;
    } else if k==4.4 {
        let panel=roof_glass(i,footprint,n);
        col=panel.rgb;
        // Oblique panes can align with the sun across a whole block. The
        // etched overhead glass scatters that highlight between its bars.
        rough=select(0.51,0.66,n.y>0.36);
        metal=0.115;
        emit=vec3f(0.263,0.18,0.099)*panel.a*(1.-brightness())*(0.33+0.67*i.tint.w);
    } else if k==4.5 && i.face.y>0.7 {
        col=rotunda(i,footprint.xz);
        rough=0.57;
        metal=0.25;
    } else if k==4.6 {
        col=select(vec3f(0.225,0.232,0.253),coping(col,i,noise,footprint.xz),i.face.y>0.7);
    } else if k==4.8 {
        let panel=lantern(i,footprint,n);
        col=panel.rgb;
        rough=0.451;
        metal=0.18;
        let tint=mix(vec3f(0.192,0.605,0.88),vec3f(1.,0.632,0.282),i.tint.w);
        emit=tint*panel.a*(1.-brightness())*0.77;
    } else if k==4.7 {
        col=select(vec3f(0.46,0.425,0.388),terrace(i,noise,footprint.xz),i.face.y>0.7);
    } else if k==5. {
        metal=0.32;
        rough=0.18;
        let view_dir=normalize(frame.eye_time.xyz-p);
        let reflection=glass_reflection(reflect(-view_dir,n));
        let fresnel=pow(1.-clamp(dot(n,view_dir),0.,1.),2.);
        col=mix(col,reflection,0.24+fresnel*0.43);
        // Glass is also used in roof monitors and bus shelters. Only an
        // explicit entrance in the wall drawing can carry door hardware.
    } else if k==5.2 {
        let basin=garden_pool(i,footprint.xz,noise,detail_mip);
        col=basin.rgb;
        film=basin.a;
        let wave=vec2f(noise.g,noise.b)-0.5;
        n=normalize(n+vec3f(wave.x,0.,wave.y)*0.217*film);
        rough=mix(rough,0.146,saturate(film*1.41));
        emit=vec3f(0.014,0.224,0.354)*film*(1.-brightness())*step(0.46,i.tint.w);
    } else if k==5.3 {
        col=patio_canvas(i,footprint,noise);
    } else if k==5.4 || k==5.5 {
        col=kitchen_bed(i,footprint,noise);
    } else if k==5.6 {
        // Fit whole stepping stones between the back step and deck.
        let pitch=i.size.z/max(1.,round(i.size.z/0.62));
        let q=i.local.z+0.5*i.size.z;
        let course=floor(q/pitch);
        let tint=hash2(vec2f(course,i.tint.w));
        let offset=(tint-0.5)*0.11;
        let across=abs(i.local.x-offset);
        let notch=abs(fract(q/pitch)-0.5)*pitch;
        let edge=max(max(across-0.411,notch-0.5*pitch+0.033),across+notch-0.5*pitch-0.301);
        if edge>0. {discard;}
        let cut=cover(-edge-0.017,max(footprint.x,footprint.z));
        col*=0.71+0.252*tint+0.16*noise.g+0.098*noise.b-0.33*cut;
    } else if k==5.9 {
        let finish=round(length(i.face));
        let linen=vec3f(0.95,0.885,0.737);
        let oak=mix(vec3f(0.443,0.247,0.152),vec3f(0.71,0.493,0.312),i.tint.w);
        col=select(oak,vec3f(0.186,0.189,0.17),finish==2.);
        if finish==3. {
            let stripe=strips(i.local.x,0.173,0.034,footprint.x);
            col=mix(i.tint.rgb,linen,stripe*0.82);
        }
        if finish==4. {col=linen;}
        if finish==5. {col=vec3f(0.771,0.338,0.181);}
        if finish==6. {col=vec3f(0.297,0.494,0.165);}
        if finish==7. {col=i.tint.rgb;rough=0.224;}
        col*=0.843+0.261*noise.g;
        ao*=0.69+0.31*smoothstep(0.1,0.38,i.local.y);
    } else if k==5.8 {
        let aisle=strips(i.local.x,i.size.x/4.,1.14,footprint.x);
        let gap=strips(i.local.x,0.58,0.037,footprint.x);
        let back=cover(abs(i.local.z)-0.221,footprint.z);
        col=col*(0.92+0.13*noise.g-0.43*gap+0.14*back);
        col=mix(col,vec3f(0.691,0.677,0.612),aisle);
        if i.face.y<0.5 {col*=0.82;}
    } else if k==5.7 {
        let dial=clock_face(i,footprint,noise);
        col=dial.rgb;
        emit=vec3f(1.,0.709,0.401)*dial.a*(1.-brightness());
    } else if k==6.9 {
        let part=attic_window(i,footprint,noise);
        col=part.colour;
        let night=1.-brightness();
        emit=part.lamps*night*night;
        metal=0.137;
    } else if k>=6.2 && k<7. {
        let feature=roof_fittings(i,footprint,noise);
        col=feature.rgb;
        let night=1.-brightness();
        let lived_in=step(0.427,fract(i.tint.w*113.43));
        emit=vec3f(0.576,0.30,0.13)*feature.a*lived_in*night*night;
        if k==6.5 || k==6.7 {metal=0.257;rough=0.47;}
        if k==6.7 || k==6.8 {
            emit=select(vec3f(1.34,0.713,0.279),vec3f(0.562,0.857,1.12),k==6.8)*feature.a*night*night;
        }
        if k==6.8 {metal=0.24;rough=0.287;}
    } else if k>=6. && k<6.2 {
        if i.tint.w>=5. && i.tint.w<7. {
            let crown=attic_band(col,i,noise,footprint);
            col=crown.colour;
            let night=1.-brightness();
            emit=crown.lamps*night*night;
        } else {
            col=folded_roof(col,i,noise,footprint);
        }
        metal=select(0.,0.38,k>6.05);
    } else if k>=9. && k<=9.3 {
        col=crop_colour(i,noise,footprint,dist,detail_mip);
    } else if k==10. || k==10.1 {
        // The verge runs on over the lawn. Each garden has its own shade of
        // the same grass, and mowing leaves faint passes along the plot.
        let turf=earth_at(0,p.xz,8.7,dist);
        let patches=earth_at(0,bend(p.xz,vec2f(0.8,0.6)),46.,dist);
        let passes=sin(i.local.x*2.35+0.8*noise.g)*(1.-smoothstep(130.,420.,dist));
        let shade=mix(vec3f(1.),i.tint.rgb/vec3f(0.49,0.565,0.32),0.22);
        col=mown(p.xz,dist)*shade*(1.+0.035*smoothstep(-0.35,0.35,passes));
        if n.y>0.6 {n=normalize(n+vec3f(turf.b+patches.b,0.,turf.a+patches.a)*0.20);}
        if abs(n.y)<0.6{col=mix(col,vec3f(0.37,0.295,0.23),0.67);}
    } else if k==10.2 {
        if i.face.y>0.7 && min(i.size.x,i.size.z)>4. {
            col=terrace(i,noise,footprint.xz);
        }
        let uv=p.xz+p.y*vec2f(0.48,0.96);
        let close=1.-smoothstep(0.025,0.25,dist*frame.fall.y);
        let leaf=street_detail(uv/2.74,detail_mip+0.48);
        let tips=textureSampleLevel(grain,linear_repeat,uv*0.245,detail_mip);
        let high=i.local.y/i.size.y;
        let light=0.63+0.48*high;
        let core=0.62+0.36*noise.g+0.37*(tips.g-0.5);
        col=pasture(col,noise.g)*light*(core+0.98*(leaf.b-0.36));
        if i.tag!=0u && i.tint.w<0.63 && i.size.y<1.1 {
            col=blossom(i,uv,col,detail_mip);
        }
        n=normalize(n+((tips.grb-0.5)*0.83+(leaf.brg-0.51)*0.63)*close);
        rough=0.935;
    } else if k==10.3 {
        col=woodwork(i,noise,footprint);
    } else if k>=10.35 && k<=10.39 {
        let elevation=remodelled_bay(i,n,noise,footprint,dist);
        col=elevation.rgb;
        rough=mix(0.818,0.228,elevation.glass);
        metal=0.22*elevation.glass;
        emit=elevation.lamps;
    } else if k==10.4 {
        let stripe=fract(i.local.x*2.35+0.25);
        let edge=abs(stripe-0.5)-0.25;
        let blur=dist*frame.fall.y*0.5;
        let crisp=1.-smoothstep(0.07,0.28,blur);
        let bands=smoothstep(-0.01-blur,0.01+blur,edge);
        let weave=mix(0.41,0.04+0.74*bands,crisp);
        col=mix(col,vec3f(0.97,0.928,0.81),weave)*(0.87+noise.g*0.25);
        col*=1.-0.19*crisp*(1.-smoothstep(0.,0.065,abs(edge)));
        rough=0.94;
    } else if k>=11. && k<11.5 {
        if k>=11.125 && k<=11.14 {
            col=select(vec3f(0.716,0.701,0.675),vec3f(0.407,0.44,0.471),k==11.14);
            if i.face.y>0.5 {
                let normal=cross(rock_dx,rock_dy);
                n=normalize(normal*select(1.,-1.,normal.y<0.)+vec3f(0.,1e-10,0.));
                if k==11.13 {
                    let lip=cover(i.size.z*0.5-abs(i.local.z)-0.049,footprint.z);
                    col*=1.+0.21*lip;
                }
            }
        }
        let joint=fract(i.local.xz*0.475);
        let tile=select(0.78,1.,min(joint.x,joint.y)>0.016 || k==11.13);
        col*=mix(tile,1.,smoothstep(58.,220.,dist))*(0.82+noise.r*0.18+noise.b*0.15);
        let slab=street_detail(p.xz/14.1,detail_mip).g;
        col*=0.13+1.09*slab;
        if abs(n.y)<0.55 {col*=0.70;}
        if k>=11.125 && k<=11.14 && abs(i.face.x)>0.9 {
            let edge=mix(i.tint.xy,i.tint.zw,i.local.z/i.size.z+0.5);
            let h=select(edge.x,edge.y,i.face.x>0.);
            col=retaining(i,h*(1.-i.local.y/i.size.y),footprint,noise);
        }
        if k==11. && (i.size.y==0.055 || i.size.y==0.1) && min(i.size.x,i.size.z)<4.5 && n.y>0.5 {
            col=garden_path(i,noise,footprint.xz,slab);
        }
        if k>11.15 && n.y>0.5 {col=yard_surface(k,i,col,noise,slab,dist);}
        // Fading a broad gravel yard directly to turf causes a blinking
        // checkerboard. Let the verge colour take over during the fade.
        if k==11.05 && dist>0.59*i.lod_end && n.y>0.5 {
            col=mix(col,mown(p.xz,dist),smoothstep(0.59,0.95,dist/i.lod_end)*0.86);
        }
        if k==11. && i.tint.w<0. && abs(n.y)<0.55 && dist<620. {
            // Exposed footings and terraces. Measure from the top so
            // the coping and staggered stone courses turn every corner.
            let drop=i.size.y-i.local.y;
            let x=select(i.local.z,i.local.x,abs(i.face.z)>0.5);
            let row=(drop-0.23)/0.57;
            let block=vec2f(x/1.84+floor(row)*0.5,row);
            let edge=abs(fract(block+0.5)-0.5)*vec2f(1.84,0.57);
            let gap=1.-smoothstep(0.012,0.028+0.19*frame.fall.y*dist,min(edge.x,edge.y));
            let fade=1.-smoothstep(76.,355.,dist);
            let stone=0.94+0.18*hash2(floor(block))-0.39*gap;
            let reveal=1.-smoothstep(0.043,0.083,abs(drop-0.218));
            let cap=1.-smoothstep(0.14,0.22,drop);
            col*=1.+fade*(stone-1.)+(0.51*cap-0.45*reveal)*(1.-smoothstep(160.,620.,dist));
        }
    }
    if k==7.1 {
        // The parapets and median are sloped with the deck. Finish the
        // concrete here so the reveals never need a second layer of boxes.
        if dist<320. && (i.size.z==0.32 || i.size.z==0.46) {
            let near=1.-smoothstep(135.,320.,dist);
            let joint=abs(fract(i.local.x*3./i.size.x)-0.5)*i.size.x/3.;
            let seam=1.-smoothstep(0.012,0.044,joint);
            let foot=1.-smoothstep(0.16,0.48,i.local.y);
            col*=1.+near*(0.19*(noise.g-0.5)-0.32*foot-0.21*seam);
            if n.y<0.5 && i.local.y>i.size.y-0.115 && abs(i.local.x)<0.14 {
                col=mix(col,vec3f(1.,0.75,0.26),near);
            }
        }
    } else if k==7. || k==7.2 || k==7.22 || k==7.25 {
        let detail=1.-smoothstep(85.,285.,dist);
        let fade=1.-smoothstep(215.,610.,dist);
        var grit=vec2f(0.682,0.7);
        if detail>0. {
            grit=mix(grit,street_detail(p.xz/16.3,detail_mip).rg,detail);
        }
        let damage=0.42+grit.r*0.85;
        let base=vec3f(0.195,0.201,0.212)*(0.78+0.18*noise.r+0.19*noise.b+0.08*noise.a)*damage;
        col=base;
        // Signed distance from the kerb into the sidewalk, shared by
        // straight sections, rounded corner returns and turning circles.
        var walk= -100.;
        var slab=i.local.x;
        var landing=false;
        var tread=0.;
        if k==7. {
            let z=abs(i.local.z);
            let width=i.size.z;
            let highway=width>24.;
            let verge=width*0.5-select(1.55,1.25,highway);
            let lane_x=i.local.x+i.size.x*0.5;
            let from_a=lane_x-i.tint.x;
            let from_b=i.size.x-lane_x-i.tint.y;
            let approach=min(from_a,from_b);
            let style=u32(round(i.tint.z));
            let signal=(style&select(1048576u,524288u,from_a<from_b))!=0u;
            let side=select(3u,11u,i.local.z>0.);
            let cut=(style>>side)&255u;
            let merge=style>>21u;
            // Leave very short links clear instead of painting two partial
            // crossings back to back on a sliver of asphalt.
            let crossing=signal && from_a+from_b>10.;
            if !highway {
                let end=select(lane_x,i.size.x-lane_x,cut>=128u);
                let setback=f32(cut&127u)*0.25;
                let dx=select(end-setback,approach,cut==127u);
                let rim=width*0.5-z;
                walk=1.55-length(vec2f(min(dx,0.),rim));
                slab=lane_x*max(1.,round(i.size.x/1.8))/i.size.x;
                landing=crossing && abs(approach-2.)<1.28;
            }
            var kerb=verge;
            var taper=0.;
            if merge!=0u && approach<0. && !signal {
                // Lead the edge stripe into the narrower road, return the
                // sidewalk across the end and hatch out the dropped lane.
                taper=smoothstep(0.,width*0.5,-approach);
                kerb=mix(verge,select(3.45,7.45,merge==2u),taper);
                let apron=min(1.55-(width*0.5+approach),z-kerb);
                if apron>0. {walk=apron; slab=z/1.8;}
                if z>=kerb && z<verge && dist<610. {
                    let hatch=abs(fract((approach-z)*0.55)-0.5);
                    col=mix(col,vec3f(0.82,0.81,0.77),fade*(1.-smoothstep(0.043,0.068,hatch)));
                }
            }
            let shoulder=width>14. && !signal && (cut&127u)==0u && z>kerb-0.48;
            if dist<610. && n.y>0.4 && z<kerb && (approach>=0. || shoulder || (taper>0. && z<0.85)) {
                let count=select(select(1.,2.,width>14.),3.,highway);
                let lane=kerb/count;
                let phase=abs(fract(z/lane)-0.5);
                let wander=(noise.r-0.5)*0.056;
                let tracks=1.-smoothstep(0.008,0.14,abs(phase-0.226+wander));
                tread=tracks*fade;
                col*=1.-(0.073+0.164*noise.a)*tread;
                if !highway && detail>0. && approach>3. {
                    // Access covers share a line down the street, independent
                    // of the number of deck pieces. One offset per link.
                    let span=from_a+from_b;
                    let pitch=span/max(1.,floor(span/39.));
                    let x=from_a-(floor(from_a/pitch)+0.5)*pitch;
                    let side=select(-1.,1.,fract(span*0.163)<0.5);
                    let across=i.local.z-side*lane*0.44;
                    if abs(x)<1.65 && abs(across)<1.34 && pitch>15. {
                        let offset=vec2f(x,across);
                        let radius=length(offset);
                        let px=max(footprint.x,footprint.z);
                        let rim=cover(radius-0.44,px);
                        let lid=cover(radius-0.341,px);
                        let hoop=cover(abs(radius-0.287)-0.021,px);
                        let hatched=max(strips(x+across,0.092,0.019,px),strips(x-across,0.092,0.019,px));
                        let iron=vec3f(0.163,0.148,0.13)*(0.79+0.4*hatched+0.59*hoop);
                        let weld=vec3f(0.059,0.062,0.065)+0.19*cover(abs(radius-0.391)-0.016,px);
                        let repair=max(abs(x)-1.34,abs(across)-1.);
                        let tar=cover(repair+(grit.r-0.68)*0.31,px);
                        col*=1.-tar*detail*0.243;
                        col=mix(col,mix(weld,iron,lid),rim*detail);
                    }
                }
                let paint=fade*mix(1.,clamp(grit.r*0.79+0.42,0.62,1.),detail);
                let white=vec3f(0.745,0.739,0.71);
                let yellow=vec3f(0.845,0.654,0.211);
                let soft=0.018+dist*0.00019;
                if crossing && approach<5.4 && !highway {
                    let stripe=abs(z-round(z));
                    let bars=1.-smoothstep(0.227-soft,0.227+soft,stripe);
                    let footway=select(0.,bars,abs(approach-2.)<1.35);
                    let inbound=(from_a<from_b)==(i.local.z<0.);
                    let stop=select(0.,1.,inbound && abs(approach-4.48)<0.19 && z>0.12 && z<kerb-0.16);
                    col=mix(col,white,max(footway,stop)*paint);
                } else if !signal || approach>=5.4 || highway {
                    // An integral number of periods per deck section keeps
                    // the dashes centred and in phase across reversed edges.
                    let step=i.size.x-0.035;
                    let periods=max(1.,round(step/8.));
                    let dash=fract(i.local.x*periods/step+0.5*periods)-0.5;
                    let dash_center=approach+select(dash,-dash,from_a<from_b)*step/periods;
                    let broken=select(0.,1.-smoothstep(0.167,0.19+dist*0.00008,abs(dash)),dash_center>select(0.,5.4,signal && !highway));
                    var stripe=1.;
                    var marking=white;
                    var ink=0.;
                    if z<0.85 {
                        // Streets use a broken centre. Avenues are double
                        // yellow. A highway has a full-width central island.
                        let offset=select(select(0.,0.151,width>14.),mix(0.593,0.151,taper),highway);
                        stripe=select(broken,1.,width>14.);
                        marking=yellow;
                        ink=1.-smoothstep(0.067-soft,0.067+soft,abs(z-offset));
                    } else if z>kerb-0.48 {
                        let inset=kerb-z;
                        col*=1.-0.24*detail*(1.-smoothstep(0.04,0.30,inset));
                        ink=select(0.,1.-smoothstep(0.066-soft,0.066+soft,abs(inset-0.24)),width>14.);
                        if detail>0. && !highway && (style&7u)==1u && abs(i.local.x)<0.43 && inset<0.33 {
                            let slots=select(0.53,0.17,inset>0.05 && inset<0.28 && abs(i.local.x)<0.38 && fract(i.local.x*13.)>0.4);
                            col*=mix(1.,slots,detail);
                            ink*=1.-detail;
                        }
                    } else if count>1. {
                        ink=1.-smoothstep(0.065-soft,0.065+soft,(0.5-phase)*lane);
                        stripe=broken;
                    }
                    col=mix(col,marking,ink*stripe*paint);
                }
            }
            if fade<1. && n.y>0.4 && z<kerb && (approach>=0. || shoulder) {
                // Keep broad road markings at planning scale. Integrate
                // coverage over each pixel, including the space between
                // zebra bars and lane dashes. Do not widen strokes on zoom.
                let across=footprint.z;
                let along=footprint.x;
                let portion=(1.-fade)*(1.-smoothstep(1.43,4.25,max(across,along)));
                let white=vec3f(0.745,0.739,0.71);
                if crossing && approach<5.4 && !highway {
                    let bars=strips(z,1.,0.454,across)*cover(abs(approach-2.)-1.35,along);
                    let stop=cover(abs(approach-4.48)-0.19,along)*select(0.,1.,(from_a<from_b)==(i.local.z<0.));
                    col=mix(col,white,portion*max(bars,stop)*0.91);
                } else {
                    let length=max(0.1,i.size.x-0.035);
                    let pitch=length/max(1.,round(length/8.));
                    let dashes=strips(i.local.x+0.5*length-0.5*pitch,pitch,pitch*0.35,along);
                    let offset=select(select(0.,0.151,width>14.),mix(0.593,0.151,taper),highway);
                    let stripe=strips(z-offset,64.,0.137,across);
                    let twin=strips(z+offset,64.,0.137,across);
                    let center=select(stripe*dashes,stripe+twin,width>14.);
                    col=mix(col,vec3f(0.845,0.654,0.211),center*portion);
                    if width>14. {
                        let outer=strips(z-kerb+0.24,64.,0.14,across);
                        let lane=kerb/select(2.,3.,highway);
                        let dash=strips(z-lane,64.,0.147,across)+select(0.,strips(z-2.*lane,64.,0.147,across),highway);
                        col=mix(col,white,max(outer,dash*dashes)*portion);
                    }
                }
            }
            if highway {
                if z<0.37 && approach>=0. {col=vec3f(0.49,0.485,0.459)*(0.87+0.22*noise.r);}
                if z>verge && (approach>=0. || shoulder) {col*=0.83;}
            }
            if n.y>0.4 && frame.params.y<0.5 && frame.sun.y<0.13 {
                // Beyond the street-light volumes, integrate pools of light
                // along the carriageway instead of drawing subpixel poles.
                let long_view=smoothstep(708.,955.,dist);
                let evening=clamp(0.57-4.3*frame.sun.y,0.,1.);
                let section=f32(style&7u);
                let nearest=3.*floor(section/3.)+1.;
                let dx=i.local.x+(section-nearest)*(i.size.x-0.035);
                let dz=i.local.z-select(1.,-1.,nearest>3.)*(width*0.5-2.136);
                let visible=min(lane_x-i.tint.x-dx,i.size.x-lane_x-i.tint.y+dx)>3.;
                let lamp=select(0.,exp(-(dx*dx+dz*dz)*0.009),visible);
                let blurred=mix(lamp,0.359,smoothstep(2400.,11100.,dist));
                let beam=select(0.5,1.,z<kerb)*(0.63+0.37*noise.r);
                // Approach strips belong to the intersection cap. Keep
                // pools anchored to the same alternating side as the poles.
                let street=select(vec3f(1.,0.612,0.25),vec3f(0.799,0.853,1.),width>14.);
                let lift=smoothstep(85.,810.,dist);
                let upscale=mix(1.,2.22,smoothstep(1510.,8200.,dist));
                let cross=select(0.,1.-smoothstep(0.,12.,abs(approach)),signal);
                let rim=0.59+0.505*smoothstep(0.,kerb,z);
                let pavement_glow=(0.004+0.064*lift)*rim+0.027*cross;
                let reflectance=0.484+2.04*col.r;
                let road=street*(pavement_glow+blurred*beam*(0.074*lift+0.441*long_view));
                let motorway=vec3f(1.,0.598,0.312)*(0.013+lift*0.088+blurred*(0.05+0.198*long_view));
                emit=select(road,motorway,highway)*evening*upscale*reflectance;
            }
        } else {
            if k==7.22 && i.tint.w>0.5 && max(i.local.x,dot(i.local.xz,i.tint.xy))>0.006 {discard;}
            let dead=i.tint.w< -0.5;
            if dead && k==7.2 && i.local.x>0.006 {discard;}
            if k==7.2 && i.tint.x>4. {
                let arm=select(i.tint.y,i.tint.x,i.local.x>0.);
                let cross_arm=select(i.tint.w,i.tint.z,i.local.z>0.);
                let rim=max(vec2f(0.),vec2f(cross_arm,arm)-abs(i.local.xz));
                if max(arm,cross_arm)<12. {
                    walk=1.55-length(rim);
                    slab=select(i.local.x,i.local.z,rim.x>rim.y)/1.8;
                }
            } else if k==7.2 && i.tint.w>0.5 && i.size.x<24. {
                let radius=i.size.x*0.5;
                let r=length(i.local.xz);
                // Round the tips of the exposed arc into the two footways.
                if i.local.x<0. && i.local.z>i.tint.x*r && i.local.z<i.tint.y*r {
                    walk=1.55-(radius-r);
                } else if i.local.x>=0. && select(-i.tint.x,i.tint.y,i.local.z>0.)>0.999 {
                    walk=1.55-(radius-abs(i.local.z));
                } else {
                    let tip=select(i.tint.x,i.tint.y,i.local.z>i.tint.y*r);
                    walk=1.55-distance(i.local.xz,radius*vec2f(-sqrt(max(0.,1.-tip*tip)),tip));
                }
                if detail>0. && walk>0. {
                    slab=atan2(i.local.z,i.local.x)*round(3.1415926*i.size.x/1.8)/6.2831853;
                }
            } else if dead || k==7.22 {
                let radius=i.size.x*0.5;
                let inlet=select(radius,5.,k==7.25);
                let rim=radius-length(i.local.xz);
                // A frontage can trim a turning head from 8.5 m down
                // to 5 m. Open only the actual width of its approach.
                if i.size.x<24. {
                    walk=1.55-select(rim,max(rim,inlet-abs(i.local.z)),dead && i.local.x>0.);
                } else if rim<1.25 {
                    col*=0.83;
                }
                if i.size.x>=18. && dist<610. {
                    let edge=1.-smoothstep(0.05,0.094+dist*0.00015,abs(rim-select(1.79,1.49,i.size.x>24.)));
                    col=mix(col,vec3f(0.868,0.861,0.824),edge*fade);
                }
                if detail>0. && walk>0. {
                    slab=atan2(i.local.z,i.local.x)*round(6.2831853*radius/1.8)/6.2831853;
                }
            }
            if n.y>0.4 && frame.params.y<0.5 && frame.sun.y<0.13 {
                let glow=select(vec3f(1.,0.612,0.25),vec3f(0.864,0.9,1.),i.size.x>14. && !dead);
                let junction=select(0.103,0.058,k==7.22 || dead);
                let light=0.013+junction*smoothstep(77.,879.,dist)+0.148*smoothstep(1254.,7060.,dist);
                emit+=glow*(light*clamp(0.57-4.3*frame.sun.y,0.,1.));
            }
        }
        if n.y<0.4 {
            col=vec3f(0.44,0.435,0.42);
            if k==7. && i.size.y>=1.3 && abs(i.face.z)>0.9 && dist<650. {
                col=retaining(i,i.size.y-i.local.y,footprint,noise);
            }
        } else if walk>0. {
            let concrete=0.082+noise.b*0.19+1.025*grit.g;
            col=vec3f(0.647,0.593,0.554)*concrete;
            if detail>0. {
                // Grade a separate stone kerb. Recess the tooled joints
                // between the poured flags and lift their bevel into the light.
                let pixel=max(footprint.x,footprint.z);
                let kerb=cover(walk-0.193,pixel);
                let gutter=cover(walk-0.042,pixel);
                let joint=cover(abs(walk-0.19)-0.014,pixel);
                let seam=strips(slab,1.,0.026,pixel/1.8);
                let arris=strips(slab+0.027,1.,0.029,pixel/1.8);
                let aged=hash2(vec2f(floor(slab),i.size.z*0.37+sign(i.local.z)));
                let flag=(aged-0.5)*0.124*(1.-smoothstep(0.21,0.76,pixel));
                col*=1.+detail*(0.113*kerb-0.37*joint-0.55*gutter+0.11*arris-0.41*seam+flag);
                if landing && walk>0.18 && walk<0.76 {
                    let stud=length(fract(vec2f(slab*27.,walk*15.))-0.5);
                    let dots=(1.-smoothstep(12.,48.,dist))*(1.-smoothstep(0.19,0.32,stud));
                    col=mix(col,vec3f(0.86,0.558,0.253)*(0.84+0.21*grit.g+0.13*dots),detail);
                }
            }
        }
        if n.y>0.4 {
            // A swept lane dries first along the tyre paths. Keep markings
            // readable and concentrate both slush and standing water at kerbs.
            let paint=smoothstep(0.32,0.69,max(col.r,col.g));
            let gutter=1.-smoothstep(0.06,0.51,abs(walk));
            if frame.season.w>0. {
                let pack=frame.season.w;
                let ploughed=(0.063+0.25*noise.r)*(1.-0.81*tread)*(1.-0.87*paint);
                let path=mix(0.81,0.39,smoothstep(0.13,0.55,walk))*(0.58+0.68*noise.r);
                let bank=select(ploughed,path,walk>0.)+0.43*gutter;
                col=mix(col,vec3f(0.775,0.826,0.881)*(0.81+0.35*noise.g),saturate(pack*bank));
            }
            if frame.air.y>0. {
                let wet=frame.air.y;
                let hollow=0.68*noise.r+0.24*noise.g+0.08*grit.r+0.11*gutter-0.05*tread;
                let pool=smoothstep(0.48,0.595,hollow)*select(1.,0.46,walk>0.);
                let close=1.-smoothstep(61.,194.,dist);
                film=wet*(0.39+0.61*pool)*(1.-0.78*paint)*close;
                col*=1.-wet*mix(0.31,0.102,paint);
                rough=mix(rough,0.34-0.22*pool,wet);
                if frame.weather.y>0. && dist<51. {
                    let wave=impact(p.xz,frame.eye_time.w)*pool*frame.weather.y*(1.-smoothstep(17.,51.,dist));
                    n=normalize(n+vec3f(wave.x,0.,wave.y));
                    film*=1.-min(0.52,length(wave)*5.);
                }
            }
        }
    } else if k==18. {
        let bone=i.face.x;
        let style=floor(i.tint.w);
        let hue=fract(style*0.317);
        let detail=walker_detail(i.tag);
        var cold=0.;
        var accent=0.;
        var cloth=vec3f(0.);
        if detail>0. {
            cold=max(frame.season.z,frame.weather.z);
            if cold>0. && (bone<1.5 || (bone>2.5 && bone<3.5)) {
                // Knit bands match the collar, in contrast to the coat.
                accent=fract(style*0.359);
                cloth=select(mix(vec3f(0.82,0.37,0.20),vec3f(0.94,0.79,0.49),accent),
                             mix(vec3f(0.145,0.21,0.32),vec3f(0.37,0.13,0.21),accent),i.tint.g>0.41);
            }
        }
        ao=0.55+0.45*smoothstep(0.,0.26,i.face.z);
        rough=0.89;
        if bone>17.5 {
            let fabric=array<vec3f,8>(
                vec3f(0.79,0.74,0.60),vec3f(0.18,0.29,0.51),
                vec3f(0.96,0.66,0.16),vec3f(0.12,0.49,0.47),
                vec3f(0.55,0.12,0.25),vec3f(0.18,0.21,0.26),
                vec3f(0.82,0.22,0.13),vec3f(0.27,0.41,0.55));
            col=fabric[u32(style)%8u];
            ao=select(0.7,1.,n.y>0.);
            rough=0.41;
            if dist<38. {
                let uv=vec2f(i.face.y/0.322,i.local.z/(0.396*i.size.z));
                // Distance to the nearest axial or diagonal rib in the cloth.
                let a=abs(uv);
                let seam=min(min(a.x,a.y),abs(a.x-a.y)*0.7071);
                let ribs=1.-smoothstep(0.006,0.026,seam);
                let binding=smoothstep(0.164,0.171,-i.face.z+0.08*seam);
                let alternate=select(0.87,1.,(a.x<a.y)==(uv.x*uv.y>0.));
                col*=alternate*(1.-0.28*ribs-0.4*binding);
            }
        } else if bone>16.5 {
            let shaft=i.face.z>0.064 && i.face.z<0.81;
            col=select(vec3f(0.125,0.11,0.106),vec3f(0.45,0.48,0.49),shaft);
            metal=select(0.,0.68,shaft);
            rough=0.34;
            ao=1.;
        } else if (bone>1.5 && bone<2.5) || bone>=14.5 {
            col=mix(vec3f(0.315,0.193,0.13),vec3f(0.955,0.753,0.607),hue);
            if bone>=14.5 && detail>0. {
                col=mix(col,vec3f(0.121,0.133,0.163),cold*detail);
            }
            if bone<2.5 && i.local.z/i.size.z< -0.112 && dist<42. {
                let xy=vec2f(abs(i.face.y),i.face.z);
                let eye=length((xy-vec2f(0.034,1.633))*vec2f(62.,132.));
                let brow=length((xy-vec2f(0.034,1.651))*vec2f(47.,165.));
                let mouth=length((xy-vec2f(0.,1.575))*vec2f(38.,128.));
                col*=0.85+0.15*smoothstep(1.55,1.62,xy.y);
                col*=0.21+0.79*smoothstep(0.66,1.19,min(eye,brow));
                col=mix(col,vec3f(0.38,0.19,0.15),0.7*(1.-smoothstep(0.66,1.19,mouth)));
                if fract(style*0.819)<0.21 && eye<2.2 {col=vec3f(0.108,0.136,0.155);}
            }
        } else if bone>2.5 && bone<3.5 {
            col=mix(vec3f(0.135,0.095,0.075),vec3f(0.67,0.48,0.27),pow(fract(style*0.57),2.));
            if cold>0. && i.face.z>1.657 {
                var knit=cloth*select(0.76,1.,i.face.z>1.695);
                if accent<0.47 && abs(i.face.z-1.677)<0.004 {knit=mix(knit,i.tint.rgb,0.65);}
                col=mix(col,knit,wool_hat(style,detail));
            }
        } else if bone>=3.5 && bone<8.5 {
            col=mix(vec3f(0.12,0.12,0.14),vec3f(0.34,0.46,0.56),fract(0.135*style));
        } else if bone>=8.5 && bone<10.5 {
            col=select(vec3f(0.137,0.105,0.077),vec3f(0.87),fract(style*0.381)<0.35 || i.face.z<0.022);
        } else {
            col*=0.93+0.14*noise.r;
            let coat=fract(style*0.543)<0.36;
            if coat && i.local.z<0. && (abs(i.face.y)<0.005 || (abs(i.face.y)<(i.face.z-1.295)*0.472 && i.face.z>1.31)){col*=0.43;}
            if !coat && bone>12.5 && fract(style*0.13)<0.47 {col=mix(vec3f(0.315,0.193,0.13),vec3f(0.955,0.753,0.607),hue);}
            if abs(i.face.z-1.29)<0.027 && fract(style*0.179)<0.245 {col=vec3f(0.84,0.79,0.71);}
            if detail>0. {
                let layers=outerwear(style,detail);
                let y=i.face.z;
                var jacket=i.tint.rgb*(0.83+0.1*noise.r)+vec3f(0.02,0.021,0.028);
                if bone<1.5 {
                    let seam=abs(i.face.y);
                    if i.local.z<0. {
                        let pocket=abs(seam-0.104-(y-1.1)*0.32)<0.006 && abs(y-1.1)<0.064;
                        if seam<0.006 || pocket {jacket*=0.57;}
                    } else {
                        // The storm flap falls to a point over the spine.
                        let flap=y-1.277-0.17*seam;
                        if flap>0. {jacket*=1.08;}
                        if abs(flap)<0.005 {jacket*=0.71;}
                    }
                    if y<0.936 {jacket*=0.64;}
                    if y>1.447 {jacket=mix(jacket*0.78,cloth,cold);}
                } else if y<0.88 {jacket*=0.62;}
                col=mix(col,jacket,layers);
                rough-=0.24*frame.weather.y*layers;
            }
        }
    } else if k==17. {
        let index=i.tint.w;
        let u=0.5+i.local.x*sign(i.face.z)/i.size.x;
        let scale=select(select(1.,0.39,index==20.),0.17,index==21.);
        let x=(u-0.5)*scale+0.5;
        let y=1.-i.local.y/i.size.y;
        // Compute civic rows with integers. A reciprocal of three can
        // otherwise put the first sign of a row in the previous row.
        let columns=select(2u,3u,index>=16.);
        let cell=u32(index)+select(0u,8u,index>=16.);
        let tile=vec2f(vec2u(cell%columns,cell/columns));
        let uv=(tile+vec2f(x,y))/vec2f(f32(columns),16.);
        let mip=clamp(log2(max(1.,dist*0.07/i.size.y)),0.,5.);
        let ink=street_detail(uv,mip).a*select(0.,1.,abs(i.face.z)>0.9);
        let edge=min(min(u,1.-u)*i.size.x,min(y,1.-y)*i.size.y);
        let raised=1.-smoothstep(0.018,0.057,edge);
        col=mix(col*0.68,vec3f(0.85,0.812,0.71),raised*0.48);
        col=mix(col,vec3f(0.97,0.95,0.82),ink);
        emit=vec3f(1.,0.847,0.61)*ink*(0.64+(1.-brightness())*1.42);
        rough=0.39;
    } else if k==16. || k==12.4 {
        let part=round(length(i.face));
        let metalwork=select(vec3f(0.163,0.192,0.201),vec3f(0.381,0.405,0.411),part==2.);
        let galvanized=metalwork*(0.92+0.125*noise.r);
        col=galvanized;
        rough=0.42;
        metal=0.263;
        if k==12.4 && part==4. {
            let stripe=strips(i.local.z,0.086,0.017,footprint.z);
            let down=saturate(-n.y);
            let lens=0.471+0.434*down+0.141*stripe;
            col=i.tint.rgb*lens;
            emit=col*col*(0.032+(4.31+1.96*down)*(1.-brightness()));
            rough=0.217;
        }
        if k==16. && part==5. {
            // A steel plunger sits on either broad face of the yellow
            // box. Its reflector band wraps all the way around the top.
            let q=vec2f(i.local.x+0.146,i.local.y-1.761);
            let px=max(footprint.x,footprint.y);
            let band=cover(abs(q.y-0.096)-0.016,footprint.y);
            col=mix(vec3f(0.88,0.56,0.062),vec3f(0.91,0.9,0.86),band);
            if abs(i.face.z)>1. {
                let button=cover(length(q)-0.043,px);
                let surround=cover(length(q)-0.069,px);
                col=mix(mix(col,metalwork,surround),vec3f(0.71,0.724,0.747),button);
                metal+=0.46*button;
            }
        }
        if k==16. && part==1. && i.local.x>0.18 {
            // The inside of each visor is lined with matt black.
            let y=fract((i.local.y-3.72)*2.4)-0.5;
            let inside=dot(vec2f(y/2.4,i.local.z),i.face.yz)<0.;
            col=select(vec3f(0.101,0.125,0.147),vec3f(0.052,0.055,0.059),inside);
            rough=select(0.51,0.91,inside);
            metal=0.077;
        }
        if k==16. && part==3. {
            let row=clamp(floor((i.local.y-3.72)*2.4),0.,2.);
            let q=vec2f(i.local.z,i.local.y-3.72-(row+0.5)/2.4);
            let px=max(footprint.y,footprint.z);
            let mask=length(q);
            let groove=cover(abs(q.y)-0.192,footprint.y);
            col=i.tint.rgb*(0.52+0.68*groove);
            rough=0.694;
            if i.face.x>0.91 {
                let go=fract(frame.camera.w*0.05+0.5*i.tint.w);
                let live=select(select(0.,1.,go>0.425),2.,go>=0.5);
                let tint=select(select(vec3f(0.045,0.85,0.42),vec3f(1.,0.54,0.02),row==1.),vec3f(0.98,0.111,0.04),row==2.);
                let bevel=cover(abs(mask-0.171)-0.012,px);
                let lens=cover(mask-0.151,px);
                let diodes=strips(q.x,0.023,0.012,px)*strips(q.y,0.023,0.012,px);
                let glow=1.125-0.25*smoothstep(0.071,0.159,mask)+0.252*diodes;
                let glass=tint*select(0.15,0.97,live==row)*glow;
                col=mix(mix(col,metalwork,bevel),glass,lens);
                emit=glass*glass*select(0.026,2.5,live==row)*lens;
                rough=0.59-0.24*lens;
                metal=mix(metal,0.89,lens);
            } else if i.face.x< -0.91 {
                let inset=cover(max(abs(q.x)-0.209,abs(q.y)-0.156),px);
                col=mix(col,galvanized,inset*0.736);
            }
        }
    } else if k==8. {
        let border=min(i.size.x*0.5-abs(i.local.x),i.size.z*0.5-abs(i.local.z));
        // Only a map or planning preview draws an empty parcel. The
        // normal view always leaves the underlying landscape exposed.
        let grit=earth_at(1,p.xz,13.,dist);
        let ruts=earth_at(1,bend(p.xz,vec2f(0.8,0.6)),61.,dist);
        let weeds=earth_at(0,p.xz,11.,dist);
        var ground=vec3f(0.455,0.392,0.296)*(0.84+0.30*grit.r+0.26*ruts.r+0.10*noise.r);
        let growing=smoothstep(0.50,0.62,0.55*noise.g+0.45*noise.r+0.16*weeds.r+0.20*(1.-smoothstep(0.,3.4,border))-0.04);
        ground=mix(ground,vec3f(0.298,0.338,0.182)*(0.92+0.42*weeds.r),growing);
        n=normalize(n+vec3f(grit.b+ruts.b,0.,grit.a+ruts.a)*0.22);
        let far=smoothstep(300.,1500.,dist);
        let tape=1.-smoothstep(0.42,0.50+0.5*frame.fall.y*dist,border);
        let zoned=col*(0.80+0.07*i.tint.w);
        let wash=mix(0.07+0.25*far,0.60,max(far,0.55)*frame.params.z);
        col=mix(ground,zoned*(0.72+0.5*dot(ground,vec3f(0.5))),wash);
        col=mix(col,zoned,tape*(0.10+0.90*frame.params.z));
        col=mix(col,vec3f(0.96),tape*step(0.5,fract((i.local.x-i.local.z)/3.2))*0.55*(1.-far)*frame.params.z);
        emit=zoned*zoned*0.05*frame.params.z;
    } else if k==12.2 {
        if abs(i.face.x)>0.95 {
            let board=arena_display(i,footprint);
            col=board.rgb;
            emit=col*board.a*(1.78-brightness());
        }
    } else if k==12.3 {
        // The backs of the floodlights face the street.
        if i.face.z>0.95 {
            let pitch=vec2f(0.485,0.53);
            let perp=vec2f(i.local.x,i.local.y-0.85);
            let grid=perp/pitch-vec2f(0.5,0.);
            let lens=length((fract(grid+0.5)-0.5)*pitch);
            let lamp=cover(lens-0.191,max(footprint.x,footprint.y));
            col=mix(col,vec3f(0.86,0.89,0.96),lamp);
            emit=vec3f(0.929,0.958,1.)*lamp*(0.24+4.*(1.-brightness()));
        }
    } else if k==12.1 {
        // Two versions of a real fitting. A ribbed glass shade sits in
        // a bronze cage. Contemporary entrances use an opal strip.
        let dim=i.size.xyz;
        let side=abs(i.face.x)>0.5;
        let under=abs(i.face.y)>0.5;
        let xy=select(vec2f(select(i.local.x,i.local.z,side),i.local.y-0.5*dim.y),i.local.xz,under);
        let px=select(vec2f(select(footprint.x,footprint.z,side),footprint.y),footprint.xz,under);
        let extent=select(vec2f(select(dim.x,dim.z,side),dim.y),dim.xz,under);
        let margin=0.5*extent-abs(xy);
        let strip=dim.x>0.7;
        let inset=select(vec2f(0.026,0.041),vec2f(0.021,0.016),strip);
        let casing=cover(inset.x-margin.x,px.x)*cover(inset.y-margin.y,px.y);
        let bars=max(cover(abs(xy.x)-0.009,px.x),cover(abs(xy.y-0.021)-0.007,px.y));
        let glass=casing*select(1.-bars,1.,strip || under);
        let blur=smoothstep(0.05,0.18,max(px.x,px.y));
        let shade=mix(glass,select(0.53,0.75,strip),blur);
        let core=saturate(1.-1.55*length(xy/extent));
        let bronze=vec3f(0.206,0.164,0.121)*(0.67+noise.r);
        col=mix(bronze,col*(0.96+0.22*core),shade);
        metal=0.56*(1.-shade);
        rough=0.42-0.15*shade;
        emit=col*col*(0.08+(3.1+2.*core)*(1.-brightness()))*shade;
    } else if k==12. {
        emit=col*col*(0.22+i.tint.w+3.*(1.-brightness()));
    } else if k>=14. && k<14.2 {
        let bus=k>14.075;
        let body=i.local/i.size.xyz;
        let side=abs(body.x);
        let tip=abs(body.z);
        let look=normalize(frame.eye_time.xyz-p);
        let r=reflect(-look,n);
        let reflect_color=mix(vec3f(0.145,0.176,0.21),vec3f(0.63,0.79,0.94),smoothstep(-0.1,0.57,r.y));
        let pixel=dist*frame.fall.y;
        let fine=1.-smoothstep(0.019,0.064,pixel);
        let light_side=body.z<0.;
        let van=!bus && i.size.y>2.;
        let estate=i.size.y>=1.61 && i.size.y<2.;
        let axle=select(select(0.313,0.311,van),0.32,bus);
        let radius=select(select(0.211,0.154,van),0.138,bus);
        let wheel=vec2f(tip-axle,body.y-radius)*vec2f(select(select(2.97,2.23,van),3.29,bus),1.);
        let tire=length(wheel)/radius;
        let wheel_face=side>0.462 && tire<1.13;
        // A-pillar and rear quarter follow the rake of each shell. Use the
        // flat dimensions as a stable style key, even when crossing a slope.
        let fleet=fract(i.size.y*17.17);
        let tall=bus || van;
        let sill=select(select(0.604,0.46,van),0.389,bus);
        let top=select(select(0.917,0.776,van),0.799,bus);
        let height=saturate((body.y-sill)/(top-sill));
        let front_z=mix(select(-0.202,-0.215,estate),select(-0.049,-0.086,estate),height);
        let rear_z=mix(select(0.275,0.424,estate),select(0.118,0.357,estate),height);
        let a=select(select(front_z,mix(-0.304,-0.204,height),van),-0.454,bus);
        let c=select(select(rear_z,-0.139,van),0.454,bus);
        let flank=min(body.z-a,c-body.z);
        let screen=flank<0.;
        let arc=0.026-0.14*side*side;
        let lip=select(0.,arc+select(0.031,0.,light_side || tall),screen);
        let h=(body.y-sill-lip)/(top-sill-lip);
        let width=select(mix(0.411,select(0.34,0.358,estate),height),mix(0.405,0.375,height),tall);
        var edge=select(flank*1.95,width-side,screen);
        if !screen && !tall {
            edge=min(edge,(abs(body.z-0.025)-0.013)*2.);
            if estate {edge=min(edge,(abs(body.z-0.247)-0.01)*2.);}
        }
        if van && body.z> -0.139 {
            edge=select(-1.,min(side-0.043,0.372-side),body.z>0.46 && fleet<0.43 && body.y>0.55);
        }
        if bus && !screen {edge=min(edge,abs(fract(body.z*8.)-0.5)*0.5-0.014);}
        rough=0.29-frame.air.y*0.058;
        metal=0.25;
        if bus {
            let ribbon=body.y>0.353 && body.y<0.912;
            if ribbon {col=vec3f(0.89,0.904,0.872);}
            if body.y>0.37 && body.y<select(0.835,0.901,screen) {col=vec3f(0.068,0.075,0.084);}
            if !screen && body.x>0.4 && body.y>0.13 && body.y<0.798 {
                // The boarding and exit doors interrupt the lower stripe.
                let door=min(abs(body.z+0.408)*1.44,abs(body.z-0.105));
                if door<0.053 {
                    col=select(vec3f(0.074),vec3f(0.143,0.179,0.203),door>0.004 && door<0.046 && body.y>0.19);
                    edge=min(edge,min(door-0.004,0.046-door)*4.);
                }
            }
            if tip>0.47 && side<0.16 && abs(body.y-0.85)<0.031 {
                // "LOCAL" in the existing amber destination box.
                let uv=vec2f(body.x*sign(body.z)*59.375+9.5,(0.881-body.y)*80.64);
                let glyph=array<u32,5>(0x7249u,0x7b6fu,0x724fu,0x5befu,0x7249u);
                let x=u32(uv.x)%4u;
                let bits=glyph[min(4u,u32(uv.x)/4u)];
                let on=x<3u && (bits & (1u<<(3u*u32(uv.y)+x)))!=0u;
                emit=vec3f(1.,0.535,0.081)*mix(0.29,select(0.,0.96,on),1.-smoothstep(0.061,0.177,pixel));
            }
        }else{
            if van && body.z> -0.113 {
                let split=tip>0.494 && (side<0.008 || abs(body.y-0.441)<0.011);
                col*=select(1.,0.33,split || (side>0.385 && abs(body.z+0.096)<0.003));
                let trim=select(vec3f(0.114,0.322,0.35),vec3f(0.75,0.231,0.071),fleet>0.68);
                let stripe=body.y>0.279 && body.y<0.336;
                let fleet_band=body.y>0.58 && body.y<0.65 && fleet>0.452 && side>0.02;
                col=mix(col,trim,0.91*select(0.,1.,stripe || fleet_band));
                if tip>0.482 && side<0.37 {
                    let latch=abs(body.y-0.38)<0.02 && abs(body.x-0.089)<0.065;
                    let hinge=side>0.321 && abs(abs(body.y-0.58)-0.22)<0.018;
                    if latch || hinge {col=vec3f(0.134);}
                    if fleet>=0.43 && body.y>0.486 {
                        let lateral=abs(side-0.199)-0.137;
                        let rim=abs(body.y-0.68)-0.136;
                        let press=max(lateral,rim);
                        col*=1.-(1.-smoothstep(0.,0.017,abs(press)))*0.4;
                    }
                }
            }
            col=mix(col,reflect_color,smoothstep(0.22,1.,body.y)*0.17);
            if fine>0. && side>0.45 && !van {
                // Door cuts meet the pillars. Keep the pulls between the
                // wheel arches, with a small dark rebate under each one.
                let seam=min(abs(body.z-0.025),min(abs(body.z+0.21),abs(body.z-0.242)));
                let line=min(seam*2.5,abs(body.y-0.516));
                col*=1.-fine*0.48*(1.-smoothstep(0.002,0.006,line));
                let pull=min(abs(body.z+0.012),abs(body.z-0.195));
                let recess=max(pull*2.4,abs(body.y-0.465)*3.);
                col*=1.-fine*0.41*(1.-smoothstep(0.043,0.054,recess));
                if pull<0.018 && abs(body.y-0.47)<0.008 {col=mix(col,vec3f(0.79),0.63*fine);}
            }
        }
        if wheel_face || body.y<select(0.119,0.087,tall) {
            col=vec3f(0.083,0.087,0.095);
            if tire<0.646 && side>0.49 {
                let spoke=abs(sin(atan2(wheel.x,wheel.y)*select(5.,7.,fleet<0.42)));
                let alloy=max(smoothstep(0.45,0.67,spoke),step(0.55,tire));
                let hub=select(alloy,0.86,tire<0.185);
                col=vec3f(mix(0.53,0.18+0.61*hub,fine));
            }
            rough=0.5;
            metal=0.09;
        } else if side>0.491 && body.y>0.435 {
            if i.face.z>0.8 {col=vec3f(0.38,0.46,0.54);}
            if bus || n.y< -0.1 {col*=0.36;}
        } else if h>0. && h<1. && edge>0. && side<0.491 {
            let pane=vehicle_glass(body,h,edge,screen,bus,fleet,n,look,reflect_color,fine);
            col=pane.rgb;
            emit=vec3f(1.,0.85,0.68)*pane.a;
            rough=0.16;
            metal=0.32;
        } else if tip>0.419 {
            // Scale all four front panels to roughly the same bumper
            // height. Keep the lens centres beside the existing road beams.
            let level=select(select(1.,1.29,van),1.49,bus);
            let y=body.y*level;
            let swept=fleet>0.62 && !tall;
            let upright=!light_side && (estate || tall);
            let centre=select(select(0.33,0.344,swept),0.371,tall || upright);
            let half_width=select(select(0.109,0.099,swept),0.079,tall || upright);
            let half_height=select(select(0.057,0.046,swept),0.099,upright);
            let cy=select(select(0.367,0.387,estate),0.419,upright);
            let rise=(side-centre)*select(0.093,0.27,swept);
            let u=(side-centre)/half_width;
            let q=vec2f(u,(y-cy-rise)/half_height*(1.-0.18*u));
            let rim=dot(q*q,q*q);
            let plate_y=select(select(0.251,0.269,swept),0.335,!light_side && !van);
            let plate=vec2f(body.x*sign(body.z)/select(0.123,0.098,tall),(y-plate_y)/0.038);
            if rim<1. {
                let lights=max(1.-brightness(),max(frame.weather.y*0.46,frame.air.x*0.67));
                let aspect=half_width*i.size.x*level/(half_height*i.size.y);
                let lens=vehicle_lens(q,rim,aspect,light_side,swept || tall,fine,lights);
                col=lens.rgb;
                emit=col*col*select(0.,lens.a,k>14.01);
                rough=0.255;
                metal=0.18;
            } else if max(abs(plate.x),abs(plate.y))<1. {
                // Coaches have just two sizes. Distinguish their liveries too.
                let series=select(0.,floor(i.tint.g*8.)*0.31,bus);
                col=vehicle_plate(plate,fract(fleet+series),pixel);
                rough=0.54;
                metal=0.09;
            } else if y<0.593 {
                let apron=1.-smoothstep(0.195,0.212,y);
                col*=1.-0.51*apron*smoothstep(0.42,0.469,tip);
                if light_side {
                    // Slatted upright grille, split grille or high narrow
                    // trim over a lower intake. Dissolve the ribs first.
                    let split=!swept && !tall && fleet>0.31;
                    let gy=y-select(0.344,0.278,swept);
                    let span=select(select(0.192,0.215,split),0.245,tall);
                    let flare=gy*select(0.29,-0.49,swept);
                    let grille=max(abs(gy)-0.063,side-span-flare);
                    if grille<0.008 && (!split || side>0.012) {
                        let slot=select(y*38.,side*31.,split);
                        let rib=1.-smoothstep(0.034,0.231,abs(fract(slot)-0.5));
                        col=vec3f(0.122+fine*(0.218*rib-0.029));
                        if !swept && grille> -0.004 {col=mix(col,vec3f(0.635),fine*0.69);}
                        rough=0.43;
                    }
                    if swept && side<0.247 && abs(y-0.378)<0.016 {
                        col=vec3f(0.094+0.46*smoothstep(0.38,0.399,y));
                    }
                    let dy=y-0.253;
                    let vent=abs(vec2f(side-0.325-0.42*dy,dy)*vec2f(16.1,36.));
                    if fine>0. && max(vent.x,vent.y)<1. {
                        let recess=1.-smoothstep(0.63,1.,dot(vent*vent,vent*vent));
                        let trim=0.12+0.43*(1.-smoothstep(0.14,0.32,vent.y))*step(vent.x,0.69);
                        col=mix(col,vec3f(trim),fine*recess);
                    }
                } else if !van {
                    let lip=abs(y-0.428);
                    if side<0.319 && lip<0.011 {col*=0.49;}
                    if side<0.096 && abs(y-0.399)<0.008 {col=vec3f(0.61);}
                    if side>0.309 && side<0.392 && abs(y-0.245)<0.012 {col=vec3f(0.564,0.063,0.037);}
                }
            }
        }
        if k>14.01 && dist>90. && frame.sun.y<0.17 && frame.params.y<0.5 {
            // Once the two lenses occupy less than one pixel integrate
            // their glow over the leading edge of the moving vehicle.
            // Front and back stay on the correct ends through turns.
            let reach=min(1.54,dist*frame.fall.y*0.52);
            let wide=0.21+0.39*reach;
            let edge=cover((0.5-tip)*i.size.z-wide,max(0.38,footprint.z));
            let flank=smoothstep(0.04,0.27,side);
            let glass=select(vec3f(0.528,0.016,0.006),vec3f(0.77,0.758,0.648),light_side);
            let lit=smoothstep(90.,260.,dist)*(1.-smoothstep(-0.055,0.17,frame.sun.y));
            emit+=glass*edge*lit*(0.52+0.48*flank);
        }
        ao=0.4+0.6*smoothstep(0.,0.7,body.y);
    } else if k>=15. && k<16. {
        let local=i.local;
        let uv=local/i.size.xyz;
        let front=abs(i.face.z)>0.4;
        let x=select(local.z,local.x,front);
        let fine=1.-smoothstep(45.,255.,dist);
        let upright=abs(n.y)<0.5;
        if k==15. || k==15.5 || k==15.51 {
            // Rolled sheet, reinforced ends and weathered base.
            let rib=smoothstep(0.26,0.31,fract(x*3.57))-smoothstep(0.68,0.74,fract(x*3.57));
            let rim=min(i.size.x*0.5-abs(local.x),i.size.z*0.5-abs(local.z));
            let band=local.y<0.11 || i.size.y-local.y<0.11 || rim>0.09;
            col*=mix(1.,0.81+rib*0.27,fine);
            col*=select(1.,0.77,band);
            col*=0.87+0.13*smoothstep(0.,0.78,local.y);
            if k==15. && upright && uv.y>0.67 && uv.y<0.85 && fract(x*0.42)<0.22 {col=mix(col,vec3f(0.79),0.64);}
            if k>15. && upright {
                // Both ends of a through barn take equipment. Lift the
                // clerestory clear of the shutter box or omit it entirely.
                let base=max(i.size.y*0.54,select(0.,4.52,k==15.51 && front));
                let depth=min(i.size.y*0.24,(i.size.y-base)*0.76);
                if depth>0.31 {
                    let blank=abs(local.y-(base+0.5*depth))-0.5*depth;
                    let transom=cover(blank,footprint.y);
                    let panes=1.-strips(x,1.43,0.10,select(footprint.z,footprint.x,front));
                    col=mix(col,vec3f(0.19,0.31,0.37),transom*panes);
                }
            }
            rough=0.54; metal=0.32;
        } else if k==15.1 {
            let seam=fract(local.y*3.31);
            col*=mix(1.,0.78+0.19*seam-0.42*step(0.932,seam),fine);
            if upright && abs(uv.z)>0.42 && abs(uv.x)<0.43 && abs(uv.y-0.786)<0.046 && abs(fract(uv.x*4.)-0.5)<0.37 {col=vec3f(0.21,0.29,0.32);}
            if uv.y<0.046 {col=vec3f(0.23);}
            rough=0.49;metal=0.21;
        } else if k==15.2 {
            let angle=atan2(local.x,local.z);
            let rib=smoothstep(0.67,0.9,fract(local.y*6.2));
            col*=mix(1.,0.99-0.215*rib,fine);
            let pipe=fract(angle*1.9)<0.105;
            if pipe && upright {col*=0.76;}
            metal=0.53;rough=0.38;
        } else if k==15.3 {
            let pos=i.local.xz+i.size.xz*0.5;
            let pitch=i.size.xz/max(vec2f(1.),round(i.size.xz/vec2f(1.14,1.72)));
            let across=strips(pos.x,pitch.x,0.052,footprint.x);
            let along=strips(pos.y,pitch.y,0.052,footprint.z);
            let rail=max(across,along);
            let border=i.size.xz*0.5-abs(i.local.xz);
            let edge=max(cover(border.x-0.077,footprint.x),cover(border.y-0.077,footprint.z));
            let cell=vec3f(0.084,0.157,0.245)*(0.87+0.37*noise.b);
            col=mix(cell,vec3f(0.438,0.499,0.536),max(rail*0.77,edge));
            // Matt cells: a glancing sky must not bleach a whole roof.
            rough=0.82;metal=0.;
        } else if k==15.4 && i.size.y<0.1 {
            col*=0.78+noise.b*0.24;
            rough=0.51;
        } else if k==15.4 {
            let panel=max(abs(uv.x)-0.34,abs(uv.y-0.67)-0.21);
            let lower=max(abs(uv.x)-0.33,abs(uv.y-0.23)-0.14);
            if panel<0.0 {
                col=select(vec3f(0.14,0.225,0.266),vec3f(0.84),abs(uv.x)<0.014 || abs(uv.y-0.67)<0.008);
                emit=(1.-brightness())*vec3f(0.21,0.099,0.032);
            }
            if abs(lower)<0.022 || abs(panel)<0.026 {col*=0.57;}
            if length((uv.xy-vec2f(0.369,0.417))*vec2f(1.,2.))<0.048 {col=vec3f(0.82,0.64,0.29);metal=0.67;}
        } else if k==15.6 {
            col=pasture(col,noise.r);
            col*=(0.44+0.88*noise.a+0.24*noise.g)*smoothstep(-0.5,0.63,uv.y);
        } else if k==15.7 {
            col*=0.59+0.37*noise.g+0.36*noise.b;
        } else if k==15.8 {
            let pane=glasshouse(i,footprint,n,noise);
            col=pane.rgb;
            emit=vec3f(0.72,0.857,0.538)*pane.a*(1.-brightness());
            rough=0.252;
            metal=0.18;
        } else if k==15.9 {
            // Ornamental pools use the existing depth-based reflection
            // pass. Two sizes of fountain basin and an elliptical pond.
            let t=frame.eye_time.w;
            let thaw=1.-smoothstep(0.34,0.84,frame.season.z);
            let near=1.-smoothstep(60.,142.,dist);
            if i.size.y>0.15 {
                // The central nozzle sprays up. The two spillways flow
                // down from the lip and narrow as the falling water speeds up.
                let jet=i.size.y<1.;
                let h=select(1.-uv.y,uv.y,jet);
                let drift=select(sqrt(max(0.,h)),h,jet);
                let flow=textureSampleLevel(grain,linear_repeat,
                    vec2f((p.x+p.z)*0.53,(drift-t*1.31)*0.54),detail_mip);
                let body=select(0.98-abs(uv.z)*1.34-h*0.35,1.-h*h*0.91,jet);
                if body*thaw<0.68*threshold+0.29-flow.r*0.31 || thaw<0.02 {discard;}
                let foam=saturate((flow.b-0.39)*2.8+0.31*h);
                col=mix(vec3f(0.24,0.57,0.66),vec3f(0.95,0.99,1.),foam);
                emit=vec3f(0.185,0.35,0.44)*(0.32+foam)*(0.68+0.58*brightness());
                rough=0.22;
            } else if near>0. && n.y>0.85 {
                let pond=i.size.x>9.;
                // Wave fronts coincide with the nozzle or the nearer spill.
                let source=vec2f(select(0.,1.395,i.size.x>4.),0.);
                let radius=length(abs(local.xz)-source);
                let chop=textureSampleLevel(grain,linear_repeat,p.xz*0.24+t*vec2f(0.016,-0.039),detail_mip+0.64);
                let ring=radius*20.-t*5.7+3.36*chop.r+2.7*noise.r;
                let splash=select(1.-smoothstep(0.05,0.44,radius+0.16*(chop.r-0.65)),0.,pond);
                let ripple=select(sin(ring)/(1.+radius*1.46),0.,pond);
                let foam=saturate(splash*(0.24+1.45*chop.g)+ripple*0.19);
                let wave_strength=near*thaw;
                let tilt=(chop.bg-0.5)*0.43+(noise.rg-0.5)*0.11+vec2f(ripple*0.23);
                n=normalize(n+vec3f(tilt.x,0.,tilt.y)*wave_strength);
                col=mix(col,vec3f(0.84,0.972,1.),foam*wave_strength);
                rough=0.125+0.24*foam;
                film=(0.70+0.24*chop.g)*wave_strength;
                if !pond {
                    emit=vec3f(0.07,0.33,0.42)*(0.44+1.1*foam)*wave_strength*(1.-brightness()*0.92);
                }
            }
        }
        col*=0.88+0.2*noise.g+0.073*noise.a;
    } else if k==13.1 {
        let edge=min(i.size.x*0.5-abs(i.local.x),i.size.z*0.5-abs(i.local.z));
        let rim=1.-smoothstep(0.38,0.63,edge);
        let stripe=smoothstep(0.52,0.58,fract((i.local.x+i.local.z)/3.4));
        return finish(mix(col*col*(0.56+stripe*0.32),vec3f(0.73)+col*0.27,rim));
    } else if k==13. {
        return finish(col*col*1.27);
    }
    if (k>=9. && k<10.) || k==10.2 {
        // Cultivated greens share the muted cast of the open country.
        col=mix(vec3f(dot(col,vec3f(0.27,0.63,0.10))),col,0.80)*vec3f(0.99,0.945,0.96);
    }
    return finish_object(i,n,col,rough,metal,ao,emit,film,noise,dist);
}

fn finish_object(i:Out,n:vec3f,albedo:vec3f,roughness:f32,metallic:f32,ao:f32,
                 light:vec3f,film:f32,noise:vec4f,dist:f32)->vec4f {
    let p=i.world;
    let k=i.size.w;
    var col=albedo;
    var rough=roughness;
    var metal=metallic;
    var emit=light;
    if n.y>0.72 && (k==0. || (k>=3. && k<4.3) || k==6.1 || k==15.5 || k==15.51) {
        // Sun, soot and rain bring pale decks toward one weathered grey. Bare
        // white slabs would otherwise be the brightest thing in the city.
        let value=dot(col,vec3f(0.27,0.63,0.10));
        let aged=select(value,0.36+(value-0.36)*0.24,value>0.36)*(0.86+0.20*noise.b+0.08*noise.g);
        col*=aged/max(value,0.001);
        rough=max(rough,0.74);
        metal*=0.25;
    }
    // Dust exposed, upward-facing surfaces only. Do this after material
    // evaluation so flat and pitched roofs, yards and planting beds agree.
    let paved=k==7. || k==7.2 || k==7.22 || k==7.25;
    let exterior=k<12. || (k>=15. && k<16.) || k==14. || k==14.005;
    if exterior && !paved && k!=8. {
        let exposed=smoothstep(0.28,0.89,n.y);
        let foliage=k>=1. && k<1.9 && k!=1.7;
        if frame.air.y>0. {
            col*=1.-(0.054+exposed*0.084)*frame.air.y;
            rough*=1.-exposed*frame.air.y*0.36;
        }
        if frame.season.w>0. {
            let depth=frame.season.w;
            let grain=(noise.r-0.5)*0.42+(noise.b-0.5)*0.18;
            var cover=exposed*smoothstep(0.15,0.83,depth+grain);
            if foliage {
                let fraction=saturate(i.local.y/i.size.y);
                let branch=smoothstep(-0.17,0.83,n.y+grain+fraction*0.28);
                cover=depth*branch*mix(0.37,0.84,fraction);
            }
            // Stone paving is walked clear and parked cars only carry a dusting.
            if (k>=11. && k<11.5) || k==14. || k==14.005 {cover*=0.56;}
            let ice=vec3f(0.811,0.863,0.924)*(0.87+0.161*noise.g+0.084*noise.b);
            col=mix(col,ice,cover);
            rough=mix(rough,0.72,cover);
            metal*=1.-cover;
            emit*=1.-cover*0.79;
        }
    }
    // The final rows are indexed by frontage. An unpowered house remains
    // dark even if a neighbouring block has its own connection.
    if frame.sun.y<0.17 && frame.params.y<0.5 && i.tag>0u && i.tag<131072u && any(emit>vec3f(0.)) {
        let lot=i.tag-1u;
        let power=textureLoad(district_light,vec2u(lot%160u,160u+lot/160u),0).r;
        emit*=mix(power,1.,brightness());
    }
    if frame.params.y<0.5 {
        let city=(p.xz+5120.)/10240.;
        let built=textureSampleLevel(paving_map,linear_repeat,clamp(city,vec2f(0.0003),vec2f(0.9997)),0.).r;
        if built>0. {
            let ground=textureLoad(heights,vec2i((p.xz+5120.)*0.125+0.5),0).r;
            canyon=built*exp(-max(p.y-ground,0.)/19.)*(1.-0.45*saturate(n.y));
        }
    }
    var c=lit(p,n,col,rough,metal,ao,emit);
    if film>0. {
        let view=normalize(frame.eye_time.xyz-p);
        let sky=sky_color(reflect(-view,n));
        let grazing=pow(1.-saturate(dot(view,n)),3.);
        c+=sky*film*(0.036+0.22*grazing);
    }
    let result=finish(atmosphere(data_color(c,p,i.tag),dist,p.y));
    return vec4f(result.rgb,1.-film*0.44);
}

// Plots drawn on the ground while the player builds. Each is one instance: a
// procedural sheet which follows the land, or lies flat on a finished pad.
struct Sheet {
    @builtin(position) clip:vec4f,
    @location(0) local:vec2f,
    @location(1) world:vec3f,
    @location(2) @interpolate(flat) size:vec4f,
    @location(3) @interpolate(flat) tint:vec4f,
}
struct Plot {
    @location(2) base:vec4f,
    @location(3) size:vec4f,
    @location(4) tint:vec4f,
}
@vertex fn sheet_vertex(@builtin(vertex_index) id:u32,i:Plot)->Sheet {
    let cell=id/6u;
    var corners=array<vec2u,6>(vec2u(0,0),vec2u(0,1),vec2u(1,0),vec2u(1,0),vec2u(0,1),vec2u(1,1));
    let grid=vec2f(vec2u(cell%4u,cell/4u)+corners[id%6u]);
    let local=(grid/4.-0.5)*i.size.xz;
    var p=i.base.xyz+rotate(vec3f(local.x,0.,local.y),i.base.w);
    p.y=terrain_at(p.xz).x+0.3;
    // Rise a little toward the eye, so the sheet never sinks into the ground.
    let eye=frame.eye_time.xyz-p;
    let away=length(eye);
    let near=p+eye/away*min(away*0.0035,9.);
    return Sheet(frame.vp*vec4f(near,1.),local,p,i.size,i.tint);
}
@fragment fn sheet_fragment(i:Sheet)->@location(0) vec4f {
    let kind=i.size.w;
    let away=view_distance(i.world);
    let count=max(round(i.size.xz/8.),vec2f(1.));
    let at=(i.local/i.size.xz+0.5)*count;
    let edge=min(i.size.x*0.5-abs(i.local.x),i.size.z*0.5-abs(i.local.y));
    let pixel=max(fwidth(i.local.x)+fwidth(i.local.y),0.01)*0.5;
    let rim=1.-smoothstep(0.35,0.35+pixel,edge-max(0.25,pixel*0.7));
    // Only unassigned land shows subdivisions. After painting, a border
    // means one development parcel, regardless of its frontage.
    let inner=grid_line(at)*(1.-smoothstep(420.,1300.,away))*select(0.,1.,kind==0. || kind==5.);
    var fill=0.10;
    var line=0.21;
    var border=0.53;
    var colour=i.tint.rgb;
    if kind==1. {
        // Zoned and waiting for a building.
        fill=0.45; line=0.; border=0.95;
    } else if kind==2. {
        // Cover the old grid as the brush cuts new frontage boundaries.
        fill=0.80; line=0.; border=1.;
    } else if kind==3. {
        // About to be removed.
        let stripe=smoothstep(0.42,0.58,fract((i.local.x+i.local.y)/4.));
        fill=0.24+0.34*stripe; line=0.; border=1.;
    } else if kind==4. {
        // Built up already: only a coloured kerb.
        fill=0.10; line=0.; border=0.9;
    } else if kind==5. {
        // A place suggested by the tutorial.
        let beat=0.5+0.5*sin(frame.eye_time.w*3.);
        fill=0.10+0.12*beat; line=0.30; border=0.7+0.3*beat;
    }
    let bright=mix(colour,vec3f(1.),select(0.42,0.83,kind==2.));
    let tone=mix(colour,bright,max(rim,inner));
    let alpha=max(max(fill,inner*line),rim*border)*(1.-smoothstep(3000.,5200.,away));
    if alpha<0.004 {discard;}
    return vec4f(sqrt(max(tone,vec3f(0.)))*mix(0.80,1.,brightness()),alpha);
}
