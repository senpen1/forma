//! A leading UTF-8 byte-order mark (Windows PowerShell 5.1 pipes, Out-File, Notepad) must not break parsing.
use forma_core::Scene;
use forma_lang::{eval_script, strip_bom, Dialect};

const SRC: &str = "units(\"mm\")\nb = box(10, 10, 10)\n";

#[test]
fn pipe_script_with_utf8_bom_evaluates_like_without() {
    let mut a = Scene::new();
    let mut b = Scene::new();
    let plain = eval_script(&mut a, Dialect::Pipe, SRC).expect("plain script evaluates");
    let bom = format!("\u{feff}{SRC}");
    let with_bom = eval_script(&mut b, Dialect::Pipe, &bom).expect("BOM-prefixed script evaluates");
    assert_eq!(plain.parts.keys().collect::<Vec<_>>(), with_bom.parts.keys().collect::<Vec<_>>());
    assert!(with_bom.parts.contains_key("b"));
}

#[test]
fn strip_bom_only_removes_a_leading_mark() {
    assert_eq!(strip_bom("\u{feff}x"), "x");
    assert_eq!(strip_bom("x\u{feff}"), "x\u{feff}");
    assert_eq!(strip_bom("x"), "x");
}
