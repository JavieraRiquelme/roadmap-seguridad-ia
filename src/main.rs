//! Generador estatico del panel de aprendizaje (sitio multipagina).
//!
//! `cargo run` produce ./dist con una pagina HTML por vista mas el CSS y el JS.
//! El contenido vive en `content.rs`; la presentacion en `render.rs`.

mod content;
mod render;

use std::fs;
use std::path::Path;

fn main() -> std::io::Result<()> {
    let out = Path::new("dist");
    fs::create_dir_all(out)?;

    let paginas: [(&str, fn() -> maud::Markup); 5] = [
        ("index.html", render::home),
        ("guia.html", render::guia),
        ("ruta.html", render::ruta),
        ("panel.html", render::panel),
        ("recursos.html", render::recursos),
    ];
    for (archivo, func) in paginas {
        fs::write(out.join(archivo), func().into_string())?;
    }

    fs::write(out.join("style.css"), include_str!("../static/style.css"))?;
    fs::write(out.join("app.js"), include_str!("../static/app.js"))?;
    fs::write(out.join("visual.js"), include_str!("../static/visual.js"))?;

    println!("✓ Sitio generado en ./dist ({} páginas + style.css + app.js)", paginas.len());
    Ok(())
}
