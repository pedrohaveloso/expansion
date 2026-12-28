import bevy_ui_render::ui_vertex_output::UiVertexOutput;

// A sheet of painted metal: lighter where the light falls on it, with a fine grain and a thin
// bright edge on top. The console of the battle is the same sheet with a bay cut out of its
// middle and the bands of the hull painted along both slopes.

struct Metal {
    // Its last number is how much of what is behind the sheet covers.
    high: vec4<f32>,
    middle: vec4<f32>,
    low: vec4<f32>,
    edge: vec4<f32>,
    paint: vec4<f32>,
    band: vec4<f32>,
    // Height of the sheet, depth of the bay, half its width on top and at the bottom.
    // A sheet without a height has no bay.
    bay: vec4<f32>,
}

@group(1) @binding(0) var<uniform> metal: Metal;

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.5453);
}

fn sheet(share: f32, at: vec2<f32>) -> vec3<f32> {
    let shade = mix(
        mix(metal.high.rgb, metal.middle.rgb, clamp(share / 0.6, 0.0, 1.0)),
        metal.low.rgb,
        clamp((share - 0.6) / 0.4, 0.0, 1.0),
    );
    // Rolled lengthwise, so the grain is longer than it is tall.
    let grain = hash(floor(at)) * 0.6 + hash(floor(at * vec2<f32>(0.07, 1.0))) * 0.4;
    return shade * (0.93 + 0.14 * grain);
}

fn over(share: f32, top: vec3<f32>, under: vec3<f32>) -> vec3<f32> {
    return mix(under, top, clamp(share, 0.0, 1.0));
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let at = in.uv * in.size;
    if metal.bay.x <= 0.0 {
        var color = sheet(in.uv.y, at);
        let near = min(min(at.x, in.size.x - at.x), min(at.y, in.size.y - at.y));
        color = over(f32(at.y >= 1.0 && at.y < 2.0) * 0.45, metal.edge.rgb, color);
        color = over(f32(near < 1.0), vec3<f32>(0.002, 0.003, 0.004), color);
        return vec4<f32>(color, 1.0);
    }
    // From here on in units of the layout, not of the screen.
    let unit = in.size.y / metal.bay.x;
    let p = at / unit;
    let away = abs(p.x - in.size.x / unit * 0.5);
    let run = (metal.bay.z - metal.bay.w) / metal.bay.y;
    let lean = inverseSqrt(1.0 + run * run);
    // How far below the rim, square to whichever part of it is nearest.
    let slope = (away - (metal.bay.z - p.y * run)) * lean;
    let depth = max(min(p.y - metal.bay.y, 1e4), min(slope, p.y));
    let soft = 0.5 / unit;
    let solid = smoothstep(-soft, soft, depth - 2.0);
    var color = sheet(in.uv.y, at);
    let out = slope / lean;
    let first = smoothstep(21.0 - soft, 21.0 + soft, out) * (1.0 - smoothstep(34.0 - soft, 34.0 + soft, out));
    let second = smoothstep(10.0 - soft, 10.0 + soft, out) * (1.0 - smoothstep(15.0 - soft, 15.0 + soft, out));
    color = over(first, metal.paint.rgb, color);
    color = over(second, metal.band.rgb, color);
    let rim = 1.0 - smoothstep(3.4 - soft, 3.4 + soft, depth);
    color = over(rim, metal.edge.rgb, color);
    let cover = mix(metal.high.a, 1.0, max(max(first, second), rim));
    // A dark lip keeps the sheet apart from a bright planet behind it.
    let lip = smoothstep(-soft, 1.0, depth) * 0.6;
    return vec4<f32>(mix(vec3<f32>(0.0), color, solid), mix(lip, cover, solid));
}
