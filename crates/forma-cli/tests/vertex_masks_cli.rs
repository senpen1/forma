//! `--vertex-masks` writes a `COLOR_0` VEC4 float accessor with every component in [0,1];
//! without the flag the GLB has no `COLOR_0` (default output unchanged).
use std::io::Write;
use std::process::{Command, Stdio};

fn eval_box(extra: &[&str], out: &std::path::Path) -> Vec<u8> {
    let bin = env!("CARGO_BIN_EXE_forma");
    let mut args = vec!["eval", "--unit", "mm", "--out", out.to_str().unwrap()];
    args.extend_from_slice(extra);
    args.push("-");
    let mut child = Command::new(bin)
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn forma");
    child.stdin.as_mut().unwrap().write_all(b"b = box(20, 10, 5)\n").unwrap();
    let o = child.wait_with_output().unwrap();
    assert!(o.status.success(), "forma failed: {}", String::from_utf8_lossy(&o.stderr));
    std::fs::read(out).unwrap()
}

fn split(glb: &[u8]) -> (serde_json::Value, Vec<u8>) {
    let u = |o: usize| u32::from_le_bytes(glb[o..o + 4].try_into().unwrap()) as usize;
    let jl = u(12);
    let json: serde_json::Value = serde_json::from_slice(&glb[20..20 + jl]).unwrap();
    let bl = u(20 + jl);
    (json, glb[28 + jl..28 + jl + bl].to_vec())
}

#[test]
fn vertex_masks_add_color0_in_unit_range() {
    let dir = std::env::temp_dir().join(format!("forma_vm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let plain = eval_box(&[], &dir.join("plain.glb"));
    let (pj, _) = split(&plain);
    assert!(pj["meshes"][0]["primitives"][0]["attributes"].get("COLOR_0").is_none());

    let masked = eval_box(&["--vertex-masks"], &dir.join("masked.glb"));
    let (json, bin) = split(&masked);
    let ai = json["meshes"][0]["primitives"][0]["attributes"]["COLOR_0"].as_u64().expect("COLOR_0") as usize;
    let acc = &json["accessors"][ai];
    assert_eq!(acc["type"], "VEC4");
    assert_eq!(acc["componentType"], 5126);
    let bv = &json["bufferViews"][acc["bufferView"].as_u64().unwrap() as usize];
    let off = bv["byteOffset"].as_u64().unwrap_or(0) as usize;
    let n = acc["count"].as_u64().unwrap() as usize;
    let vals: Vec<f32> = (0..n * 4).map(|k| f32::from_le_bytes(bin[off + 4 * k..off + 4 * k + 4].try_into().unwrap())).collect();
    assert!(vals.iter().all(|v| (0.0..=1.0).contains(v)), "COLOR_0 outside [0,1]");
    // a box: every corner is a 90-degree convex edge -> R = 1, B = 1, G = 1 (no cavity), A = 1
    for c in vals.chunks(4) {
        assert!(c[0] > 0.99 && c[1] > 0.99 && c[2] > 0.99 && c[3] == 1.0, "{c:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
