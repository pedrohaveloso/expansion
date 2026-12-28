import bevy_ui_render::ui_vertex_output::UiVertexOutput;

// Glowing bands around the crosshair, on the side each hit came from, with a disc in the
// middle for the picture of what it did.

const COUNT: u32 = 8u;

struct Bearings {
    // Angle clockwise from the top, half of its width, thickness in units, and how solid.
    arcs: array<vec4<f32>, 8>,
    // Colour, and radius of the disc.
    inks: array<vec4<f32>, 8>,
    // Side of the square in units, and radius of the bands.
    frame: vec4<f32>,
}

@group(1) @binding(0) var<uniform> bearings: Bearings;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let at = (in.uv - 0.5) * bearings.frame.x;
    let ring = bearings.frame.y;
    let far = length(at);
    let turn = atan2(at.x, -at.y);
    var color = vec3<f32>(0.0);
    var cover = 0.0;
    for (var index = 0u; index < COUNT; index++) {
        let arc = bearings.arcs[index];
        let ink = bearings.inks[index];
        if arc.w <= 0.0 {
            continue;
        }
        let gap = turn - arc.x;
        let away = clamp(abs(atan2(sin(gap), cos(gap))) / arc.y, 0.0, 1.0);
        // Thinner and fainter towards the ends, with no edge anywhere.
        let ends = 1.0 - away * away;
        let thick = arc.z * (0.45 + 0.55 * ends);
        let off = (far - ring) / thick;
        let band = exp(-off * off) * ends * ends;
        let center = vec2<f32>(sin(arc.x), -cos(arc.x)) * ring;
        let near = distance(at, center) / ink.w;
        let disc = 1.0 - smoothstep(0.86, 1.06, near);
        let halo = exp(-near * near * 0.9) * 0.55;
        let glow = max(max(band * 0.85, halo), disc) * arc.w;
        // The band burns brighter than the disc, which stays dark enough for the picture.
        let flame = vec3<f32>(ink.r * 1.1, ink.g * 1.9, ink.b * 0.5);
        let tint = mix(flame, ink.rgb * vec3<f32>(0.72, 0.40, 0.40), disc);
        color = mix(color, tint, glow / max(cover + glow, 1e-4));
        cover = max(cover, glow);
    }
    return vec4<f32>(color, cover);
}
