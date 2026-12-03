@fragment fn fragment(in: Vertex) -> @location(0) vec4<f32> {
    let light=lighting(); let kind=u32(in.material.x);
    if kind==0u { if world.debug.x==3. { return vec4(0.,0.,0.,1.); } return vec4(sky(in.screen,light),1.); }
    if kind==1u { let cloud=cloud_material(in.uv,in.material.w,light); return vec4(cloud.rgb,cloud.a*in.material.y); }
    let texel=textureSample(colour,nearest_sampler,in.uv);
    if texel.a<0.01 { discard; }
    var normal=vec3(0.,0.,1.); var albedo=texel.rgb; var emission=0.;
    if kind==2u { // Broad hillside planes; no normals extracted from texture luminance.
        let slope=sin(in.uv.x*12.56637)*0.55;
        normal=normalize(vec3(slope,-0.65,0.65));
    }
    if kind==3u { // Ground/rail plane faces the sky; nearby grass has a raised face.
        normal=normalize(vec3(0.,-0.8,0.6));
        if in.uv.y>0.72 { normal=normalize(vec3(sin(in.uv.x*18.85)*0.18,-0.35,0.93)); }
    }
    if kind==4u { normal=train_normal(in.uv); albedo=mechanism(in.uv,albedo,in.material.z); emission=train_emission(in.uv);
        // Emit through cyan glass only. Preserve frames, body paint and dark seats.
        if in.uv.x<0.91 {
            let glass=select(0.,smoothstep(0.045,0.32,texel.g),texel.b>texel.r*1.3 && texel.g>texel.r*1.2);
            emission *= glass*0.72;
        } }
    if kind==5u { normal=normalize(vec3(0.,-0.22,0.97)); if in.uv.y<0.1 { emission=0.12; } }
    normal.x *= in.material.y;
    if world.debug.x==1. { return vec4(normal*0.5+0.5,texel.a); }
    if world.debug.x==2. { return vec4(albedo,texel.a); }
    if world.debug.x==3. { return vec4(vec3(1.,0.48,0.12)*emission,texel.a); }
    let diffuse=max(dot(normal,light.direction),0.);
    var illumination=light.ambient + light.colour * diffuse;
    if kind==2u { illumination=mix(illumination,light.ambient+light.colour*0.55,0.30); }
    var result=albedo*illumination;
    if kind==4u {
        let half_vector=normalize(light.direction+vec3(0.,0.,1.));
        result += vec3(0.025,0.028,0.030)*pow(max(dot(normal,half_vector),0.),24.)*light.day*max(world.sun.w,0.)*0.5;
    }
    // A bounded forward pool from the headlamp, limited to the ground material.
    if kind==3u {
        let lamp=(world.train.xy+world.train.zw*vec2(0.965,0.733))/world.size;
        let d=(in.screen-lamp)*vec2(world.size.x/world.size.y,1.);
        let beam=(1.-smoothstep(0.02,0.24,length(d)))*smoothstep(-0.02,0.04,d.x);
        result += albedo*vec3(0.65,0.34,0.10)*beam*(1.-light.day);
        let rush=smoothstep(3.2,5.2,world.debug.y);
        let lane=sin(in.screen.y*world.size.y*0.23);
        let streak=pow(max(sin(in.uv.x*24.+world.weather.w*4.),0.),14.);
        result += albedo*streak*smoothstep(0.94,1.,lane)*rush*0.18;

    }
    result += vec3(1.0,0.48,0.12)*emission*(1.-light.day)*1.3;
    return vec4(result,select(texel.a,1.,texel.a>0.98));
}
