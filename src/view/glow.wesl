import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

struct Glow {
    color: vec4<f32>,
    // x: effect, y: strength, z: animation seed, w: unused
    params: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> glow: Glow;

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

fn noise(p: vec2<f32>) -> f32 {
    let cell = floor(p);
    let t = fract(p);
    let s = t * t * (3.0 - 2.0 * t);
    let top = mix(hash(cell), hash(cell + vec2<f32>(1.0, 0.0)), s.x);
    let bottom = mix(hash(cell + vec2<f32>(0.0, 1.0)), hash(cell + vec2<f32>(1.0, 1.0)), s.x);
    return mix(top, bottom, s.y);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let to_eye = normalize(view.world_position.xyz - in.world_position.xyz);
    let facing = abs(dot(normalize(in.world_normal), to_eye));
    let strength = glow.params.y;

    // Additive effects return zero alpha: the blend is premultiplied, and any alpha would
    // darken what lies behind.
    // Drive plume: uv.x runs from the nozzle (0) to the tip (1).
    if glow.params.x < 0.5 {
        let along = clamp(in.uv.x, 0.0, 1.0);
        let flow = noise(vec2<f32>(along * 26.0 - globals.time * 38.0, in.uv.y * 9.0 + glow.params.z));
        let body = pow(facing, 5.0) * (exp(-along * 6.5) + 0.05 * (1.0 - along)) * (1.0 - along);
        let shock = 1.0 + 0.35 * sin(along * 70.0 - globals.time * 3.0) * exp(-along * 9.0);
        let hot = mix(glow.color.rgb, vec3<f32>(1.0, 0.97, 0.94), exp(-along * 9.0) * pow(facing, 9.0));
        // Thin out right in front of the lens instead of filling the screen.
        let near = smoothstep(4.0, 60.0, distance(view.world_position.xyz, in.world_position.xyz));
        let light = hot * body * shock * (0.7 + 0.5 * flow) * strength * near;
        return vec4<f32>(light, 0.0);
    }
    // Atmosphere: bright limb fading into space, lit on the day side only.
    if glow.params.x < 1.5 {
        let sun = normalize(vec3<f32>(0.62, 0.38, 0.69));
        let day = clamp(dot(normalize(in.world_normal), sun) * 1.4 + 0.25, 0.0, 1.0);
        let rim = pow(clamp(facing * 2.6, 0.0, 1.0), 2.0) * (1.0 - facing);
        return vec4<f32>(glow.color.rgb * rim * day * strength, 0.0);
    }
    // Hologram hull for the hit camera: only the silhouette and creases are visible.
    if glow.params.x < 2.5 {
        let edge = pow(1.0 - facing, 2.2);
        return vec4<f32>(glow.color.rgb * (0.035 + edge * 0.6) * strength, 0.0);
    }
    // Solid internal part, shaded by the view angle.
    let shade = 0.35 + 0.65 * facing;
    return vec4<f32>(glow.color.rgb * shade * strength, glow.color.a);
}
