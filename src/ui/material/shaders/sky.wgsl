fn sky(screen: vec2<f32>, light: Light) -> vec3<f32> {
    // Derive the horizon from the projected train's measured rail contact.
    let rail_y=(world.train.y+world.train.w*(594./724.))/world.size.y;
    let height = clamp(screen.y / max(rail_y,0.01),0.,1.);
    var top = mix(vec3(0.004,0.009,0.033),vec3(0.10,0.47,0.82),light.day);
    top=mix(top,vec3(0.025,0.085,0.12),light.twilight*(1.-light.day)*0.65);
    var horizon = mix(vec3(0.025,0.045,0.10),vec3(0.50,0.78,0.92),light.day);
    horizon = mix(horizon,vec3(0.95,0.24,0.09),light.twilight * 0.8);
    var result = mix(top,horizon,pow(height,1.7));
    let body = select(world.moon,world.sun,light.day>0.5);
    let celestial = vec2(0.5 + body.x * 0.4,0.52 - max(body.w,0.)*0.41);
    let distance = length((screen-celestial)*vec2(world.size.x/world.size.y,1.));
    let disc = 1.-smoothstep(0.018,0.020,distance);
    let visible = select(1.,smoothstep(0.018,0.020,length((screen-celestial-vec2(0.04*world.debug.w,0.))*vec2(world.size.x/world.size.y,1.))),light.day < 0.5);
    // Three restrained stylised shafts, no blur buffers or ray marching.
    // Shared celestial position and solar elevation keep them tied to the light.
    let delta=screen-celestial;
    if delta.y>0.015 && world.debug.z>0.5 {
        let slope=delta.x/max(delta.y,0.015);
        let fan=(1.-smoothstep(0.025,0.10,abs(slope+0.48)))+(1.-smoothstep(0.025,0.09,abs(slope-0.04)))+(1.-smoothstep(0.025,0.10,abs(slope-0.56)));
        let length_fade=(1.-smoothstep(0.08,0.58,delta.y))*smoothstep(0.015,0.06,delta.y);
        result += vec3(1.,0.76,0.40)*fan*length_fade*light.day*(1.-world.weather.x)*0.055;
    }
    result = mix(result, mix(vec3(0.65,0.76,0.94),vec3(1.,0.78,0.35),light.day),disc*visible*smoothstep(-0.01,0.03,body.w)*(1.-world.weather.x*0.8));
    result = mix(result,mix(vec3(0.02,0.035,0.06),vec3(0.25,0.32,0.39),light.day),world.weather.x*0.38);
    if world.weather.y>0.01 {
        let rain_uv=screen*vec2(210.,100.)+vec2(world.weather.w*2.,world.weather.w*17.);
        let cell=fract(rain_uv);
        let drop=step(cell.x,0.04)*step(cell.y,0.30)*world.weather.y;
        result=mix(result,vec3(0.40,0.48,0.57),drop*0.25);
    }
    return result;
}
