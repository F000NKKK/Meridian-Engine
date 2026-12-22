//! The pass graph, its execution order and transient resource planning.

mod allocation_plan;
mod graph;
mod graph_resource_id;
mod lifetimes;
mod render_graph_error;
mod render_pass;
mod resource_lifetime;

pub use allocation_plan::AllocationPlan;
pub use graph::RenderGraph;
pub use graph_resource_id::GraphResourceId;
pub use render_graph_error::RenderGraphError;
pub use render_pass::RenderPass;
pub use resource_lifetime::ResourceLifetime;

#[cfg(test)]
mod tests;
