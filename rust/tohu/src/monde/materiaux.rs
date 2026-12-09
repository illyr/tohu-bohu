// The world's materials and their shaders (beside this file): the ground and things (monde.wesl + vent.wesl), the sky, the water, the basins, and the weather they share.
use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialExtensionKey, MaterialExtensionPipeline, MaterialPipeline, MaterialPipelineKey},
    render::storage::ShaderBuffer,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError},
    shader::ShaderRef,
};

// the world's material (monde.wesl): the standard one, plus three.js's hemisphere light and fog, each instance's colour (MeshTag), the grounds' patterns (kit.groundMaterial)
pub type MondeMat = ExtendedMaterial<StandardMaterial, MondeExt>;
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
#[bind_group_data(MondeKey)]
pub struct MondeExt {
    #[uniform(100)]
    pub u: MondeU,
    #[texture(101)]
    #[sampler(102)]
    pub kinds: Handle<Image>, // a ground's kinds; 1 texel for the rest
    #[texture(103)]
    #[sampler(104)]
    pub ombre: Handle<Image>, // the clouds seen from above (ombres)
    #[texture(105)]
    #[sampler(106)]
    pub ao: Handle<Image>, // the baked occlusion (kit.bakeAO); 1 texel when none
    #[storage(107, read_only)]
    pub meteo: Handle<ShaderBuffer>, // the weather, one buffer for all (meteo.rs writes it): rewriting ~400 materials made Bevy re-specialise their 115 000 entities, 150 ms a frame
    pub sol: bool,
    pub vent: u8, // the wind (vent.wesl): 1 a crown, 2 a fallen leaf
    pub profond: bool, // see-through yet writing its depth (three.js's default depthWrite): the clouds' back puffs hidden behind the front ones, as in the JS game
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MondeKey { pub sol: bool, pub vent: u8, pub profond: bool }
impl From<&MondeExt> for MondeKey { fn from(m: &MondeExt) -> Self { MondeKey { sol: m.sol, vent: m.vent, profond: m.profond } } }
#[derive(ShaderType, Reflect, Debug, Clone)]
pub struct MondeU { pub fog: Vec4, pub fog_range: Vec4, pub box_: Vec4, pub ao_box: Vec4, pub ao_tint: Vec4, pub ao_cold: Vec4, pub rosettes: [Vec4; 3], pub n_rosettes: u32, pub vif: u32 } // vif: never greyed (what plays: monsters, R weapons, danger zones)
impl MaterialExtension for MondeExt {
    fn fragment_shader() -> ShaderRef { "embedded://tohu/monde/monde.wesl".into() }
    fn vertex_shader() -> ShaderRef { "embedded://tohu/monde/vent.wesl".into() }
    fn specialize(_: &MaterialExtensionPipeline, d: &mut RenderPipelineDescriptor, _: &MeshVertexBufferLayoutRef, key: MaterialExtensionKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        if key.bind_group_data.sol && let Some(fr) = d.fragment.as_mut() { fr.shader_defs.push("SOL".into()); }
        if key.bind_group_data.vent > 0 { d.vertex.shader_defs.push(if key.bind_group_data.vent == 1 { "VENT" } else { "FEUILLE" }.into()); }
        if key.bind_group_data.profond && let Some(ds) = d.depth_stencil.as_mut() { ds.depth_write_enabled = Some(true); }
        Ok(())
    }
}

// the sky (vignette.js): its sphere seen from inside, coloured by ciel.wesl
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Ciel {
    #[uniform(0)]
    pub zenith: Vec4,
    #[uniform(0)]
    pub horizon: Vec4,
    #[storage(1, read_only)]
    pub meteo: Handle<ShaderBuffer>, // its grey (gris.rs)
}
impl Material for Ciel {
    fn fragment_shader() -> ShaderRef { "embedded://tohu/monde/ciel.wesl".into() }
    fn specialize(_: &MaterialPipeline, d: &mut RenderPipelineDescriptor, _: &MeshVertexBufferLayoutRef, _: MaterialPipelineKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        d.primitive.cull_mode = None;
        Ok(())
    }
}

// the water (voxelfx.js waterMaterial): the sky mirrored over its own paint, by eau.wesl
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Eau {
    #[uniform(0)]
    pub u: EauU,
    #[texture(1)]
    #[sampler(2)]
    pub map: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub clouds: Handle<Image>,
    #[storage(5, read_only)]
    pub meteo: Handle<ShaderBuffer>, // its grey (gris.rs)
}
#[derive(ShaderType, Reflect, Debug, Clone)]
pub struct EauU { pub top: Vec4, pub hor: Vec4, pub sun: Vec4, pub sun_dir: Vec4, pub map_t: Vec4, pub map_o: Vec4, pub fog: Vec4, pub fog_range: Vec4 }
impl Material for Eau {
    fn fragment_shader() -> ShaderRef { "embedded://tohu/monde/eau.wesl".into() }
}

/// the weather all world materials read (monde.wesl Meteo): the hemisphere's sky (w: its strength / π) and ground, the fog's colour (w: its far end),
/// the sun's x/y and z/y, the clouds' shadows' strength, the wind's start; then the grey (gris.rs): each region's (desert, froid, campagne, montagne), and (all, the eye's region)
#[derive(Resource)]
pub struct MeteoBuf(pub Handle<ShaderBuffer>);
