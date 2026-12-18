//! ARA 1451 Jupiter Moons Tracker — circular-orbit approximation, stdlib only.
use std::f64::consts::PI;

pub const PORT: u16 = 14510;
pub const PAGE: &str = include_str!("pagina.html");

pub struct Moon { pub name: &'static str, pub period_d: f64, pub radius_rj: f64, pub phase0_deg: f64 }
/// Reference epoch 2026-01-01T00:00 UTC; phases are an educational approximation.
pub const MOONS: [Moon; 4] = [
    Moon { name: "Io",       period_d: 1.769,  radius_rj: 5.90,  phase0_deg: 40.0 },
    Moon { name: "Europa",   period_d: 3.551,  radius_rj: 9.40,  phase0_deg: 190.0 },
    Moon { name: "Ganymede", period_d: 7.155,  radius_rj: 15.00, phase0_deg: 300.0 },
    Moon { name: "Callisto", period_d: 16.689, radius_rj: 26.33, phase0_deg: 120.0 },
];

/// Days from civil date (Howard Hinnant's algorithm), relative to 1970-01-01.
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = ((m + 9) % 12) as i64;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// Hours since the reference epoch for "YYYY-MM-DDTHH:MM".
pub fn hours_since_epoch(s: &str) -> Option<f64> {
    let b = s.as_bytes();
    if b.len() < 16 { return None; }
    let num = |a: usize, z: usize| s.get(a..z)?.parse::<i64>().ok();
    let (y, mo, d, h, mi) = (num(0,4)?, num(5,7)? as u32, num(8,10)? as u32, num(11,13)?, num(14,16)?);
    let days = days_from_civil(y, mo, d) - days_from_civil(2026, 1, 1);
    Some(days as f64 * 24.0 + h as f64 + mi as f64 / 60.0)
}

#[derive(Debug, Clone)]
pub struct MoonState { pub name: &'static str, pub x_rj: f64, pub depth: f64, pub event: &'static str }

pub fn moon_state(m: &Moon, hours: f64) -> MoonState {
    let theta = (m.phase0_deg + 360.0 * (hours / 24.0) / m.period_d) * PI / 180.0;
    let x = m.radius_rj * theta.sin();
    let depth = theta.cos(); // >0 in front of Jupiter, <0 behind
    let event = if x.abs() < 1.0 && depth > 0.0 { "transit" }
        else if x.abs() < 1.0 { "occulted" }
        else if x > 0.0 { "east" } else { "west" };
    MoonState { name: m.name, x_rj: x, depth, event }
}

#[derive(Debug, Clone)]
pub struct Track { pub states: Vec<MoonState>, pub in_transit: usize, pub occulted: usize,
                   pub span_arcmin: f64, pub verdict: &'static str }

pub fn track(hours: f64, distance_au: f64) -> Result<Track, String> {
    if !(3.5..=7.0).contains(&distance_au) { return Err("distance_au must be between 3.5 and 7.0".into()); }
    let states: Vec<MoonState> = MOONS.iter().map(|m| moon_state(m, hours)).collect();
    let in_transit = states.iter().filter(|s| s.event == "transit").count();
    let occulted = states.iter().filter(|s| s.event == "occulted").count();
    let max_x = states.iter().map(|s| s.x_rj).fold(f64::MIN, f64::max);
    let min_x = states.iter().map(|s| s.x_rj).fold(f64::MAX, f64::min);
    // 1 Rj = 69911 km; arcmin at the given distance
    let span_arcmin = (max_x - min_x) * 69911.0 / (distance_au * 149_597_870.7) * (180.0 / PI) * 60.0;
    let verdict = if in_transit + occulted > 0 { "busy" } else { "quiet" };
    Ok(Track { states, in_transit, occulted, span_arcmin, verdict })
}

pub fn track_json(hours: f64, distance_au: f64) -> Result<String, String> {
    let t = track(hours, distance_au)?;
    let g = |i: usize| t.states[i].x_rj;
    Ok(format!("{{\"io_x\":{:.2},\"europa_x\":{:.2},\"ganymede_x\":{:.2},\"callisto_x\":{:.2},\"in_transit\":{},\"occulted\":{},\"span_arcmin\":{:.2},\"verdict\":\"{}\"}}",
        g(0), g(1), g(2), g(3), t.in_transit, t.occulted, t.span_arcmin, t.verdict))
}

pub fn demo_json() -> String {
    track_json(hours_since_epoch("2026-12-18T21:00").unwrap(), 4.9).unwrap()
}

pub fn grafico_svg() -> String {
    let colors = ["#fde047", "#fdba74", "#fca5a5", "#c4b5fd"];
    let mut out = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 900 380\"><rect width=\"900\" height=\"380\" fill=\"#07090f\"/>");
    out.push_str("<text x=\"60\" y=\"36\" fill=\"#fdba74\" font-family=\"sans-serif\" font-size=\"20\" font-weight=\"bold\">Galilean moons — position over 7 days (Rj)</text>");
    out.push_str("<line x1=\"60\" y1=\"200\" x2=\"860\" y2=\"200\" stroke=\"#475569\"/>");
    for (i, m) in MOONS.iter().enumerate() {
        let mut pts = String::new();
        for h in 0..=168 {
            let x = 60.0 + h as f64 * 800.0 / 168.0;
            let y = 200.0 - moon_state(m, h as f64).x_rj * 5.4;
            pts.push_str(&format!("{:.1},{:.1} ", x, y));
        }
        out.push_str(&format!("<polyline fill=\"none\" stroke=\"{}\" stroke-width=\"2.5\" points=\"{}\"/>", colors[i], pts.trim()));
        out.push_str(&format!("<text x=\"{}\" y=\"{}\" fill=\"{}\" font-family=\"sans-serif\" font-size=\"14\">{}</text>",
            70 + i * 120, 356, colors[i], m.name));
    }
    out.push_str("</svg>\n");
    out
}

/// Minimal JSON field extraction (numbers and strings), stdlib only.
pub fn json_number(src: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = src.find(&pat)? + pat.len();
    let rest = src[i..].trim_start().strip_prefix(':')?.trim_start();
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+')).unwrap_or(rest.len());
    rest[..end].parse().ok()
}
pub fn json_string(src: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = src.find(&pat)? + pat.len();
    let rest = src[i..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    Some(rest[..rest.find('"')?].to_string())
}
