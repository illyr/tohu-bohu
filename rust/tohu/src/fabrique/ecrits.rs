// The tables the game loads as JSON (sons.json, musique.json, regles.json, vues.json, hud/hud.json), written from Rust as the JS's exporters wrote them:
// a number as JSON.stringify writes it (an integer without « .0 », as the readers' usize fields want).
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
