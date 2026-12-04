//! Generador estatico del hub de estudio. `cargo run` produce ./dist.
//! Paso a paso: por ahora solo la vista de entrada (banner).

mod content;
mod render;

use std::fs;
use std::path::Path;

fn main() -> std::io::Result<()> {
    let out = Path::new("dist");
    if out.exists() {
        fs::remove_dir_all(out)?; // limpiar paginas viejas
    }
    fs::create_dir_all(out)?;

    fs::write(out.join("index.html"), render::home().into_string())?;
    fs::write(out.join("style.css"), include_str!("../static/style.css"))?;
    fs::write(out.join("app.js"), include_str!("../static/app.js"))?;

    println!("✓ Sitio generado en ./dist (banner de entrada)");
    Ok(())
}
