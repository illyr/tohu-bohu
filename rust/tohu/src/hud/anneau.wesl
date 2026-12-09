// hud/anneau.rs: the share p.x of the turn, from the top clockwise, between the radii p.y and p.z (shares of the half side), in the colour c
import bevy_ui_render::ui_vertex_output::UiVertexOutput;
struct Anneau { p: vec4<f32>, c: vec4<f32> }
@group(1) @binding(0) var<uniform> a: Anneau;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let q = (in.uv - 0.5) * 2.;
    let r = length(q);
    let w = fwidth(r);
    let t = fract(atan2(q.x, -q.y) / 6.2831853); // from the top, clockwise (y down)
    let band = smoothstep(a.p.y - w, a.p.y, r) * (1. - smoothstep(a.p.z - w, a.p.z, r));
    let arc = select(0., 1., t < a.p.x) * select(1., 0., a.p.x <= 0.);
    return vec4(a.c.rgb, a.c.a * band * arc);
}
