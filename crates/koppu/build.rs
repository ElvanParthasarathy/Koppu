//! Embeds the Windows application icon and version metadata into `koppu.exe`.

use std::path::PathBuf;

fn main() {
    let Ok(manifest_raw) = std::env::var("CARGO_MANIFEST_DIR") else {
        return;
    };
    let manifest = PathBuf::from(manifest_raw);
    let rc_template = manifest.join("../app/arke.rc");
    let icon = manifest.join("../app/assets/brand/arke.ico");

    println!("cargo:rerun-if-changed={}", rc_template.display());
    println!("cargo:rerun-if-changed={}", icon.display());

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.14.0".into());
    let file_version = version
        .split(['-', '+'])
        .next()
        .unwrap_or_default()
        .split('.')
        .map(|n| n.parse::<u32>().unwrap_or(0))
        .chain(std::iter::repeat(0))
        .take(4)
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join(",");

    let Ok(template) = std::fs::read_to_string(&rc_template) else {
        return;
    };
    let icon_path = icon.display().to_string().replace('\\', "/");
    let rc = template
        .replace("@ICON@", &icon_path)
        .replace("@FILEVERSION@", &file_version)
        .replace("@VERSION@", &version)
        .replace("\"Arke contributors\"", "\"Koppu\"")
        .replace("\"Arke\"", "\"Koppu\"")
        .replace("\"arke\"", "\"koppu\"")
        .replace("\"arke.exe\"", "\"koppu.exe\"");

    let Ok(out_dir) = std::env::var("OUT_DIR") else {
        return;
    };
    let out = PathBuf::from(out_dir).join("koppu.rc");
    if std::fs::write(&out, rc).is_ok() {
        let _ = embed_resource::compile(&out, embed_resource::NONE).manifest_optional();
    }
}
