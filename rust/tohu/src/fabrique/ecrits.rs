// The tables the game loads as JSON (sons.json, musique.json, regles.json, vues.json, hud/hud.json), written from Rust as the JS's exporters wrote them:
// a number as JSON.stringify writes it (an integer without « .0 », as the readers' usize fields want), and the tests' comparison with the JS's file.
use serde_json::Value;

/// x as JSON.stringify writes it: integral → an integer
pub fn js(x: f64) -> Value { if x.fract() == 0.0 && x.abs() < 9e15 { Value::from(x as i64) } else { Value::from(x) } }

/// writes v at path, compact (pretty: one space a level, as the JS's JSON.stringify(…, null, 1))
pub fn ecrire(path: &str, v: &Value, pretty: bool) {
    let s = if pretty {
        let mut b = Vec::new();
        serde::Serialize::serialize(v, &mut serde_json::Serializer::with_formatter(&mut b, serde_json::ser::PrettyFormatter::with_indent(b" "))).unwrap();
        String::from_utf8(b).unwrap()
    } else { v.to_string() };
    std::fs::write(path, s).unwrap_or_else(|e| panic!("{path} : {e}"));
}

/// the differences between got and the JS's want (numbers within 1e-9 relative), each with its path; empty when equal
#[cfg(test)]
pub fn ecarts(got: &Value, want: &Value) -> Vec<String> {
    fn go(a: &Value, b: &Value, at: String, out: &mut Vec<String>) {
        match (a, b) {
            (Value::Number(x), Value::Number(y)) => { let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap()); if (x - y).abs() > 1e-9 * y.abs().max(1.0) { out.push(format!("{at}: {x} ≠ {y}")); } }
            (Value::Array(x), Value::Array(y)) => { if x.len() != y.len() { out.push(format!("{at}: {} éléments ≠ {}", x.len(), y.len())); } for (k, (p, q)) in x.iter().zip(y).enumerate() { go(p, q, format!("{at}[{k}]"), out); } }
            (Value::Object(x), Value::Object(y)) => {
                for k in y.keys().filter(|k| !x.contains_key(*k)) { out.push(format!("{at}.{k}: manque")); }
                for (k, v) in x { match y.get(k) { Some(w) => go(v, w, format!("{at}.{k}"), out), None => out.push(format!("{at}.{k}: en trop")) } }
            }
            _ => if a != b { out.push(format!("{at}: {a} ≠ {b}")) },
        }
    }
    let mut out = vec![];
    go(got, want, String::new(), &mut out);
    out
}

/// the JS's file, kept in temoins/ (the assets/ file the JS's exporter wrote, before Rust wrote it)
#[cfg(test)]
pub fn temoin(name: &str) -> Value { serde_json::from_str(&std::fs::read_to_string(format!("{}/temoins/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap() }
