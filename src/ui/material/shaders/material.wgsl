// Join quiet source-edge zones in the same orientation. Premultiplied blending
// avoids introducing colour from transparent pixels at the overlapping skyline.
fn landscape_texel(uv: vec2<f32>) -> vec4<f32> {
    let overlap = 0.12;
    let x = overlap + uv.x * (1. - overlap);
    let a = textureSample(colour, nearest_sampler, vec2(x, uv.y));
    let b = textureSample(colour, nearest_sampler, vec2(x - (1. - overlap), uv.y));
    let weight = smoothstep(1. - overlap, 1., x);
    let alpha = mix(a.a, b.a, weight);
    let premultiplied = mix(a.rgb * a.a, b.rgb * b.a, weight);
    return vec4(premultiplied / max(alpha, 0.0001), alpha);
}
@fragment fn fragment(in: Vertex) -> @location(0) vec4<f32> {
    let light=lighting(); let kind=u32(in.material.x);
    if kind==0u { if world.debug.x==3. { return vec4(0.,0.,0.,1.); } return vec4(sky(in.screen,light),1.); }
    if kind==8u { return vec4(0., 0., 0., in.material.w); }
    if kind==1u { let cloud=cloud_material(in.uv,in.material.w,light); return vec4(cloud.rgb,cloud.a*in.material.y); }
    var texel=textureSample(colour,nearest_sampler,in.uv);
    if kind==9u || kind==10u { texel=landscape_texel(in.uv); }
    if kind==4u { texel=mechanical_drivers(in.uv,texel); }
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
    // Layer-specific broad planes avoid the former periodic sine-shaped relighting
    // of a complete painting. True terrain normals/shadow geometry are future work.
    if kind==9u { normal=normalize(vec3(0.,-0.35,0.94)); }
    if kind==10u { normal=normalize(vec3(0.,-0.65,0.76)); }
    if kind==4u { normal=train_normal(in.uv); emission=train_emission(in.uv); }
    if kind==6u || kind==7u { normal=normalize(vec3(0.,-0.72,0.70)); }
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
    if kind==3u {
        let rush=smoothstep(3.2,5.2,world.debug.y);
        let lane=sin(in.screen.y*world.size.y*0.23);
        let streak=pow(max(sin(in.uv.x*24.+world.weather.w*4.),0.),14.);
        result += albedo*streak*smoothstep(0.94,1.,lane)*rush*0.18;

    }
    result += vec3(1.0,0.48,0.12)*emission*(1.-light.day)*1.3;
    return vec4(result,select(texel.a,1.,texel.a>0.98));
}
