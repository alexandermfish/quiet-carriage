// Shape the bank with an asymmetric crest, a lower shoulder, and loose tails.
fn cloud_material(uv: vec2<f32>, variant: f32, light: Light) -> vec4<f32> {
    let x = select(uv.x, 1.0 - uv.x, variant > 0.5);
    let y = uv.y;
    let shift = (variant - 0.5) * 0.16;
    let envelope = smoothstep(0.02, 0.30, x) * (1.0 - smoothstep(0.60, 0.98, x));
    let crest_x = x - 0.37 - shift;
    let shoulder_x = x - 0.65 + shift;
    let crest = 1.0 - smoothstep(0.02, mix(0.19, 0.31, variant), abs(crest_x + 0.3 * (y - 0.4)));
    let shoulder = 1.0 - smoothstep(0.02, 0.28, abs(shoulder_x));
    let ripple = sin(x * 27.0 + variant * 13.0) * 0.021
        + sin(x * 53.0 + variant * 5.0) * 0.009;
    let spine = 0.56 + x * (0.09 + shift) + ripple;
    let top = spine - envelope * (0.11 + crest * mix(0.15, 0.32, variant) + shoulder * mix(0.18, 0.06, variant));
    let bottom = spine + envelope * (0.09 + 0.018 * sin(x * 14.0 - variant * 9.0)) - ripple * 0.82;
    let edge = min(y - top, bottom - y);
    if edge <= 0.0 { discard; }
    let opacity = smoothstep(0.0, 0.018 + (1.0 - envelope) * 0.030, edge)
        * smoothstep(0.0, 0.42, envelope);
    let depth = clamp((y - top) / max(bottom - top, 0.01), 0.0, 1.0);

    // Two broad planes shade the bank, with an irregular break between them.
    let fold = 0.43 + x * 0.16 + 0.07 * sin(x * 16.0 + variant * 7.0);
    let face = smoothstep(fold - 0.12, fold + 0.13, depth);
    let normal = normalize(vec3(
        (x - 0.48) * select(1.65, -1.65, variant > 0.5),
        mix(0.65, -0.38, face), 0.9
    ));
    if world.debug.x == 3.0 { return vec4(0.0, 0.0, 0.0, opacity); }
    if world.debug.x == 1.0 { return vec4(normal * 0.5 + 0.5, opacity); }
    if world.debug.x == 2.0 { return vec4(0.82, 0.85, 0.91, opacity); }

    let sun = max(dot(normal, normalize(world.sun.xyz)), 0.0);
    let moon = max(dot(normal, normalize(world.moon.xyz)), 0.0);
    let rain = world.weather.y;
    let day_shadow = mix(vec3(0.37, 0.49, 0.63), vec3(0.24, 0.29, 0.36), rain);
    let shadow = mix(vec3(0.023, 0.039, 0.071), day_shadow, light.day);
    let warm = mix(vec3(1.0, 0.98, 0.91), vec3(1.0, 0.54, 0.28), light.twilight);
    let solar = max(light.day, light.twilight * 0.52) * (1.0 - rain * 0.56);
    let lit_plane = mix(0.75, 0.20, face) * (0.48 + sun * 0.52);
    let moonlight = vec3(0.08, 0.12, 0.20) * moon * max(world.moon.w, 0.0) * world.debug.w * mix(1.0, 0.34, face);
    return vec4(shadow + warm * lit_plane * solar + moonlight, opacity);
}
