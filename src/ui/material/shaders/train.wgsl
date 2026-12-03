fn inside(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> bool {
    return all(p >= a) && all(p <= b);
}

fn train_emission(uv: vec2<f32>) -> f32 {
    let p = uv * vec2(2172., 724.);
    for (var i = 0u; i < 5u; i++) {
        let x = 339. + f32(i) * 155.;
        if inside(p, vec2(x, 348.), vec2(x + 103., 411.)) {
            return 0.12;
        }
    }
    if inside(p, vec2(1342., 320.), vec2(1411., 377.)) {
        return 0.09;
    }
    return 0.;
}

fn train_normal(uv: vec2<f32>) -> vec3<f32> {
    let p = uv * vec2(2172., 724.);
    let roof = 1. - smoothstep(242., 305., p.y);
    let boiler = smoothstep(1440., 1490., p.x) * (1. - smoothstep(1960., 2010., p.x));
    let curve = boiler * (1. - smoothstep(301., 403., p.y));
    return normalize(vec3(0., -roof * 0.55 - curve * 0.45, 1.));
}

// Mechanical draft anchors in the original 2172 x 724 source texture.
fn draft_ink_over(under: vec4<f32>, ink: vec3<f32>, coverage: f32) -> vec4<f32> {
    let remaining_alpha = under.a * (1.0 - coverage);
    let alpha = coverage + remaining_alpha;
    return vec4((ink * coverage + under.rgb * remaining_alpha) / max(alpha, 0.0001), alpha);
}

fn draft_edge(distance: f32, radius: f32, half_pixel: f32) -> f32 {
    return 1.0 - smoothstep(radius - half_pixel, radius + half_pixel, distance);
}

fn mechanical_drivers(uv: vec2<f32>, under: vec4<f32>) -> vec4<f32> {
    let source_size = vec2(2172.0, 724.0);
    let source_px = uv * source_size;
    let axle_y = 526.6;
    let centers = array<vec2<f32>, 3>(
        vec2(1524.0, axle_y), vec2(1667.8, axle_y), vec2(1812.4, axle_y),
    );
    if source_px.x < 1445.0 || source_px.x > 1892.0 || abs(source_px.y - axle_y) > 74.0 {
        return under;
    }
    let display_scale = world.train.z / source_size.x;
    let half_pixel = 0.52 / max(display_scale, 0.05);
    // Source Y increases downwards. Positive phase moves the bottom of the tyre leftwards.
    let cos_phase = cos(world.travel);
    let sin_phase = sin(world.travel);
    let crank = 23.5 * vec2(cos_phase, sin_phase);
    var paint = under;
    for (var i = 0u; i < 3u; i++) {
        let delta = source_px - centers[i];
        let radius = length(delta);
        if radius < 54.0 + half_pixel {
            let inverse = vec2(
                 delta.x * cos_phase + delta.y * sin_phase,
                -delta.x * sin_phase + delta.y * cos_phase,
            );
            let moved = textureSampleLevel(colour, nearest_sampler, (centers[i] + inverse) / source_size, 0.0);
            paint = vec4(mix(paint.rgb, moved.rgb, draft_edge(radius, 54.0, half_pixel)), paint.a);
        }
    }

    // All three crankpins use the same throw and phase. The coupling rod stays rigid.
    let first = centers[0] + crank;
    let last = centers[2] + crank;
    let closest = vec2(clamp(source_px.x, first.x, last.x), first.y);
    let rod_distance = length(source_px - closest);
    let edge_ink = vec3(0.048, 0.041, 0.036);
    let rod_ink = vec3(0.217, 0.192, 0.168);
    paint = draft_ink_over(paint, edge_ink, draft_edge(rod_distance, 5.1, half_pixel));
    paint = draft_ink_over(paint, rod_ink, draft_edge(rod_distance, 2.85, half_pixel));
    for (var i = 0u; i < 3u; i++) {
        let pin_distance = length(source_px - (centers[i] + crank));
        paint = draft_ink_over(paint, edge_ink, draft_edge(pin_distance, 7.5, half_pixel));
        paint = draft_ink_over(
            paint, vec3(0.275, 0.247, 0.212), draft_edge(pin_distance, 5.0, half_pixel),
        );
    }
    return paint;
}
