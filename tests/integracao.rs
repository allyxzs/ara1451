use ara1451::*;

#[test]
fn periods_and_radii_ordered() {
    assert!(MOONS[0].period_d < MOONS[1].period_d);
    assert!(MOONS[3].radius_rj > 26.0);
    for m in MOONS.iter() {
        let s = moon_state(m, 37.0);
        assert!(s.x_rj.abs() <= m.radius_rj + 1e-9);
    }
}
#[test]
fn epoch_and_track() {
    assert_eq!(hours_since_epoch("2026-01-01T00:00"), Some(0.0));
    assert_eq!(hours_since_epoch("2026-01-02T12:00"), Some(36.0));
    let t = track(0.0, 4.9).unwrap();
    assert!(t.span_arcmin > 0.0 && t.span_arcmin < 30.0);
    assert!(track(0.0, 99.0).is_err());
    assert!(demo_json().contains("\"verdict\""));
}
#[test]
fn io_returns_after_one_period() {
    let a = moon_state(&MOONS[0], 0.0).x_rj;
    let b = moon_state(&MOONS[0], MOONS[0].period_d * 24.0).x_rj;
    assert!((a - b).abs() < 1e-9);
}
#[test]
fn i18n_parity_and_readmes() {
    // same key set in en/pt/es: count occurrences of a few sentinel keys = 3 each
    for key in ["\"title\":", "\"slogan\":", "\"v_quiet\":", "\"f_io_x\":", "\"in_datetime\":"] {
        assert_eq!(PAGE.matches(key).count(), 3, "key {}", key);
    }
    assert!(PAGE.contains("data-lang=\"pt\"") && PAGE.contains("localStorage"));
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        assert!(txt.contains("assets/demo.gif"), "{}", f);
    }
    assert!(std::fs::read_to_string("README.md").unwrap().contains("README.pt-BR.md"));
}
#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("Galilean"));
}
