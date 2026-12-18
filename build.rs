use std::process::Command;

fn main() {
    // Compile GSettings schemas for development use
    let schema_dir = format!("{}/data", env!("CARGO_MANIFEST_DIR"));
    let out_dir = std::env::var("OUT_DIR").unwrap();

    let status = Command::new("glib-compile-schemas")
        .arg(&schema_dir)
        .arg(&format!("--targetdir={}", out_dir))
        .status();

    match status {
        Ok(s)
            if s.success()
                && std::path::Path::new(&out_dir)
                    .join("gschemas.compiled")
                    .is_file() =>
        {
            println!("cargo:rustc-env=GSETTINGS_SCHEMA_DIR={}", out_dir);
        }
        _ => {
            eprintln!("Warning: glib-compile-schemas failed, GSettings may not work in dev mode");
        }
    }

    println!("cargo:rerun-if-changed=data/com.github.harley.procwatch.gschema.xml");
}
