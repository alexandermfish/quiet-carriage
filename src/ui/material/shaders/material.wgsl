// Overlapping samples of authored paint form the deep ceiling. Normalising the
// weights makes a continuous opaque sheet; no mirrored edges or procedural lobes.
fn ceiling_paint(p: vec2<f32>) -> vec3<f32> {
    let cell=floor(p);
    var paint=vec3(0.); var weight=0.;
    for(var y=-1; y<=1; y+=1) {
        for(var x=-1; x<=1; x+=1) {
            let centre=cell+vec2(f32(x),f32(y))+vec2(0.5);
            let delta=p-centre;
            let uv=delta/vec2(2.4,4.8)+vec2(0.5,0.55);
            let edge=vec2(1.)-smoothstep(vec2(1.),vec2(1.5),abs(delta));
            let sample=textureSampleLevel(colour,nearest_sampler,clamp(uv,vec2(0.),vec2(1.)),0.);
            let inside=all(uv>vec2(0.)) && all(uv<vec2(1.));
            let a=select(0.,sample.a*sample.a*edge.x*edge.y,inside && sample.a>0.01);
            paint+=sample.rgb*a; weight+=a;
        }
    }
    return paint/max(weight,0.0001);
}
@fragment fn fragment(in: Vertex) -> @location(0) vec4<f32> {
    let light=lighting(); let kind=u32(in.material.x);
    if kind==0u { if world.debug.x==3. { return vec4(0.,0.,0.,1.); } return vec4(sky(in.screen,light),1.); }
    if kind==1u { let cloud=cloud_material(in.uv,in.material.w,light); return vec4(cloud.rgb,cloud.a*in.material.y); }
    var texel=textureSample(colour,nearest_sampler,in.uv);
    if kind==14u { texel=vec4(ceiling_paint(in.uv),1.); }
    if kind==13u || kind==14u {
        if world.debug.x==1. { return vec4(0.5,0.5,1.,texel.a*in.material.y); }
        if world.debug.x==2. { return vec4(texel.rgb,texel.a*in.material.y); }
        if world.debug.x==3. { return vec4(0.,0.,0.,texel.a*in.material.y); }
        // Preserve the painted volume. Broad sky illumination, not inferred
        // normals or new procedural lobes; baked light remains a draft limitation.
        let night=vec3(0.045,0.075,0.14)+vec3(0.025,0.035,0.055)*max(world.moon.w,0.);
        let daytime=mix(vec3(1.),vec3(0.70,0.76,0.84),world.weather.y);
        var painted=texel.rgb*mix(night,daytime,light.day);
        painted=mix(painted,painted*vec3(1.14,0.85,0.73),light.twilight*0.32);
        let haze=select((1.-in.material.w)*0.12,0.,kind==14u);
        painted=mix(painted,sky(in.screen,light),haze);
        return vec4(painted,texel.a*in.material.y);
    }
    if kind==11u {
        // This finite station export has a column-wide exit feather baked into
        // its alpha. Its solid bottom datum supplies that factor. Undo only the
        // feather, retaining roof/sky silhouette alpha and a defined hard exit.
        let dimensions=vec2<f32>(textureDimensions(colour));
        let foot=textureSample(colour,nearest_sampler,vec2(in.uv.x,1.-0.5/dimensions.y)).a;
        texel.a=select(0.,clamp(texel.a/max(foot,0.0001),0.,1.),foot>0.0001);
    }
    if kind==4u { texel=mechanical_drivers(in.uv,texel); }
    if texel.a<0.01 { discard; }
    // Diagnostic source colours: no inferred normals or baked light correction.
    if kind==12u { return texel; }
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
    if kind==15u { normal=normalize(vec3(0.,-0.35,0.94)); }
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
