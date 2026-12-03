// Analytic surface normals and material masks are authored in sprite coordinates.
// They are deliberately not inferred from painted brightness.
struct World { size: vec2<f32>, hour: f32, travel: f32, train: vec4<f32>, debug: vec4<f32>, sun: vec4<f32>, moon: vec4<f32>, weather: vec4<f32> }
@group(0) @binding(0) var<uniform> world: World;
@group(1) @binding(0) var colour: texture_2d<f32>;
@group(1) @binding(1) var nearest_sampler: sampler;
struct Vertex {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) screen: vec2<f32>,
    @location(2) @interpolate(flat) material: vec4<f32>,
}
@vertex fn vertex(@builtin(vertex_index) vertex_id: u32, @location(0) rect: vec4<f32>, @location(1) tex: vec4<f32>, @location(2) material: vec4<f32>) -> Vertex {
    let corners = array<vec2<f32>,6>(vec2(0.,0.),vec2(1.,0.),vec2(0.,1.),vec2(0.,1.),vec2(1.,0.),vec2(1.,1.));
    let p = corners[vertex_id]; let screen = rect.xy + p * rect.zw;
    var out: Vertex;
    out.position = vec4(screen / world.size * vec2(2.,-2.) + vec2(-1.,1.),0.,1.);
    out.uv = mix(tex.xy, tex.zw, p); out.screen = screen / world.size; out.material = material;
    return out;
}
struct Light { direction: vec3<f32>, colour: vec3<f32>, ambient: vec3<f32>, day: f32, twilight: f32 }
fn lighting() -> Light {
    let elevation = world.sun.w;
    let day = smoothstep(-0.16,0.18,elevation);
    let sun = normalize(world.sun.xyz);
    let moon = normalize(world.moon.xyz);
    let warm = 1. - smoothstep(0.05,0.65,max(elevation,0.));
    let cloud_attenuation = 1. - world.weather.x * 0.65;
    let direct = mix(vec3(0.10,0.16,0.30)*max(world.moon.w,0.)*world.debug.w, mix(vec3(1.05,0.43,0.18),vec3(1.03,0.98,0.88),1.-warm) * 1.25 * max(elevation,0.),day)*cloud_attenuation;
    return Light(mix(moon,sun,day), direct, mix(vec3(0.018,0.029,0.065),vec3(0.28,0.34,0.42),day),day,1.-smoothstep(0.03,0.40,abs(elevation)));
}
