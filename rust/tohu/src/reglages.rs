// The measure's switches, from the environment (TOHU_…): as the JS game's F1–F12 and ?query, to see what each part costs. README lists them.

// TOHU_OMBRES=0, TOHU_MSAA=0…: that part off
pub fn off(k: &str) -> bool { std::env::var(k).is_ok_and(|v| v == "0") }

// a number (or anything parsed) set by hand, none when unset or unreadable
pub fn lire<T: std::str::FromStr>(k: &str) -> Option<T> { std::env::var(k).ok()?.parse().ok() }
