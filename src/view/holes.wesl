import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals};

// A flat stamp on the hull that looks into the ship. The ray from the eye goes on past the
// plate and meets the edge of the tear, then the frames behind it, one layer after another.

struct Hole {
    // x: seconds a fresh tear stays hot
    params: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> hole: Hole;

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

// How far from the middle the plate is torn, towards `at`.
fn tear(at: vec2<f32>, seed: f32) -> f32 {
    let way = at / max(length(at), 0.001);
    let teeth = noise(way * 2.3 + seed * 13.0) * 0.26 + noise(way * 7.0 + seed * 29.0) * 0.12;
    return 0.56 + teeth;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let seed = in.color.g;
    let edge = tear(in.uv, seed);
    let spot = length(in.uv);
    if spot > edge {
        discard;
    }
    let age = max(globals.time - in.color.r, 0.0);
    let hot = exp(-age / hole.params.x);

    let n = normalize(in.world_normal);
    let t = normalize(in.world_tangent.xyz - n * dot(in.world_tangent.xyz, n));
    let b = cross(n, t);
    let ray = normalize(in.world_position.xyz - view.world_position.xyz);
    // Along the plate, across it, and into the ship.
    let way = vec3<f32>(dot(ray, t), dot(ray, b), max(-dot(ray, n), 0.04));
    let sun = normalize(vec3<f32>(0.62, 0.38, 0.69));
    let lit = max(dot(n, sun), 0.0);

    // The plate has a thickness: near the edge the ray meets the torn metal.
    let plate = 0.20;
    let through = in.uv + way.xy / way.z * plate;
    if length(through) > tear(through, seed) {
        let bright = 0.05 + 0.55 * lit * (0.5 + 0.5 * noise(in.uv * 9.0 + seed * 5.0));
        let metal = vec3<f32>(0.50, 0.47, 0.44) * bright;
        let ember = vec3<f32>(7.0, 1.5, 0.22) * hot * (0.5 + noise(through * 6.0 + seed));
        return vec4<f32>(metal + ember, 1.0);
    }

    // Frames, pipes and bulkheads, each layer darker than the one before.
    var color = vec3<f32>(0.004, 0.004, 0.005);
    for (var layer = 0; layer < 4; layer++) {
        let depth = plate + 0.42 + f32(layer) * 0.62;
        let at = in.uv + way.xy / way.z * depth;
        let shift = vec2<f32>(hash(vec2<f32>(seed, f32(layer))), hash(vec2<f32>(f32(layer), seed)));
        let cell = at * (1.5 - f32(layer) * 0.16) + shift * 7.0;
        let bars = abs(fract(cell) - 0.5);
        let beam = step(0.40, bars.x) + step(0.43, bars.y) * step(0.35, shift.x);
        let duct = step(0.86, noise(vec2<f32>(cell.y * 0.35, floor(cell.x * 2.0))));
        if beam + duct > 0.0 {
            // Sunlight gets in through the hole and no further than the first frames.
            let reach = lit * exp(-f32(layer) * 1.1) * 0.36;
            let grain = 0.7 + 0.5 * hash(floor(cell * 6.0));
            let tint = mix(vec3<f32>(0.42, 0.42, 0.44), vec3<f32>(0.46, 0.33, 0.18), duct);
            color = tint * grain * (reach + 0.018);
            break;
        }
    }
    let flicker = 0.6 + 0.4 * noise(vec2<f32>(globals.time * 9.0, seed * 50.0));
    color += vec3<f32>(2.2, 0.55, 0.08) * hot * flicker * (1.0 - spot * 0.6);
    return vec4<f32>(color, 1.0);
}
