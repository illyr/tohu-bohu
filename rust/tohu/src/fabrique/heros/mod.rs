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

#[cfg(test)]
mod tests {
    use super::*;
    const T: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/temoins");

    // written (into TOHU_ESSAI or the temp folder) then read back, against the JS's: the GLSL exactly, the WESL but its first line (the generator's name),
    // disposition.json exactly, jeu.json as jeu::comme_le_js says
    #[test]
    fn heros_comme_le_js() {
        let dir = std::env::var("TOHU_ESSAI").unwrap_or_else(|_| std::env::temp_dir().join(format!("tohu-heros-{}", std::process::id())).to_string_lossy().into());
        ecrire_heros(&dir);
        let lire = |p: String| std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p} : {e}"));
        let h = corps::heros();
        for dead in 0..2 {
            for sp in 0..8 {
                let (g, js) = (frag(&h, dead, sp), lire(format!("{T}/pattes/heros-dead{dead}-sp{sp}.frag")));
                if g != js {
                    let (a, b): (Vec<_>, Vec<_>) = (g.lines().collect(), js.lines().collect());
                    let i = (0..a.len().min(b.len())).find(|&i| a[i] != b[i]).unwrap_or(a.len().min(b.len()));
                    panic!("GLSL dead{dead} sp{sp} ligne {} :\nrust {}\njs   {}", i + 1, a.get(i).unwrap_or(&""), b.get(i).unwrap_or(&""));
                }
                let corps = |s: String| s.split_once('\n').unwrap().1.to_string();
                assert!(corps(lire(format!("{dir}/heros/heros-dead{dead}-sp{sp}.wesl"))) == corps(lire(format!("{T}/heros-js/heros-dead{dead}-sp{sp}.wesl"))), "WESL dead{dead} sp{sp}");
            }
        }
        assert!(lire(format!("{dir}/heros/disposition.json")) == lire(format!("{T}/heros-js/disposition.json")), "disposition.json");
        jeu::comme_le_js(&lire(format!("{dir}/heros/jeu.json")), &lire(format!("{T}/heros-js/jeu.json")));
    }
}
