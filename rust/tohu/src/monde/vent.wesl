// The world's vertex shader: Bevy's own (bevy_pbr mesh.wesl, no skinning nor morphs: the world has none), plus the wind of kit.js:
// - VENT: a crown leans eastward, with the clouds, and sways on its own beat, the more the higher (the trunk's foot still) (kit.js sway);
// - FEUILLE: a fallen leaf, caught by a gust now and then, flies up round a little eddy, spinning and tumbling, and settles back (kit.js litter);
//   its seed rides in the MeshTag's top 7 bits.
// The shadows stay still (the prepass keeps Bevy's), as in the JS game.
import bevy_pbr::render::{
    mesh_functions,
    forward_io::{Vertex, VertexOutput, decompress_vertex},
    mesh_view_bindings::globals,
    view_transformations::position_world_to_clip,
};

@vertex
fn vertex(vertex_in: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(vertex_in, vertex_in.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(vertex_in.instance_index);
    var p = vertex.position;
    let t = globals.time;
    let im = mat3x3<f32>(world_from_local[0].xyz, world_from_local[1].xyz, world_from_local[2].xyz);
    let b = world_from_local[3].xyz;
    @if(VENT) {
        let h = max(0., (im * p).y - 0.8); let q = b.x * 0.13 + b.z * 0.09;
        let d = vec3(0.6 + sin(t * 1.3 + q) + 0.4 * sin(t * 3.1 + q * 1.7), 0., 0.5 * sin(t * 1.1 + q * 1.3)) * h * h * 0.005;
        p += transpose(im) * d / dot(im[0], im[0]);
    }
    @if(FEUILLE) {
        let seed = f32(mesh_functions::get_tag(vertex_in.instance_index) >> 25u) / 127.;
        let gust = t * 0.2 - b.x * 0.03 + seed * 0.3; let n = floor(gust); // a gust every 5 s, its front travelling east at 6.7 m/s
        let go = step(fract(sin(n * 12.9898 + seed * 78.233) * 43758.5453), 0.4) * smoothstep(0., 0.5, fract(gust)); let arc = sin(go * 3.1416); // caught by 4 gusts in 10
        let r = 0.3 + seed * 0.5; let a0 = seed * 40.; let turn = select(-1., 1., seed > 0.5); let a = a0 + go * 6.2832 * turn;
        let tip = arc * 1.4 + 0.15 * sin(t * 3. + seed * 20.); let spin = go * 9. * turn;
        let eddy = vec3(cos(a) - cos(a0), 0., sin(a) - sin(a0)) * r + vec3(0., arc * (0.2 + seed * 0.3), 0.);
        p = vec3(p.x, p.y * cos(tip) - p.z * sin(tip), p.y * sin(tip) + p.z * cos(tip));
        p = vec3(cos(spin) * p.x + sin(spin) * p.z, p.y, -sin(spin) * p.x + cos(spin) * p.z); // GLSL's mat2(c, -s, s, c) * xz, column-major
        p += transpose(im) * eddy;
    }
@if(VERTEX_NORMALS)
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, vertex_in.instance_index);
@if(VERTEX_POSITIONS)
    out.world_position = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(p, 1.0));
@if(VERTEX_POSITIONS)
    out.position = position_world_to_clip(out.world_position.xyz);
@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;
@if(VERTEX_TANGENTS)
    out.world_tangent = mesh_functions::mesh_tangent_local_to_world(world_from_local, vertex.tangent, vertex_in.instance_index);
@if(VERTEX_COLORS)
    out.color = vertex.color;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_in.instance_index;
@if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(vertex_in.instance_index, world_from_local[3]);
    return out;
}
