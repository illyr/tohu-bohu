// A hero program's GLSL (WebGL2, GLSL ES 3.00) turned into Bevy's WESL: the swaps for Bevy (depth, screen, film curve, the doll's tint), the C preprocessor's
// #if resolved, the loose uniforms gathered in one std430 storage block (Vulkan GLSL 450), naga's GLSL front then its WGSL back, the material's group and
// Bevy's tone curve put in (outils/heros-wgsl.py over essai-shaders/vulkan.py before, same steps in the same order)
use std::collections::HashMap;

fn swap(s: &str, a: &str, b: &str) -> String {
    assert_eq!(s.matches(a).count(), 1, "{a}");
    s.replacen(a, b, 1)
}

// ---- the C preprocessor, as much of it as the heroes' shader uses: #if/#ifndef/#else/#endif, #define (with arguments too), // comments
#[derive(Clone)]
struct Macro { args: Option<Vec<String>>, body: String }
fn ident(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }
// the macros of a line of code replaced, again in what they gave
fn expand(s: &str, m: &HashMap<String, Macro>, depth: u32) -> String {
    assert!(depth < 16, "macro sans fin");
    let c: Vec<char> = s.chars().collect();
    let (mut out, mut i) = (String::new(), 0);
    while i < c.len() {
        if c[i].is_ascii_digit() { // a number, its letters (1e3, 0x…) not names
            while i < c.len() && (ident(c[i]) || c[i] == '.') { out.push(c[i]); i += 1; }
            continue;
        }
        if !ident(c[i]) { out.push(c[i]); i += 1; continue; }
        let st = i;
        while i < c.len() && ident(c[i]) { i += 1; }
        let name: String = c[st..i].iter().collect();
        match m.get(&name) {
            Some(Macro { args: None, body }) => out += &expand(body, m, depth + 1),
            Some(Macro { args: Some(ps), body }) => {
                let mut j = i;
                while j < c.len() && c[j] == ' ' { j += 1; }
                if j >= c.len() || c[j] != '(' { out += &name; continue; }
                let (mut lvl, mut args, mut cur) = (0, vec![], String::new());
                j += 1;
                loop {
                    let ch = c[j];
                    j += 1;
                    match ch {
                        '(' => { lvl += 1; cur.push(ch); }
                        ')' if lvl == 0 => { args.push(cur.trim().to_string()); break; }
                        ')' => { lvl -= 1; cur.push(ch); }
                        ',' if lvl == 0 => { args.push(cur.trim().to_string()); cur.clear(); }
                        _ => cur.push(ch),
                    }
                }
                assert_eq!(args.len(), ps.len(), "{name}");
                let b: Vec<char> = body.chars().collect();
                let (mut sub, mut k) = (String::new(), 0);
                while k < b.len() {
                    if !ident(b[k]) { sub.push(b[k]); k += 1; continue; }
                    let s0 = k;
                    while k < b.len() && ident(b[k]) { k += 1; }
                    let w: String = b[s0..k].iter().collect();
                    sub += ps.iter().position(|p| *p == w).map_or(w.as_str(), |n| args[n].as_str());
                }
                out += &expand(&sub, m, depth + 1);
                i = j;
            }
            None => out += &name,
        }
    }
    out
}
// an #if's expression: integers, names (macros, 0 when undefined), !, unary -, <, >=, ==, &&, ||, parentheses
fn eval(e: &str, m: &HashMap<String, Macro>) -> bool {
    let s = expand(e, m, 0);
    let mut t: Vec<String> = vec![];
    let c: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < c.len() {
        if c[i] == ' ' { i += 1; continue; }
        let st = i;
        if ident(c[i]) { while i < c.len() && ident(c[i]) { i += 1; } }
        else if i + 1 < c.len() && ["&&", "||", "==", "!=", "<=", ">="].contains(&&*format!("{}{}", c[i], c[i + 1])) { i += 2; }
        else { i += 1; }
        t.push(c[st..i].iter().collect());
    }
    let mut p = 0;
    let v = or(&t, &mut p);
    assert_eq!(p, t.len(), "#if {e}");
    v != 0
}
fn or(t: &[String], p: &mut usize) -> i64 { let mut a = and(t, p); while t.get(*p).is_some_and(|x| x == "||") { *p += 1; let b = and(t, p); a = (a != 0 || b != 0) as i64; } a }
fn and(t: &[String], p: &mut usize) -> i64 { let mut a = cmp(t, p); while t.get(*p).is_some_and(|x| x == "&&") { *p += 1; let b = cmp(t, p); a = (a != 0 && b != 0) as i64; } a }
fn cmp(t: &[String], p: &mut usize) -> i64 {
    let a = un(t, p);
    let Some(op) = t.get(*p).filter(|x| ["==", "!=", "<", ">", "<=", ">="].contains(&x.as_str())).cloned() else { return a };
    *p += 1;
    let b = un(t, p);
    (match op.as_str() { "==" => a == b, "!=" => a != b, "<" => a < b, ">" => a > b, "<=" => a <= b, _ => a >= b }) as i64
}
fn un(t: &[String], p: &mut usize) -> i64 {
    let x = t[*p].clone();
    *p += 1;
    match x.as_str() {
        "!" => (un(t, p) == 0) as i64,
        "-" => -un(t, p),
        "(" => { let v = or(t, p); assert_eq!(t[*p], ")"); *p += 1; v }
        _ => x.parse().unwrap_or(0),
    }
}
fn preprocess(src: &str) -> String {
    let mut m: HashMap<String, Macro> = HashMap::new();
    let mut stack: Vec<(bool, bool)> = vec![]; // (this branch on, the enclosing on)
    let mut out = String::new();
    for raw in src.lines() {
        let line = raw.split_once("//").map_or(raw, |x| x.0).trim_end();
        let on = stack.last().is_none_or(|s| s.0 && s.1);
        if let Some(d) = line.trim_start().strip_prefix('#') {
            let (kw, rest) = d.trim_start().split_once(' ').unwrap_or((d.trim(), ""));
            let rest = rest.trim();
            match kw {
                "if" => stack.push((on && eval(rest, &m), on)),
                "ifdef" => stack.push((m.contains_key(rest), on)),
                "ifndef" => stack.push((!m.contains_key(rest), on)),
                "else" => { let s = stack.last_mut().unwrap(); s.0 = !s.0; }
                "endif" => { stack.pop().unwrap(); }
                "define" if on => {
                    let n = rest.find(|c: char| !ident(c)).unwrap_or(rest.len());
                    let (name, after) = rest.split_at(n);
                    let mac = match after.strip_prefix('(') {
                        Some(a) => { let (ps, body) = a.split_once(')').unwrap(); Macro { args: Some(ps.split(',').map(|x| x.trim().to_string()).collect()), body: body.trim().to_string() } }
                        None => Macro { args: None, body: after.trim().to_string() },
                    };
                    m.insert(name.to_string(), mac);
                }
                "define" => {}
                _ => panic!("#{kw}"),
            }
            continue;
        }
        if on && !line.is_empty() { out += &expand(line, &m, 0); out.push('\n'); }
    }
    assert!(stack.is_empty());
    out
}

// ---- vulkan.py: the uniforms in one block (here a read-only storage buffer, std430), each sampler a texture and a sampler, the output a location
fn vulkan(src: &str) -> String {
    let src = src.strip_prefix("#version 300 es\n").expect("GLSL ES 3.00");
    // naga wants a function written before its first call: the film curve the game appends (three.js chunks + tone()) goes where tone() is declared
    let tail = src.find("#ifndef saturate").unwrap();
    let p0 = src.find("\nvec3 tone(vec3 c);").unwrap() + 1;
    let p1 = p0 + src[p0..].find('\n').unwrap();
    let src = format!("{}{}\n{}", &src[..p0], &src[tail..], &src[p1..tail]);
    let pre = preprocess(&src);
    let (mut block, mut binds) = (vec![], vec![]);
    let mut rest = cut(&pre, "precision ", |_| String::new());
    rest = cut(&rest, "uniform", |u| { // « uniform [highp] type names; », several a line
        let u = ["highp ", "lowp ", "mediump "].iter().fold(u.trim(), |u, q| u.strip_prefix(q).map_or(u, str::trim_start));
        let (typ, names) = u.split_once(char::is_whitespace).unwrap();
        let names = names.trim_start();
        if let Some(dim) = typ.strip_prefix("sampler") {
            let n = binds.len() + 1;
            binds.push(format!("layout(set=0, binding={}) uniform texture{dim} {names}_t; layout(set=0, binding={}) uniform sampler {names}_s;\n#define {names} {typ}({names}_t, {names}_s)", 2 * n - 1, 2 * n));
        } else { block.push(format!("  {typ} {names};")); }
        String::new()
    });
    let mut body: String = rest.lines().map(|l| if l.starts_with("out vec4") { l.replacen("out vec4", "layout(location=0) out vec4", 1) } else { l.to_string() } + "\n").collect();
    // naga refuses code it cannot reach: in the game, main returns before the POC's own ending
    let i = body.find("void main()").unwrap();
    let k = body.rfind("\n}").unwrap();
    if let Some(j) = body[i..].find("\n  return;\n") { body = format!("{}{}", &body[..i + j], &body[k..]); }
    assert!(!body.contains("uniform ") && block.len() > 10, "uniforms left behind");
    format!("#version 450\nlayout(std430, set=0, binding=0) readonly buffer U {{\n{}\n}};\n{}\n{body}", block.join("\n"), binds.join("\n"))
}

// every « key …; » cut out of s, what lies between key and « ; » handed to f, its answer put in its place
fn cut(s: &str, key: &str, mut f: impl FnMut(&str) -> String) -> String {
    let (mut out, mut i) = (String::new(), 0);
    while let Some(k) = s[i..].find(key) {
        let at = i + k;
        let end = at + s[at..].find(';').unwrap();
        out += &s[i..at];
        out += &f(&s[at + key.len()..end]);
        i = end + 1;
    }
    out + &s[i..]
}

// ---- std430: each uniform's place in the buffer (disposition.json), as Python's json.dump(indent=0) wrote it
fn layout(vk: &str) -> (Vec<(String, [u32; 5], bool)>, u32) {
    let block = &vk[vk.find('{').unwrap() + 1..vk.find("};").unwrap()];
    let (mut at, mut members) = (0u32, vec![]);
    let up = |x: u32, a: u32| x.div_ceil(a) * a;
    for line in block.trim().lines() {
        let (typ, names) = line.trim().trim_end_matches(';').split_once(' ').unwrap();
        let (size, align, cols, rows) = match typ { "float" | "int" => (4, 4, 1, 1), "vec2" => (8, 8, 1, 2), "vec3" => (12, 16, 1, 3), "vec4" => (16, 16, 1, 4), "mat3" => (48, 16, 3, 3), "mat3x4" => (48, 16, 3, 4), _ => panic!("{typ}") };
        for n in names.split(',') {
            let n = n.trim();
            let (name, count) = match n.split_once('[') { Some((a, b)) => (a, Some(b.trim_end_matches(']').parse::<u32>().unwrap())), None => (n, None) };
            let stride = if count.is_some() { up(size, align) } else { size };
            at = up(at, align);
            members.push((name.to_string(), [at, count.unwrap_or(1), stride, cols, rows], typ == "int"));
            at += count.map_or(size, |c| stride * c);
        }
    }
    (members, up(at, 16))
}
fn disposition(members: &[(String, [u32; 5], bool)], size: u32) -> String {
    let m: Vec<String> = members.iter().map(|(n, [o, c, s, cols, rows], int)| format!("\"{n}\": {{\n\"o\": {o},\n\"n\": {c},\n\"stride\": {s},\n\"cols\": {cols},\n\"rows\": {rows},\n\"int\": {int}\n}}")).collect();
    format!("{{\n\"size\": {size},\n\"members\": {{\n{}\n}}\n}}", m.join(",\n"))
}

/// a program's WESL, and its uniforms' layout (disposition.json), checked against naga's
pub fn wesl(frag: &str) -> (String, String) {
    let mut s = swap(frag, "vec3 tone(vec3 c) { return sRGBTransferOETF(vec4(AgXToneMapping(c), 1.0)).rgb; }", "vec3 tone(vec3 c) { return c; }"); // Bevy's AgX, after
    s = swap(&s, "fly[int(h.y) / 10000] >= 64 ? 0.0 : clamp(((CF + CN) / (CF - CN) - 2.0 * CF * CN / (CF - CN) / zg) * 0.5 + 0.5, 0.0, 1.0);", "fly[int(h.y) / 10000] >= 64 ? 1.0 : CN / zg;"); // Bevy: reversed infinite depth, the paws nearest = 1
    // the HUD doll's tint per limb (vignette.js limbTint: the JS paints each limb's picture over; here each piece mixed toward it, linear, before the curve; 0 in the world)
    s = swap(&s, "uniform vec4 KB[8], FL[8], BT[48];", "uniform vec4 KB[8], FL[8], BT[48], TP[48];");
    s = swap(&s, "if (m >= 1000.0) { vec4 fl = FL[int(m) / 10000]; c += fl.rgb * fl.w; }", "if (m >= 1000.0) { vec4 fl = FL[int(m) / 10000]; c += fl.rgb * fl.w; int pp = int(m) % 10000 / 1000 - 1; if (pp >= 0 && pp < 6) { vec4 tp = TP[int(m) / 10000 * 6 + pp]; c = mix(c, tp.rgb, tp.w); } }");
    s = swap(&s, "vec2 uv = ((gl_FragCoord.xy + OFF) * 2.0 - R) / R.y;", "vec2 uv = ((vec2(gl_FragCoord.x, R.y - gl_FragCoord.y) + OFF) * 2.0 - R) / R.y;"); // WebGPU's y runs down
    // the essences' fire is added after the film curve, in the canvas' sRGB (three's): Bevy's curve on the body alone, the fire over it in sRGB, all back to linear for Bevy's sRGB target
    s = swap(&s, "o = h.x > 0.0 ? vec4(tone(mix(shade(ro + rd * h.x, rd, h.y), FOGC, smoothstep(FOGR.x, FOGR.y, zg))) * (1.0 - fg.a) + fg.rgb, 1.0) : fg;",
        "o = h.x > 0.0 ? vec4(srgbIn(srgbOut(tone(mix(shade(ro + rd * h.x, rd, h.y), FOGC, smoothstep(FOGR.x, FOGR.y, zg)))) * (1.0 - fg.a) + fg.rgb), 1.0) : vec4(srgbIn(fg.rgb / max(fg.a, 1e-5)) * fg.a, fg.a);");
    s = swap(&s, "\nvoid main() {", "\nvec3 srgbOut(vec3 c) { c = max(c, 0.0); return mix(c * 12.92, 1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055, step(0.0031308, c)); }\nvec3 srgbIn(vec3 c) { c = max(c, 0.0); return mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(0.04045, c)); }\nvoid main() {");
    let vk = vulkan(&s);
    let module = naga::front::glsl::Frontend::default().parse(&naga::front::glsl::Options::from(naga::ShaderStage::Fragment), &vk).unwrap_or_else(|e| panic!("naga GLSL: {e:?}"));
    use naga::valid::{Capabilities, ShaderStages, SubgroupOperationSet, ValidationFlags, Validator};
    let info = Validator::new(ValidationFlags::default(), Capabilities::all() & naga::back::wgsl::supported_capabilities())
        .subgroup_stages(ShaderStages::all()).subgroup_operations(SubgroupOperationSet::all()).validate(&module).unwrap_or_else(|e| panic!("naga: {e:?}"));
    let (members, size) = layout(&vk);
    let u = module.types.iter().find_map(|(_, t)| match (&t.name, &t.inner) { (Some(n), naga::TypeInner::Struct { members, .. }) if n == "U" => Some(members.clone()), _ => None }).expect("U");
    assert!(u.len() == members.len() && u.iter().zip(&members).all(|(a, b)| a.name.as_deref() == Some(b.0.as_str()) && a.offset == b.1[0]), "std430 differs from naga's");
    let mut g = naga::back::wgsl::write_string(&module, &info, naga::back::wgsl::WriterFlags::empty()).unwrap();
    g = g.replace("@group(0)", "@group(constants::MATERIAL_BIND_GROUP)");
    g = if g.contains("@fragment \nfn main(") { swap(&g, "@fragment \nfn main(", "@fragment \nfn fragment(") } else { swap(&g, "@fragment\nfn main(", "@fragment\nfn fragment(") };
    // identity in the GLSL: Bevy's film curve (AgX, as three's), when it is the shader's to apply
    let t0 = g.find("fn tone(").unwrap();
    let arg = &g[t0 + 8..t0 + g[t0..].find(':').unwrap()];
    let t1 = t0 + g[t0..].find("\n}\n").unwrap() + 3;
    g = format!("{}fn tone({arg}: vec3<f32>) -> vec3<f32> {{\n    var t = {arg};\n    @if(TONEMAP_IN_SHADER) {{ t = tone_mapping(vec4(t, 1.0), view.color_grading).rgb; }}\n    return t;\n}}\n{}", &g[..t0], &g[t1..]);
    // naga's GLSL front copies a constant array into a local at each dynamic index (a function's every call, so each ray step): Metal pays for it, ≈ ×3 for the heroes. Read the constant itself
    let locals: Vec<(String, String)> = g.lines().filter_map(|l| {
        let r = l.trim().strip_prefix("var local_")?;
        let (n, rest) = r.split_once(": array<")?;
        let name = rest.rsplit_once(" = ")?.1.strip_suffix(';')?;
        (name.chars().next()?.is_ascii_alphabetic() || name.starts_with('_')) .then(|| (format!("local_{n}"), name.to_string()))
    }).collect();
    for (loc, name) in locals {
        let lines: Vec<&str> = g.lines().filter(|l| !(l.trim().starts_with(&format!("var {loc}: array<")) && l.trim().ends_with(&format!(" = {name};")))).collect();
        let mut h = lines.join("\n") + if g.ends_with('\n') { "\n" } else { "" };
        // never written: no « loc[..] = », « loc[..].x += » …
        h = replace_word(&h, &loc, &name, true);
        g = h;
    }
    let head = "// generated by fabrique/heros (TOHU_FABRIQUE=1) from the heroes' bodies in corps.rs: do not edit\nimport bevy_pbr::render::mesh_view_bindings::view;\n@if(TONEMAP_IN_SHADER) import bevy_core_pipeline::tonemapping::tone_mapping;\n";
    (head.to_string() + &g, disposition(&members, size))
}
// every whole word w replaced by r; check: w is only ever read (never on an assignment's left)
fn replace_word(s: &str, w: &str, r: &str, check: bool) -> String {
    let (mut out, mut i) = (String::new(), 0);
    let b = s.as_bytes();
    let id = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    while let Some(k) = s[i..].find(w) {
        let at = i + k;
        let end = at + w.len();
        if (at > 0 && id(b[at - 1])) || (end < b.len() && id(b[end])) { out += &s[i..end]; i = end; continue; }
        if check { // skip « [..] » and « .x », then no « = » / « op= » (but « == »)
            let mut j = end;
            loop {
                if j < b.len() && b[j] == b'[' { let mut lv = 0; while j < b.len() { if b[j] == b'[' { lv += 1 } else if b[j] == b']' { lv -= 1; if lv == 0 { j += 1; break; } } j += 1; } }
                else if j < b.len() && b[j] == b'.' { j += 1; while j < b.len() && id(b[j]) { j += 1; } }
                else { break; }
            }
            while j < b.len() && b[j] == b' ' { j += 1; }
            if j < b.len() && b"-+*/".contains(&b[j]) { j += 1; }
            assert!(!(j < b.len() && b[j] == b'=' && b.get(j + 1) != Some(&b'=')), "{w} écrit");
        }
        out += &s[i..at];
        out += r;
        i = end;
    }
    out + &s[i..]
}
