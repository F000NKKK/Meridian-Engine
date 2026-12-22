//! Public subsystem types re-exported by the SDK facade.

pub use meridian_asset_app::{
    AssetLoader, AssetPath, ByteSource, LoadError, Pending, Priority, SourceError, Spawn,
};
pub use meridian_asset_domain::{Decoder, ImageAsset};
pub use meridian_asset_fs::FsSource;
pub use meridian_asset_http::{HttpSource, HttpSourceError};
pub use meridian_asset_png::PngDecoder;
pub use meridian_asset_symphonia::{
    AnyAudioDecoder, AudioAsset, DecodeStrategy, StreamingAudioDecoder, open_audio,
};
// -- meridian-audio-app / -cpal: the output port, audio state and platform adapter --
pub use meridian_audio_app::{AudioScene, AudioSink, AudioSubsystem, BusId, VoiceId};
pub use meridian_audio_cpal::{AudioStream, open_output};
// -- meridian-audio-domain: spatial audio --
pub use meridian_audio_domain::{
    AcousticMedium, AttenuationCurve, AttenuationModel, BinauralRenderer, Channel, Declicker,
    DspNode, Emitter, Listener, MemorySource, Mixer, Repeat, ResampledSource, SampleSource,
    SpeakerLayout, Voice,
};
// -- meridian-compute-app / -wgpu: dispatch ports and the platform adapter --
pub use meridian_compute_app::{ComputeContext, ComputeDevice, GpuBackend};
pub use meridian_compute_wgpu::{CpuComputeDevice, GpuComputeDevice, cpu_context, gpu_context};
// -- meridian-diagnostics / -fs: errors, the log kernel, the log file and the crash report --
pub use meridian_diagnostics::{EngineError, log_error, log_info, log_warn, logging};
pub use meridian_diagnostics_fs::{CrashReportConfig, FileLog, FileLogConfig, install_crash_hook};
pub use meridian_ecs::Position;
// -- meridian-gac: spatial math --
pub use meridian_gac::{Aabb, Bivector3, Motor3, Projection, RotationError, Rotor, Scale3, Vec3};
pub use meridian_physics_app::{Collider, PhysicsBody};
// -- meridian-physics-app / -compute: the world state and its steppers --
pub use meridian_physics_app::{PhysicsStepper, PhysicsSubsystem, SequentialStepper};
// -- meridian-physics-domain: rigid bodies --
pub use meridian_physics_domain::{
    BroadPhase, ColliderShape, ConstraintSolver, Contact, Integrator, NarrowPhase, RigidBody,
};
pub use meridian_physics_wgpu::BatchedStepper;
// -- meridian-platform-winit: windowing, input, time --
pub use meridian_platform_winit::{
    AppHandler, Clock, CpuCapabilities, InputState, KeyCode, MouseButton, Time, Window,
    run_windowed_app,
};
pub use meridian_rendering_app::{
    FrameOutcome, FrameRecorder, FrameRequest, MeshStore, RenderSession, TextureStore,
};
pub use meridian_rendering_domain::{
    Background, BlendMode, Camera, Camera2d, ClipRect, ClipSpan, EnvironmentMap, FlyCamera,
    FlyControls, Frustum, Light, LightKind, LightSource, Material, MaterialHandle,
    MaterialRegistry, MeshHandle, MeshRegistry, MeshRenderer, MeshSource, Overlay2d, Renderable3d,
    Scene2d, Scene3d, Sky, Sprite, TextureHandle, Viewport3d, cube_mesh_source, extract_scene3d,
    ground_mesh_source, icosphere_mesh_source, look_at_rotor, look_at_upright, pyramid_mesh_source,
    smooth_normals,
};
pub use meridian_rendering_wgpu::{
    BloomPass, CommandBuffer, DEFAULT_SHADOW_MAP_SIZE, DepthTexture, Device, DeviceError,
    GpuFrameRecorder, GpuTextureStore, PassTiming, PreparedBatch, RenderPass, SceneRenderer,
    Surface, TextureRegistry, submit_scene3d,
};
pub use meridian_runtime_app::{
    AnimationStage, AudioStage, ComputeStage, EventSystem, FrameDelta, Job, JobExecutor,
    PhysicsIssue, PhysicsProblem, PhysicsStepStage, Runtime, Shared, SpatialIssue, SpatialProblem,
    SpatialStage, Stage, StageId, TransformStage, add_world_stages, resolve_spatial_components,
    step_ecs_physics,
};
pub use meridian_runtime_threads::{BackgroundPool, TaskExecutor};
/// The retained UI runtime (ADR 018), named by generated `.meui` glue.
pub use meridian_ui_domain as ui_core;
pub use meridian_ui_scene2d as ui_scene2d;
