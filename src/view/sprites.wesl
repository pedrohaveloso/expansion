// Glows, smoke and tracers. The processor sends one short record for each; the corners are
// worked out here, facing whichever camera is looking.
import bevy_pbr::render::mesh_functions::get_tag;
import bevy_pbr::render::mesh_view_bindings::view;
@if(TONEMAP_IN_SHADER) import bevy_core_pipeline::tonemapping::tone_mapping;

struct Sprite {
    // Where it is, or where it starts, and its half width there.
    from_: vec4<f32>,
    // Where it ends and its half width there. Below zero, it is a glow (-1) or smoke (-2).
    to_: vec4<f32>,
    color: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var atlas: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var atlas_sampler: sampler;
// The first record only says how many follow.
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<storage, read> sprites: array<Sprite>;

struct Corner {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) color: vec4<f32>,
}

const INSET: f32 = 0.004;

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
        tile = vec2<f32>(select(0.0, 0.5, sprite.to_.w < -1.5), 0.0);
    } else {
        let along = sprite.to_.xyz - sprite.from_.xyz;
        var width = sprite.from_.w;
        if x > 0.0 {
            at = sprite.to_.xyz;
            width = sprite.to_.w;
        }
        // Each end faces the camera on its own: long trails pass close by one of them.
        at += unit(cross(along, eye - at), vec3<f32>(0.0)) * width * y;
    }
    out.clip = view.clip_from_world * vec4<f32>(at, 1.0);
    out.uv = tile + vec2<f32>(x, y) * (0.25 - INSET) + 0.25;
    out.color = sprite.color;
    return out;
}

@fragment
fn fragment(in: Corner) -> @location(0) vec4<f32> {
    var color = in.color * textureSample(atlas, atlas_sampler, in.uv);
    @if(TONEMAP_IN_SHADER) {
        color = tone_mapping(color, view.color_grading);
    }
    @if(BLEND_PREMULTIPLIED_ALPHA) {
        // Additive: any alpha would darken what lies behind.
        color = vec4<f32>(color.rgb * color.a, 0.0);
    }
    return color;
}
