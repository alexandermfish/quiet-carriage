fn cloud_material(uv:vec2<f32>,variant:f32,light:Light)->vec4<f32> {
    // Broad analytic volumes; continuous edges and light, no pixel grid or noise.
    let q=uv;
    let p=(q-0.5)*vec2(2.6,2.0);
    let centers=array<vec3<f32>,13>(
        vec3(-0.78,0.30,0.24),vec3(-0.55,0.12,0.34),vec3(-0.30,-0.10,0.36),
        vec3(-0.14,-0.45-variant*0.10,0.30),vec3(0.12,-0.60,0.23),
        vec3(0.25,-0.23,0.36),vec3(0.47,0.06,0.32),vec3(0.72,0.28,0.25),
        vec3(0.,0.32,0.58),vec3(-0.70,-0.03,0.18),vec3(-0.34,-0.35,0.18),
        vec3(0.40,-0.20,0.16),vec3(0.75,0.13,0.16));
    var edge=10.;var gradient=vec2(0.);
    for(var i=0u;i<13u;i++) {
        let drift=vec2(sin(f32(i)*7.+variant*13.)*0.06,cos(f32(i)*5.+variant*11.)*0.05);
        let d=p-centers[i].xy-drift;let radius=centers[i].z;
        let sdf=length(d)-radius;
        let blend=clamp(0.5+0.5*(sdf-edge)/0.08,0.,1.);
        edge=mix(sdf,edge,blend)-0.08*blend*(1.-blend);
        // Compact overlapping volume caps share one smooth normal field.
        let support=max(1.-dot(d,d)/(radius*radius),0.);
        gradient += -4.*d*support/radius;
    }
    let normal=normalize(vec3(p.x*1.2-gradient.x*0.035,p.y-gradient.y*0.035,0.9));
    edge=max(edge,p.y-(0.42+sin(p.x*5.+variant*6.)*0.025));
    if edge>0. { discard; }
    if world.debug.x==3. {return vec4(0.,0.,0.,1.);}
    if world.debug.x==1. {return vec4(normal*0.5+0.5,1.);}
    if world.debug.x==2. {return vec4(0.82,0.85,0.91,1.);}
    let facing=max(dot(normal,normalize(world.sun.xyz)),0.);
    let sun_facing=smoothstep(0.08,0.30,facing)*0.50+smoothstep(0.58,0.76,facing)*0.50;
    let moon_facing=max(dot(normal,normalize(world.moon.xyz)),0.);
    let twilight=light.twilight;
    let shadow=mix(mix(vec3(0.018,0.035,0.065),vec3(0.32,0.42,0.58),light.day),vec3(0.055,0.14,0.18),twilight*0.80);
    let warm=mix(vec3(1.,0.98,0.88),vec3(1.,0.42,0.10),twilight);
    let solar=max(light.day,twilight*0.65);
    let shade=shadow + warm*sun_facing*solar*0.70 + vec3(0.14,0.20,0.32)*moon_facing*max(world.moon.w,0.)*world.debug.w;
    let rim=smoothstep(-0.07,-0.01,edge)*sun_facing*twilight;
    return vec4(shade+vec3(0.90,0.62,0.27)*rim,1.);
}
