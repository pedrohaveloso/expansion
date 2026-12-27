// Spreads the scene over the whole picture when it was drawn on a corner of it.
struct Upscale {
    // Part of the picture the scene takes up.
    share: vec2<f32>,
    // Last point inside it that does not mix with what lies outside.
    limit: vec2<f32>,
}

@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var scene_sampler: sampler;
@group(0) @binding(2) var<uniform> upscale: Upscale;

// The sampler that comes with the pass picks the nearest pixel, which would leave steps along
// every edge, so the four around are mixed here.
fn pixel(at: vec2<f32>, last: vec2<f32>) -> vec4<f32> {
    return textureLoad(scene, vec2<i32>(clamp(at, vec2<f32>(0.0), last)), 0);
}

@fragment
fn fragment(@builtin(position) at: vec4<f32>, @location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(scene));
    let place = uv * upscale.share * size - 0.5;
    let last = floor(upscale.limit * size);
    let corner = floor(place);
    let mixing = place - corner;
    let above = mix(pixel(corner, last), pixel(corner + vec2<f32>(1.0, 0.0), last), mixing.x);
    let below = mix(
        pixel(corner + vec2<f32>(0.0, 1.0), last),
        pixel(corner + vec2<f32>(1.0, 1.0), last),
        mixing.x,
    );
    return mix(above, below, mixing.y);
}
