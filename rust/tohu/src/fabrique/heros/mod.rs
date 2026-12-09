// The heroes' shaders and numbers, assets/heros/ (outils/exporter-heros.mjs + heros-wgsl.py + essai-shaders/vulkan.py + naga before): the bodies of corps.rs
// written as the GLSL fragment shader the JS drew them with, turned into Bevy's WGSL by naga (one program per species, alive or dying), with the std430 layout
// of its uniforms (disposition.json) and what the game reads of each species (jeu.json)
pub mod corps;
mod glsl;
mod jeu;

/// the GLSL of a program: the shared shader, one species (sp 0..7) alive (dead 0) or dying (dead 1), and three.js's tail (heros.js's build)
pub fn frag(h: &corps::Heros, dead: u32, sp: u32) -> String {
    h.fs.replacen("#version 300 es\n", &format!("#version 300 es\n#define GAME 1\n#define DEAD {dead}\n#define SP {sp}\n"), 1) + "\n" + include_str!("trois.glsl")
}

/// writes {dir}/heros/heros-dead<d>-sp<s>.wesl, disposition.json and jeu.json
pub fn ecrire_heros(dir: &str) {
    let h = corps::heros();
    let out = format!("{dir}/heros");
    std::fs::create_dir_all(&out).unwrap();
    let mut lay = None;
    for dead in 0..2 {
        for sp in 0..8 {
            let (wesl, l) = glsl::wesl(&frag(&h, dead, sp));
            std::fs::write(format!("{out}/heros-dead{dead}-sp{sp}.wesl"), wesl).unwrap();
            assert!(lay.as_ref().is_none_or(|x: &String| *x == l), "toutes les variantes ont les mêmes uniformes");
            lay = Some(l);
        }
    }
    std::fs::write(format!("{out}/disposition.json"), lay.unwrap()).unwrap();
    std::fs::write(format!("{out}/jeu.json"), jeu::jeu(&h)).unwrap();
}
