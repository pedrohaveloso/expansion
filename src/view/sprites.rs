//! Sprites that change every frame: tracers, sparks, smoke, lamps. The processor writes 48
//! bytes for each one, and the graphics card turns them into quads (`sprites.wesl`).

use super::world::BEACON_LAYER;
use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, MeshTag, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;

/// One sprite as the shader reads it: start and half width, end and half width, colour.
type Record = [f32; 12];

/// In place of the width at the end, for sprites that are not lines.
const GLOW: f32 = -1.0;
const SMOKE: f32 = -2.0;

/// Sprites of one kind for one frame.
#[derive(Default)]
pub struct Sheet(Vec<Record>);

impl Sheet {
    pub fn glow(&mut self, at: Vec3, size: f32, color: Vec3) {
        self.spot(at, size, color.extend(1.0), GLOW);
    }

    pub fn smoke(&mut self, at: Vec3, size: f32, color: Vec4) {
        self.spot(at, size, color, SMOKE);
    }

    fn spot(&mut self, at: Vec3, size: f32, color: Vec4, kind: f32) {
        self.write(at.extend(size), Vec3::ZERO.extend(kind), color);
    }

    /// Streak between two points with its own half width at each end.
    pub fn line(&mut self, ends: [Vec3; 2], widths: [f32; 2], color: Vec3) {
        let [from, to] = [0, 1].map(|end| ends[end].extend(widths[end].max(0.0)));
        self.write(from, to, color.extend(1.0));
    }

    fn write(&mut self, from: Vec4, to: Vec4, color: Vec4) {
        if self.0.is_empty() {
            // Says how many follow, once that is known.
            self.0.push([0.0; 12]);
        }
        let mut record = [0.0; 12];
        for (part, value) in record.as_chunks_mut().0.iter_mut().zip([from, to, color]) {
            *part = value.to_array();
        }
        self.0.push(record);
    }

    fn len(&self) -> usize {
        self.0.len().saturating_sub(1)
    }

    fn into_buffer(mut self) -> ShaderBuffer {
        /// Room for this many at least, so the buffer is seldom replaced.
        const ROOM: usize = 1024;
        let count = self.len();
        if let Some(head) = self.0.first_mut() {
            head[0] = count as f32;
        }
        let room = (count + 1).next_power_of_two().max(ROOM) * size_of::<Record>();
        let mut buffer = ShaderBuffer::new(self.0, RenderAssetUsages::RENDER_WORLD);
        buffer.resize_buffer(room as u64);
        buffer
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct SpriteMaterial {
    #[texture(0)]
    #[sampler(1)]
    atlas: Handle<Image>,
    #[storage(2, read_only)]
    records: Handle<ShaderBuffer>,
    alpha_mode: AlphaMode,
}

impl Material for SpriteMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://expansion/view/sprites.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://expansion/view/sprites.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        self.alpha_mode
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Lines turn whichever side their motion gives them to the camera.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Blend,
    Add,
    /// Additive, seen by the main camera only.
    Beacon,
}

/// Everything needed to draw one kind of sprite. A page is a mesh of empty quads, and there
/// are as many pages on screen as the sprites of the moment need.
pub struct Batch {
    records: Handle<ShaderBuffer>,
    material: Handle<SpriteMaterial>,
    page: Handle<Mesh>,
    size: usize,
    layer: usize,
    pages: Vec<Entity>,
}

#[derive(Resource)]
pub struct Batches {
    blend: Batch,
    add: Batch,
    beacon: Batch,
}

impl Batches {
    pub fn new(
        atlas: &Handle<Image>,
        smoke: usize,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<SpriteMaterial>,
        buffers: &mut Assets<ShaderBuffer>,
    ) -> Self {
        const PAGE: usize = 2048;
        let page = meshes.add(blank_page(PAGE));
        // Smoke is drawn in order, so all of it goes on a single page.
        let large = meshes.add(blank_page(smoke));
        let mut batch = |kind: Kind| {
            let (alpha_mode, page, size, layer) = match kind {
                Kind::Blend => (AlphaMode::Blend, &large, smoke, 0),
                Kind::Add => (AlphaMode::Add, &page, PAGE, 0),
                Kind::Beacon => (AlphaMode::Add, &page, PAGE, BEACON_LAYER),
            };
            let records = buffers.add(Sheet::default().into_buffer());
            Batch {
                material: materials.add(SpriteMaterial {
                    atlas: atlas.clone(),
                    records: records.clone(),
                    alpha_mode,
                }),
                records,
                page: page.clone(),
                size,
                layer,
                pages: Vec::new(),
            }
        };
        Self {
            blend: batch(Kind::Blend),
            add: batch(Kind::Add),
            beacon: batch(Kind::Beacon),
        }
    }

    /// Replaces the sprites of one kind with those of this frame.
    pub fn show(
        &mut self,
        kind: Kind,
        sheet: Sheet,
        commands: &mut Commands,
        buffers: &mut Assets<ShaderBuffer>,
        shown: &mut Query<&mut Visibility, With<Page>>,
    ) {
        let batch = match kind {
            Kind::Blend => &mut self.blend,
            Kind::Add => &mut self.add,
            Kind::Beacon => &mut self.beacon,
        };
        let wanted = sheet.len().div_ceil(batch.size);
        if wanted > 0
            && let Some(mut buffer) = buffers.get_mut(&batch.records)
        {
            *buffer = sheet.into_buffer();
        }
        for (index, page) in batch.pages.iter().enumerate() {
            if let Ok(mut visibility) = shown.get_mut(*page) {
                visibility.set_if_neq(if index < wanted {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
        for index in batch.pages.len()..wanted {
            let page = commands.spawn((
                Page,
                MeshTag::new((index * batch.size) as u32),
                RenderLayers::layer(batch.layer),
                Mesh3d(batch.page.clone()),
                MeshMaterial3d(batch.material.clone()),
                Transform::default(),
                NoFrustumCulling,
                NotShadowCaster,
                NotShadowReceiver,
            ));
            batch.pages.push(page.id());
        }
    }
}

#[derive(Component)]
pub struct Page;

pub struct SpritesPlugin;

impl Plugin for SpritesPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "sprites.wesl");
        app.add_plugins(MaterialPlugin::<SpriteMaterial>::default());
    }
}

/// Quads that only know their own number and which corner is which.
fn blank_page(quads: usize) -> Mesh {
    let mut places = Vec::with_capacity(quads * 4);
    let mut indices = Vec::with_capacity(quads * 6);
    for quad in 0..quads {
        let first = places.len() as u32;
        places.extend([0.0, 1.0, 2.0, 3.0].map(|corner| Vec3::new(quad as f32, corner, 0.0)));
        indices.extend([0, 1, 2, 0, 2, 3].map(|offset| first + offset));
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_indices(Indices::U32(indices))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_say_how_many_there_are_and_keep_their_place() {
        let mut sheet = Sheet::default();
        sheet.glow(Vec3::X, 2.0, Vec3::ONE);
        sheet.line([Vec3::Y, Vec3::Z], [0.5, 0.25], Vec3::splat(3.0));
        sheet.smoke(Vec3::ZERO, 1.0, Vec4::splat(0.5));
        assert_eq!(sheet.len(), 3);
        let buffer = sheet.into_buffer();
        assert_eq!(buffer.buffer_size(), 1024 * 48);
        let records = buffer.cast_slice::<Record>().expect("written");
        assert_eq!(records[0][0], 3.0);
        assert_eq!(records[1][..8], [1.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, GLOW]);
        assert_eq!(records[2][..8], [0.0, 1.0, 0.0, 0.5, 0.0, 0.0, 1.0, 0.25]);
        assert_eq!(records[3][7..], [SMOKE, 0.5, 0.5, 0.5, 0.5]);
    }

    #[test]
    fn the_buffer_grows_in_large_steps() {
        let sizes = [0, 1, 1023, 1024, 2047, 2048].map(|count| {
            let mut sheet = Sheet::default();
            for _ in 0..count {
                sheet.glow(Vec3::ZERO, 1.0, Vec3::ONE);
            }
            sheet.into_buffer().buffer_size() / 48
        });
        assert_eq!(sizes, [1024, 1024, 1024, 2048, 2048, 4096]);
    }
}
