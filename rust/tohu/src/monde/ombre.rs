// The sun's shadow map drawn only when its box moves, as the JS game's (vignette.js follow + shadowMap.needsUpdate): the world and the sun
// hold still, so a frame's map is the last one's. One box of ±34 m around a point that follows the eye by 8 m jumps, 1–160 m deep from the sun.
// Whatever moves (the heroes' old bodies, heros.js hide) casts on layer MOBILE into a second light's map, drawn every frame: that light gives no light,
// the world's shader takes its shadow off the sun (monde.wesl). The eye sees layer VUE too, so that light counts in its view; nothing else lies on it.
use bevy::{
    core_pipeline::{
        mip_generation::experimental::depth::early_downsample_depth,
        schedule::{Core3d, Core3dSystems},
    },
    diagnostic::FrameCount,
    ecs::schedule::ScheduleCleanupPolicy,
    light::{cascade::Cascade, Cascades, DirectionalLightShadowMap, SimulationLightSystems},
    pbr::{early_prepass_build_indirect_parameters, late_prepass_build_indirect_parameters, main_build_indirect_parameters, per_view_shadow_pass, EARLY_SHADOW_PASS, LATE_SHADOW_PASS},
    prelude::*,
    camera::visibility::RenderLayers,
    pbr::{ShadowView, ViewLightEntities},
    render::{
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        render_resource::PipelineCache,
        Render, RenderApp, RenderSystems,
    },
};
use super::construire::SHADOW_ONLY;

pub const VUE: usize = 4;
pub const MOBILE: usize = 5;
/// the light of what moves: the sun's, with no light of its own, only its shadow map
#[derive(Component)]
pub struct Mobile;

const DEMI: f32 = 34.0; // vignette.js: sun.shadow.camera ±34, near 1, far 160, the sun at SUN = (-50, 42, -35) from the box's centre
const PRES: f32 = 1.0;
const LOIN: f32 = 160.0;
const SOLEIL: f32 = 74.09;
const SAUT: f32 = 8.0;

/// true on the frames the shadow map is drawn
#[derive(Resource, Clone, Default, ExtractResource)]
#[extract_app(RenderApp)]
pub struct Redessine(bool);

#[derive(Resource, Default)]
struct Centre(Option<Vec2>);

pub struct OmbreFixe;

impl Plugin for OmbreFixe {
    fn build(&self, app: &mut App) {
        app.init_resource::<Redessine>()
            .init_resource::<Centre>()
            .add_plugins(ExtractResourcePlugin::<Redessine>::default())
            .add_systems(PostUpdate, boite.after(SimulationLightSystems::UpdateDirectionalLightCascades).before(SimulationLightSystems::UpdateLightFrusta));
        // Bevy draws the shadow passes every frame: the same two systems again, as bevy_pbr adds them (lib.rs); the sun's view left out of them when its map is kept
        let Some(r) = app.get_sub_app_mut(RenderApp) else { return }; // none without a GPU (equilibre/)
        for n in [
            r.remove_systems_in_set(Core3d, per_view_shadow_pass::<EARLY_SHADOW_PASS>, ScheduleCleanupPolicy::RemoveSystemsOnly),
            r.remove_systems_in_set(Core3d, per_view_shadow_pass::<LATE_SHADOW_PASS>, ScheduleCleanupPolicy::RemoveSystemsOnly),
        ] {
            assert_eq!(n.ok(), Some(1), "bevy_pbr's shadow passes moved: see its lib.rs");
        }
        r.add_systems(
            Core3d,
            (
                per_view_shadow_pass::<EARLY_SHADOW_PASS>
                    .after(early_prepass_build_indirect_parameters)
                    .before(early_downsample_depth)
                    .before(per_view_shadow_pass::<LATE_SHADOW_PASS>),
                per_view_shadow_pass::<LATE_SHADOW_PASS>
                    .after(late_prepass_build_indirect_parameters)
                    .before(main_build_indirect_parameters)
                    .before(Core3dSystems::MainPass),
            ),
        );
        // after the queues (the sun's view keeps its bins: dropped there, all its meshes would be queued and specialised again at the next jump)
        r.add_systems(Render, garder.after(RenderSystems::PrepareBindGroups).before(RenderSystems::Render));
    }
}

// the sun's map kept: its view out of this frame's shadow passes (its layers hold SHADOW_ONLY), the moving things' drawn all the same
fn garder(r: Option<Res<Redessine>>, cache: Res<PipelineCache>, mut views: Query<&mut ViewLightEntities>, lights: Query<&RenderLayers, With<ShadowView>>) {
    if redessine(r, cache) { return; }
    let sun = RenderLayers::layer(SHADOW_ONLY);
    for mut v in &mut views { v.lights.retain(|e| !lights.get(*e).is_ok_and(|l| l.intersects(&sun))); }
}

// a pipeline still compiling leaves its meshes out of the pass: drawn again until all are there
fn redessine(r: Option<Res<Redessine>>, cache: Res<PipelineCache>) -> bool { r.is_none_or(|r| r.0) || cache.waiting_pipelines().next().is_some() }

// the sun's one cascade, Bevy's own (bevy_light cascade.rs calculate_cascade) on the fixed box instead of the eye's frustum
fn boite(mut centre: ResMut<Centre>, mut redraw: ResMut<Redessine>, frames: Res<FrameCount>, size: Res<DirectionalLightShadowMap>, cam: Query<(Entity, &GlobalTransform), With<crate::camera::Oeil>>, mut suns: Query<(&GlobalTransform, &mut Cascades), With<DirectionalLight>>) {
    let Ok((eye, at)) = cam.single() else { return };
    let here = at.translation().xz();
    let moved = centre.0.is_none_or(|c| c.distance(here) > SAUT);
    if moved { centre.0 = Some(here); }
    let c = centre.0.unwrap();
    for (sun, mut cascades) in &mut suns {
        let world_from_light = Mat4::from_quat(sun.rotation());
        let p = world_from_light.transpose().transform_point3(Vec3::new(c.x, 0.0, c.y) + sun.back() * SOLEIL);
        let near = Vec3::new(p.x, p.y, p.z - PRES); // the light looks down -z
        let t = world_from_light.transpose();
        let cascade_from_world = Mat4::from_cols(t.x_axis, t.y_axis, t.z_axis, (-near).extend(1.0));
        let world_from_cascade = Mat4::from_cols(world_from_light.x_axis, world_from_light.y_axis, world_from_light.z_axis, world_from_light * near.extend(1.0));
        let clip_from_cascade = Mat4::from_cols(Vec4::new(1.0 / DEMI, 0.0, 0.0, 0.0), Vec4::new(0.0, 1.0 / DEMI, 0.0, 0.0), Vec4::new(0.0, 0.0, 1.0 / (LOIN - PRES), 0.0), Vec4::new(0.0, 0.0, 1.0, 1.0)); // reverse z, as Bevy's
        cascades.cascades.insert(eye, vec![Cascade { world_from_cascade, clip_from_cascade, clip_from_world: clip_from_cascade * cascade_from_world, texel_size: 2.0 * DEMI / size.size as f32 }]);
    }
    redraw.0 = moved || frames.0 < 120; // the first frames: the meshes and materials still arriving
}
