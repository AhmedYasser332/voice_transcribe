fn main() {
    for asset in ["dist/app.css", "dist/app.js", "dist/index.html"] {
        println!("cargo:rerun-if-changed={asset}");
        assert!(
            std::fs::metadata(asset).is_ok_and(|m| m.len() > 0),
            "Missing {asset}. Run npm run build first."
        );
    }
    tauri_build::build()
}
