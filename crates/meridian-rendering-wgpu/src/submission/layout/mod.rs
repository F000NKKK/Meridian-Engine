//! GPU buffer layouts and matching CPU-side instance/uniform encoders.

mod instance_data;
mod uniform_bytes;
mod vertex_layout;

pub(crate) use instance_data::{INSTANCE_STRIDE, push_instance};
pub(crate) use uniform_bytes::{LIT_UNIFORM_BYTES, lit_uniform_bytes, mat4_to_bytes};
pub(crate) use vertex_layout::{
    emissive_instance_layout, emissive_mapped_instance_layout, instance_vertex_layout,
    mesh_vertex_layout, position_only_mesh_layout, shadow_instance_layout,
};
