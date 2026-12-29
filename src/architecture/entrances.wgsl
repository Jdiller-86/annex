// A recessed doorway looks into a short hall. Trace only the rays through
// glass. Floor, furniture, walls and ceiling keep their own depth while
// turning past a door. No additional geometry or per-tenant draw calls.
fn room_panel(index:u32,at:vec2f,lod:f32,layer:i32)->vec4f {
    let tile=vec2f(f32(index%8u),f32(index/8u));
    let uv=tile+(vec2f(6.)+116.*saturate(at))/128.;
    return textureSampleLevel(detail_map,linear_repeat,uv*0.125,layer,lod);
}

// Flats have a common hall, retail units have a till, banks and offices
// share a reception desk. Public services have a waiting area.
fn hall_kind(k:f32)->u32 {
    if public_lobby(k) {return 3u;}
    if k==3. {return 0u;}
    return select(2u,1u,k>3.5 && k<=3.53125);
}

fn entrance_hall(k:f32,kind:u32,at:vec2f,ray:vec3f,span:vec2f,px:vec2f,seed:f32)->vec3f {
    let depth=select(4.34,6.08,kind==1u);
    let slot=16u*kind+4u*u32(seed*4.);
    let uv=saturate(at/span);
    let rd=ray/vec3f(span,depth);
    let side=select(uv,1.-uv,rd.xy>vec2f(0.))/max(abs(rd.xy),vec2f(0.0001));
    let back=1./max(0.0001,rd.z);
    let t=min(back,min(side.x,side.y));
    let hit=saturate(vec3f(uv,0.)+t*rd);
    let spread=max(0.001,max(px.x,px.y));
    let lod=clamp(log2(spread*65./max(0.45,ray.z)),0.,2.36);
    var colour=vec3f(0.);
    if side.y<t+0.0001 {
        let p=vec2f(hit.x*span.x,hit.z*depth);
        let joint=max(strips(p.x,0.67,0.012,spread*2.),strips(p.y,0.67,0.012,spread*2.));
        if ray.y>0. {
            let panel=cover(abs(hit.x-0.5)-0.197,spread)*strips(p.y+0.81,2.04,0.43,spread);
            colour=mix(vec3f(0.84,0.83,0.74)*(1.-0.24*joint),vec3f(1.74,1.65,1.4),panel);
        } else {
            let width=abs(p.x-0.5*span.x);
            let rug=cover(width-0.947,spread)*cover(abs(p.y-1.01)-0.661,spread*2.);
            let felt=vec3f(0.137,0.172,0.176)*(1.-0.28*strips(p.y,0.079,0.018,spread*2.));
            let stone=mix(vec3f(0.64,0.56,0.436),vec3f(0.526,0.56,0.582),seed);
            colour=mix(stone*(1.-0.451*joint),felt,rug);
            colour*=0.6+0.4*smoothstep(0.,0.21,0.5*span.x-width);
        }
    } else {
        let along=side.x<back;
        let plane=select(0u,select(1u,2u,ray.x>0.),along);
        let coord=vec2f(select(hit.x,hit.z,along),hit.y);
        colour=room_panel(slot+plane,coord,lod,2).rgb;
        if along && kind==1u {
            // Stock belongs to the tenant whose sign faces the street.
            // Keep the central aisle and front door free of displays.
            let tenant=u32(round((k-3.5)*512.))-1u;
            let stand=display_fittings(tenant,coord*vec2f(2.,1.),true,lod,2.,seed);
            colour=colour*(1.-stand.a)+stand.rgb;
        }
        let edge=min(min(coord.x,1.-coord.x),min(coord.y,1.-coord.y));
        colour*=select(0.877,0.729,along)*(0.64+0.36*smoothstep(0.,0.087,edge));
    }
    colour*=1.-0.35*hit.z;
    let furniture=select(1.64,2.14,kind==2u);
    if t*ray.z>furniture {
        var point=uv+rd.xy*furniture/max(ray.z,0.0001);
        if seed>0.5 {point.x=1.-point.x;}
        let object=room_panel(slot+3u,point,lod,2);
        colour=colour*(1.-object.a)+object.rgb*0.812;
    }
    return colour;
}
