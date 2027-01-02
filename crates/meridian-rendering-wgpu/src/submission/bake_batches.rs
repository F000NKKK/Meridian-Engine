//! Turning a scene's renderables into instanced batches.

use meridian_gac::{Aabb, Motor3, Scale3, Vec3};
use meridian_rendering_domain::scene::{Material, Renderable3d, Scene3d};
use meridian_rendering_domain::{
    BatchKey, DrawItem, DrawState, JointPalette, MaterialMaps, MeshHandle, MeshSource,
    TextureHandle, plan_batches, scaled_world_bounds,
};

use super::batching::BindGroupCache;
use super::layout::push_instance;
use super::main_pipelines::PipelineKey;
use super::skinning::{MeshPose, SkinJob};
use super::{DrawKind, PreparedBatch, SceneAssets, SceneRenderer};
use crate::{Device, LitTextures, SampledTexture, SurfaceTextures, Texture};

/// A renderable whose mesh and material resolved.
struct Resolved<'a> {
    mesh: MeshHandle,
    source: &'a MeshSource,
    material: &'a Material,
    frame: &'a Motor3,
    scale: Scale3,
    /// The material's textures that are registered.
    maps: MaterialMaps,
    casts_shadow: bool,
    /// The joint matrices when the mesh is skinned and the renderable poses it.
    palette: Option<&'a JointPalette>,
    /// The morph weights when the mesh has targets and any is not zero.
    morph_weights: Option<&'a [f32]>,
}

impl<'a> Resolved<'a> {
    /// `None` when the mesh or material is not registered: an asset that
    /// has not loaded yet, not a bug to panic over.
    fn of(renderable: &'a Renderable3d, assets: &SceneAssets<'a>) -> Option<Self> {
        let source = assets.meshes.get(renderable.mesh)?;
        let material = assets.materials.get(renderable.material)?;
        let known = |handle: Option<TextureHandle>| {
            handle.filter(|&handle| assets.textures.get(handle).is_some())
        };
        Some(Self {
            mesh: renderable.mesh,
            source,
            material,
            frame: &renderable.frame,
            scale: renderable.scale,
            maps: MaterialMaps {
                albedo: known(material.albedo),
                metallic_roughness: known(material.metallic_roughness),
                normal: known(material.normal),
                occlusion: known(material.occlusion),
                emissive: known(material.emissive_map),
            },
            casts_shadow: renderable.casts_shadow,
            palette: renderable
                .palette
                .as_ref()
                .filter(|palette| source.skin.is_some() && !palette.matrices().is_empty()),
            morph_weights: Some(renderable.morph_weights.as_slice())
                .filter(|weights| source.morph.is_some() && weights.iter().any(|w| *w != 0.0)),
        })
    }

    /// Whether a compute pass poses the mesh for this renderable.
    fn is_posed(&self) -> bool {
        self.palette.is_some() || self.morph_weights.is_some()
    }

    /// The item to plan for the renderable at `index`; a posed one gets a
    /// batch of its own since its vertices are its own.
    fn item(&self, eye: Vec3, index: usize) -> DrawItem {
        let state = DrawState::of(self.material);
        let origin = self.frame.transform_point(Vec3::ZERO);
        let sort_point = if state.blends() && !self.is_posed() {
            self.source.bounds().map_or(origin, |bounds| {
                let world = scaled_world_bounds(&bounds, self.scale, self.frame);
                (world.min + world.max) * 0.5
            })
        } else {
            origin
        };
        DrawItem {
            key: BatchKey {
                mesh: self.mesh,
                maps: self.maps,
                lit: !self.material.unlit,
                state,
                casts_shadow: self.casts_shadow,
                own: self.is_posed().then_some(index),
            },
            distance_squared: (sort_point - eye).length_squared(),
        }
    }
}

/// The batches of one scene and the instance records they index.
pub(crate) struct BakedBatches {
    pub batches: Vec<PreparedBatch>,
    /// Every instance's record, `INSTANCE_STRIDE` bytes each, which the
    /// batches' ranges index. Not uploaded as it is: each pass uploads the
    /// instances it draws (ADR 040, ADR 046).
    pub records: Vec<u8>,
    /// Each instance's world-space box, `None` where its mesh has no vertices.
    pub bounds: Vec<Option<Aabb>>,
    /// The dispatches that pose the skinned instances, which must run before
    /// any pass draws the batches.
    pub skin_jobs: Vec<SkinJob>,
}

/// Resolves `scene`'s renderables, uploads any mesh not yet on the GPU,
/// and groups the renderables into batches in drawing order with their
/// instance records.
pub(crate) fn bake_batches(
    device: &Device,
    renderer: &mut SceneRenderer,
    scene: &Scene3d,
    assets: &SceneAssets<'_>,
    view_uniform: &crate::Buffer,
) -> BakedBatches {
    renderer.begin_bake(assets.meshes);
    let eye = scene.camera.frame.transform_point(Vec3::ZERO);
    let resolved: Vec<Resolved<'_>> = scene
        .renderables
        .iter()
        .filter_map(|renderable| Resolved::of(renderable, assets))
        .collect();
    let items: Vec<DrawItem> = resolved
        .iter()
        .enumerate()
        .map(|(index, r)| r.item(eye, index))
        .collect();

    let mut bytes = Vec::new();
    let mut bounds = Vec::new();
    let mut batches = Vec::new();
    let mut skin_jobs = Vec::new();
    let mut first = 0u32;
    let mut groups = BindGroupCache::new(view_uniform);
    for planned in plan_batches(&items) {
        let lead = &resolved[planned.members[0]];
        renderer.meshes.ensure(device, lead.mesh, lead.source);
        let job = pose(device, renderer, lead);
        push_members(
            &mut bytes,
            &mut bounds,
            &resolved,
            &planned.members,
            lead.source.bounds().filter(|_| job.is_none()),
        );
        let count = u32::try_from(planned.members.len()).unwrap_or(u32::MAX);
        batches.push(PreparedBatch {
            mesh: lead.mesh,
            kind: draw_kind(device, renderer, assets, lead, &mut groups),
            lit: planned.key.lit,
            state: planned.key.state,
            casts_shadow: planned.key.casts_shadow,
            emissive_map: planned.key.maps.emissive,
            instances: first..first.saturating_add(count),
            vertices: job.as_ref().map(|job| job.posed.clone()),
        });
        skin_jobs.extend(job);
        first = first.saturating_add(count);
    }
    renderer.skinning.end_frame();
    BakedBatches {
        batches,
        records: bytes,
        bounds,
        skin_jobs,
    }
}

/// Appends the record and the world-space box of each of `members`. A posed
/// mesh leaves its bind-pose box, so the caller passes `None` for it and it is
/// never culled.
fn push_members(
    bytes: &mut Vec<u8>,
    bounds: &mut Vec<Option<Aabb>>,
    resolved: &[Resolved<'_>],
    members: &[usize],
    local_bounds: Option<Aabb>,
) {
    for &member in members {
        let instance = &resolved[member];
        push_instance(bytes, instance.frame, instance.scale, instance.material);
        bounds.push(
            local_bounds.map(|local| scaled_world_bounds(&local, instance.scale, instance.frame)),
        );
    }
}

/// The dispatch that poses `lead`'s mesh, when the renderable is skinned or morphed.
fn pose(device: &Device, renderer: &mut SceneRenderer, lead: &Resolved<'_>) -> Option<SkinJob> {
    if !lead.is_posed() {
        return None;
    }
    let mesh = renderer.meshes.get(lead.mesh)?;
    let pose = MeshPose {
        palette: lead.palette,
        weights: lead.morph_weights.unwrap_or_default(),
    };
    renderer.skinning.job(device, lead.mesh, mesh, pose)
}

fn draw_kind(
    device: &Device,
    renderer: &SceneRenderer,
    assets: &SceneAssets<'_>,
    lead: &Resolved<'_>,
    groups: &mut BindGroupCache<'_>,
) -> DrawKind {
    if !lead.maps.any() {
        return DrawKind::Colored;
    }
    let key = PipelineKey {
        textured: true,
        lit: !lead.material.unlit,
        state: DrawState::of(lead.material),
    };
    let find = |handle: Option<TextureHandle>, neutral| {
        handle
            .and_then(|handle| assets.textures.get(handle))
            .unwrap_or(neutral)
    };
    let neutral = &renderer.neutral;
    let maps = lead.maps;
    let uniform = groups.uniform;
    let bind_group = groups.group_for(key, maps, || {
        textured_bind_group(
            device,
            renderer,
            uniform,
            [
                find(maps.albedo, &neutral.white_albedo),
                find(maps.metallic_roughness, &neutral.white_linear),
                find(maps.normal, &neutral.flat_normal),
                find(maps.occlusion, &neutral.white_linear),
                find(maps.emissive, &neutral.white_albedo),
            ],
            key,
        )
    });
    DrawKind::Textured { bind_group }
}

/// A fresh bind group naming the `[albedo, metallic_roughness, normal,
/// occlusion, emissive]` textures, made against the pipeline `key` selects (a
/// bind group only fits its own pipeline). Lit textured draws need the
/// shadow map and sampler too and the four surface maps (see
/// `lit_textured_shader_wgsl`'s bindings 3 to 10); unlit draws ignore
/// lighting, so theirs stays the plain three bindings.
fn textured_bind_group(
    device: &Device,
    renderer: &SceneRenderer,
    uniform: &crate::Buffer,
    [albedo, metallic_roughness, normal, occlusion, emissive]: [&Texture; 5],
    key: PipelineKey,
) -> crate::BindGroup {
    let pipeline = &renderer.pipelines.get(key).pipeline;
    if key.lit {
        device.create_textured_shadow_bind_group(
            pipeline,
            uniform,
            LitTextures {
                albedo: SampledTexture {
                    texture: albedo,
                    sampler: &renderer.sampler,
                },
                surface: SurfaceTextures {
                    metallic_roughness,
                    normal,
                    occlusion,
                    emissive,
                },
                shadow: SampledTexture {
                    texture: &renderer.shadow_map,
                    sampler: &renderer.shadow_sampler,
                },
                environment: SampledTexture {
                    texture: &renderer.environment.texture,
                    sampler: &renderer.environment.sampler,
                },
            },
        )
    } else {
        device.create_textured_bind_group(pipeline, uniform, albedo, &renderer.sampler)
    }
}

#[cfg(test)]
mod tests {
    use meridian_rendering_domain::BlendMode;

    use super::*;

    #[test]
    fn transparent_pieces_with_a_shared_origin_sort_by_geometry() {
        let material = Material {
            blend: BlendMode::AlphaBlend,
            ..Material::default()
        };
        let frame = Motor3::identity();
        let source = MeshSource {
            positions: vec![[0.0, 0.0, 3.0], [0.0, 0.0, 5.0]],
            normals: Vec::new(),
            uvs: Vec::new(),
            indices: Vec::new(),
            skin: None,
            morph: None,
        };
        let resolved = Resolved {
            mesh: MeshHandle::new(meridian_memory::Handle::default()),
            source: &source,
            material: &material,
            frame: &frame,
            scale: Scale3::UNIT,
            maps: MaterialMaps::default(),
            casts_shadow: false,
            palette: None,
            morph_weights: None,
        };
        assert_eq!(resolved.item(Vec3::ZERO, 0).distance_squared, 16.0);
        assert_eq!(
            resolved.item(Vec3::new(0.0, 0.0, 10.0), 0).distance_squared,
            36.0
        );
    }
}
