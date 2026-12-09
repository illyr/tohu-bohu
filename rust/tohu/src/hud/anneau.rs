// A ring or a pie on a node, drawn by its own little shader (anneau.wesl): the crosshair's reload ring (an SVG circle's dash in the JS) and the
// buttons' wait (a conic-gradient). From the top, clockwise, the share k of the turn; between the radii r0 and r1 (shares of the half side).
use bevy::{prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef, ui_render::prelude::UiMaterial};

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub struct Anneau { #[uniform(0)] pub p: Vec4, #[uniform(0)] pub c: LinearRgba } // p: share of the turn, r0, r1
impl UiMaterial for Anneau {
    fn fragment_shader() -> ShaderRef { "embedded://tohu/hud/anneau.wesl".into() }
}
impl Anneau {
    pub fn new(k: f32, r0: f32, r1: f32, c: Color) -> Anneau { Anneau { p: Vec4::new(k, r0, r1, 0.0), c: c.into() } }
}
