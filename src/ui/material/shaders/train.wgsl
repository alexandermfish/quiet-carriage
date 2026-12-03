fn inside(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> bool { return all(p >= a) && all(p <= b); }
fn train_emission(uv: vec2<f32>) -> f32 {
    // Five windows on each coach plus the two cab panes and front lamp.
    if uv.y > 0.580 && uv.y < 0.652 {
        for(var i=0u;i<5u;i++) {
            let x=0.078+f32(i)*0.0515;
            if uv.x>x && uv.x<x+0.039 { return 0.9; }
            let x2=0.398+f32(i)*0.049;
            if uv.x>x2 && uv.x<x2+0.036 { return 0.9; }
        }
    }
    if inside(uv,vec2(0.721,0.558),vec2(0.748,0.616)) { return 0.7; }
    if inside(uv,vec2(0.952,0.727),vec2(0.970,0.737)) { return 1.5; }
    return 0.;
}
fn train_normal(uv: vec2<f32>) -> vec3<f32> {
    let roof=1.-smoothstep(0.50,0.57,uv.y);
    let boiler=smoothstep(0.75,0.79,uv.x)*(1.-smoothstep(0.89,0.95,uv.x));
    let curve=boiler*(1.-smoothstep(0.54,0.72,uv.y))*0.45;
    let nose=smoothstep(0.91,0.995,uv.x)*(1.-smoothstep(0.70,0.78,uv.y));
    return normalize(vec3(nose*0.65,-roof*0.8-curve,1.));
}
fn mechanism(uv: vec2<f32>, original: vec3<f32>, aspect: f32) -> vec3<f32> {
    let p=vec2(uv.x,uv.y*aspect); let y=0.784*aspect;
    if p.x<0.760 || p.x>0.895 || abs(p.y-y)>0.022 { return original; }
    var base=original;
    if p.x>0.7860 && p.x<0.8740 && abs(p.y-y)<0.0033 { base=vec3(0.020,0.025,0.036); }
    let angle=world.travel*4.5; let spin=vec2(cos(angle),sin(angle));
    let centers=array<f32,3>(0.7860,0.8300,0.8740);
    for(var i=0u;i<3u;i++) {
        let d=p-vec2(centers[i],y); let r=length(d);
        if r<0.0202 {
            base=vec3(0.022,0.027,0.038);
            if r<0.0180 { base=original; }
            if r<0.0158 {
                let rotated=vec2(d.x*spin.x+d.y*spin.y,-d.x*spin.y+d.y*spin.x);
                let source_uv=vec2(centers[i]+rotated.x,(y+rotated.y)/aspect);
                base=textureSampleLevel(colour,nearest_sampler,source_uv,0.).rgb;
            }
        }
    }
    let pin=spin*0.0075;
    if p.x>0.7860+pin.x && p.x<0.8740+pin.x && abs(p.y-y-pin.y)<0.0022 { base=vec3(0.16,0.10,0.06); }
    if p.x>0.7860+pin.x && p.x<0.8740+pin.x && abs(p.y-y-pin.y)<0.0009 { base=vec3(0.64,0.40,0.18); }
    for(var i=0u;i<3u;i++) { if length(p-vec2(centers[i],y)-pin)<0.0023 { base=vec3(0.63,0.713,0.70); } }
    return base;
}
