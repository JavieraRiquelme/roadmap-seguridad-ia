//! Generador estatico del hub de estudio. `cargo run` produce ./dist.
//! Paso a paso: portada, pilares, panel y biblioteca.

mod content;
mod cursos;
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
    let pilares = content::pilares();
    for p in &pilares {
        fs::write(out.join(render::archivo_pilar(p.slug)), render::pilar(p.slug).into_string())?;
    }
    let mut n_lec = 0;
    for p in &pilares {
        for i in 0..render::lecciones_de(p.slug).len() {
            let l = &render::lecciones_de(p.slug)[i].2;
            fs::write(out.join(render::archivo_leccion(p.slug, l.slug)), render::leccion(p.slug, i).into_string())?;
            n_lec += 1;
        }
    }
    fs::write(out.join("panel.html"), render::panel().into_string())?;
    fs::write(out.join("biblioteca.html"), render::biblioteca().into_string())?;
    fs::write(out.join("style.css"), include_str!("../static/style.css"))?;
    fs::write(out.join("app.js"), include_str!("../static/app.js"))?;

    println!("✓ Sitio generado en ./dist (portada + {} pilares + {} lecciones + panel + biblioteca)", pilares.len(), n_lec);
    Ok(())
}
