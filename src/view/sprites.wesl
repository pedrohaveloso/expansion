// Glows, smoke, fire and tracers. The processor sends one short record for each; the corners
// are worked out here, facing whichever camera is looking.
import bevy_pbr::render::mesh_functions::get_tag;
import bevy_pbr::render::mesh_view_bindings::view;
@if(TONEMAP_IN_SHADER) import bevy_core_pipeline::tonemapping::tone_mapping;

struct Sprite {
    // Where it is, or where it starts, and its half width there.
    from_: vec4<f32>,
    // Where it ends and its half width there. Below zero it is a spot, and says which kind;
    // the rest is then its age, from 0 to 1, and a number that makes each one different.
    to_: vec4<f32>,
    color: vec4<f32>,
}

// `Spot` in `sprites.rs`. Lines are 0, and share the plain drawing with glows.
const FIRE: i32 = 2;
const GAS: i32 = 3;
const SHELL: i32 = 4;
const FLASH: i32 = 5;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var atlas: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var atlas_sampler: sampler;
// The first record only says how many follow.
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<storage, read> sprites: array<Sprite>;
// Four noises that repeat: soft, large billows, small billows and threads.
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var noise: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var noise_sampler: sampler;

struct Corner {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) color: vec4<f32>,
    // From -1 to 1 across the sprite.
    @location(2) place: vec2<f32>,
    // Age, seed and kind.
    @location(3) @interpolate(flat) traits: vec3<f32>,
    // Where the sun is, seen from the sprite: across, up and towards the camera.
    @location(4) @interpolate(flat) sun: vec3<f32>,
}

const INSET: f32 = 0.004;
const SUN: vec3<f32> = vec3<f32>(0.6186, 0.3791, 0.6884);

fn unit(v: vec3<f32>, fallback: vec3<f32>) -> vec3<f32> {
    let size = length(v);
    if size > 1e-12 {
        return v / size;
    }
    return fallback;
}

@vertex
fn vertex(
    @builtin(instance_index) instance: u32,
    // Slot within the page and corner of the quad.
    @location(0) place: vec3<f32>,
) -> Corner {
    var out: Corner;
    let index = get_tag(instance) + u32(place.x);
    if index >= u32(sprites[0].from_.x) {
        // Nothing here: all four corners fall on the same point, outside the picture.
        out.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0);
        return out;
    }
    let sprite = sprites[index + 1u];
    let corner = u32(place.y);
    let x = select(-1.0, 1.0, corner == 1u || corner == 2u);
    let y = select(-1.0, 1.0, corner >= 2u);
    let eye = view.world_position;
    var at = sprite.from_.xyz;
    var tile = vec2<f32>(0.0, 0.5);
    if sprite.to_.w < 0.0 {
        let to_eye = unit(eye - at, vec3<f32>(0.0, 0.0, 1.0));
        let side = unit(cross(view.world_from_view[1].xyz, to_eye), vec3<f32>(1.0, 0.0, 0.0));
        let up = cross(to_eye, side);
        at += (side * x + up * y) * sprite.from_.w;
        tile = vec2<f32>(0.0);
        out.traits = vec3<f32>(sprite.to_.xy, -sprite.to_.w);
        out.sun = vec3<f32>(dot(SUN, side), dot(SUN, up), dot(SUN, to_eye));
    } else {
        let along = sprite.to_.xyz - sprite.from_.xyz;
        var width = sprite.from_.w;
        if x > 0.0 {
            at = sprite.to_.xyz;
            width = sprite.to_.w;
        }
        // How much darker its beginning is than its end.
        out.traits = vec3<f32>(1.0 - sprite.color.a, 0.0, 0.0);
        // Each end faces the camera on its own: long trails pass close by one of them.
        at += unit(cross(along, eye - at), vec3<f32>(0.0)) * width * y;
    }
    out.clip = view.clip_from_world * vec4<f32>(at, 1.0);
    out.uv = tile + vec2<f32>(x, y) * (0.25 - INSET) + 0.25;
    out.color = select(vec4<f32>(sprite.color.rgb, 1.0), sprite.color, sprite.to_.w < 0.0);
    out.place = vec2<f32>(x, y);
    return out;
}

fn grain(at: vec2<f32>, blur: f32) -> vec4<f32> {
    return textureSampleLevel(noise, noise_sampler, at, blur);
}

// Colour of something hot, from dark red to white, and brighter the hotter it is.
fn ember(heat: f32) -> vec3<f32> {
    let h = clamp(heat, 0.0, 1.4);
    let tint = vec3<f32>(
        smoothstep(0.0, 0.42, h),
        smoothstep(0.16, 0.95, h) * 0.78,
        smoothstep(0.52, 1.25, h) * 0.66,
    );
    return tint * (0.25 + 11.0 * h * h * h);
}

struct Cloud {
    // How much of it there is here, from 0 to 1.
    body: f32,
    // Lumps, around zero.
    lumps: f32,
    // Sunlight that reaches this side.
    light: f32,
}

// Height of the billows at a point of a cloud, from 0 to 1.
fn billows(q: vec2<f32>, drift: vec2<f32>, blur: f32) -> f32 {
    let height = grain(q * 0.30 + drift, blur).g * 0.54
        + grain(q * 0.55 - drift, blur + 0.9).b * 0.34
        + grain(q.yx * 1.30 + drift.yx, blur + 2.1).b * 0.12;
    // Adding layers flattens them; this gives the relief back.
    return clamp((height - 0.38) * 1.9 + 0.5, 0.0, 1.0);
}

// A ball of gas that churns as it ages.
fn cloud(at: vec2<f32>, age: f32, seed: f32, sun: vec3<f32>, ragged: f32, soft: f32, blur: f32) -> Cloud {
    let turn = seed * 6.283;
    let spin = mat2x2<f32>(cos(turn), sin(turn), -sin(turn), cos(turn));
    let spun = spin * at;
    let drift = vec2<f32>(seed * 7.13, seed * 3.77);
    let bend = grain(spun * 0.13 + drift, blur).rg - 0.5;
    // The pattern opens up as the ball grows.
    let q = spun * (1.25 - 0.35 * age) + bend * 0.18;
    let height = billows(q, drift, blur);
    let r = length(at);
    var out: Cloud;
    out.lumps = (height - 0.5) * 2.0;
    let edge = r - (height - 0.5) * ragged;
    out.body = (1.0 - smoothstep(0.63 - soft, 0.63 + soft, edge)) * (1.0 - smoothstep(0.88, 1.0, r));
    // Where the billows rise towards the sun, this side of them is in shadow.
    let ahead = billows(q + spin * sun.xy * 0.09, drift, blur);
    let normal = vec3<f32>(at, sqrt(max(1.0 - r * r, 0.0)));
    out.light = clamp(dot(normal, sun) * 0.5 + 0.34 + (height - ahead) * 1.6, 0.02, 1.5)
        * (0.30 + 0.90 * height);
    return out;
}

// Light through a thin shell: brightest at the rim, where the eye crosses more of it.
fn shell(at: vec2<f32>, age: f32, seed: f32, blur: f32) -> f32 {
    let r = length(at);
    let way = at / max(r, 1e-4);
    let swell = grain(way * 0.16 + seed * 5.0, blur).r;
    let threads = grain(at * 0.42 + seed * 3.0, blur).a;
    let edge = 0.78 + (swell - 0.5) * 0.26;
    let away = (r - edge) / select(0.16, 0.045, r > edge);
    let rim = exp(-away * away);
    let depth = 0.09 / sqrt(max(1.0 - pow(min(r / edge, 0.98), 2.0), 0.05));
    let inside = select(0.0, depth, r < edge);
    return (rim * 0.55 + inside) * (0.18 + 2.4 * threads) * (1.0 - smoothstep(0.88, 1.0, r));
}

@fragment
fn fragment(in: Corner) -> @location(0) vec4<f32> {
    let kind = i32(in.traits.z + 0.5);
    let texel = textureSample(atlas, atlas_sampler, in.uv);
    // Small sprites use the smaller copies of the noise.
    let blur = max(log2(fwidth(in.place.x) * 150.0), 0.0);
    let age = in.traits.x;
    let seed = in.traits.y;
    let r = length(in.place);
    // How much light it gives, and how much of what lies behind it hides.
    var light = vec3<f32>(0.0);
    var veil = 0.0;
    switch kind {
        case FIRE: {
            let c = cloud(in.place, age, seed, in.sun, 0.55, 0.17, blur);
            let patches = grain(in.place * 0.21 + seed * 11.0, blur).r - 0.5;
            // The skin cools first, and the hollows between the billows before the rest.
            let high = c.lumps * 0.5 + 0.5;
            let heat = 1.30 - r * 0.40 - age * 1.25 + patches * 1.2 - (1.0 - high) * (0.35 + 1.1 * age);
            let left = 1.0 - smoothstep(0.40, 1.0, age + (0.5 - high) * 0.5);
            veil = c.body * left * in.color.a;
            let soot = vec3<f32>(0.21, 0.185, 0.165) * c.light;
            light = soot * veil + ember(heat) * in.color.rgb * c.body * (0.35 + 0.65 * left);
        }
        case GAS: {
            let c = cloud(in.place, age, seed, in.sun, 0.40, 0.42, blur);
            // It comes apart instead of only fading.
            let left = c.body * (1.0 - smoothstep(0.0, 1.0, age + (0.0 - c.lumps * 0.5) * 0.30));
            veil = left * in.color.a;
            light = in.color.rgb * c.light * veil;
        }
        case SHELL: {
            light = in.color.rgb * shell(in.place, age, seed, blur);
        }
        case FLASH: {
            // As a lens sees it: a point far too bright, with a wide and very faint skirt.
            let core = 0.0035 / (r * r + 0.0035);
            let skirt = pow(max(1.0 - r, 0.0), 2.0);
            light = in.color.rgb * core * skirt;
        }
        default: {
            let color = in.color * texel;
            // The age of a glow is always zero, so only lines fade along the way.
            // Squared, or the brightest ones would look solid from end to end.
            let along = 1.0 - age * (0.5 - 0.5 * in.place.x);
            light = color.rgb * color.a * along * along;
        }
    }
    @if(TONEMAP_IN_SHADER) {
        light = tone_mapping(vec4<f32>(light, 1.0), view.color_grading).rgb;
    }
    return vec4<f32>(light, veil);
}
