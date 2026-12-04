//! Presentacion (maud). Paso a paso: por ahora solo existe el banner de entrada.

use maud::{html, Markup, PreEscaped, DOCTYPE};

/// Tabs de navegacion: solo texto negro.
const TABS: [(&str, &str); 7] = [
    ("index.html", "Fundamentos"),
    ("busqueda.html", "Búsqueda"),
    ("ciberseguridad.html", "Ciberseguridad"),
    ("ia.html", "IA Engineering"),
    ("arquitectura.html", "Arquitectura"),
    ("panel.html", "Panel"),
    ("biblioteca.html", "Biblioteca"),
];

/// Dibujos a mano (se dibujan solos al cargar).
const LOOP: &str = r#"<svg class="doodle d-loop" viewBox="0 0 140 110" aria-hidden="true"><path pathLength="1" d="M70 12 C 24 8, 6 40, 18 68 C 32 98, 102 102, 124 70 C 142 42, 116 10, 66 14 C 40 17, 28 30, 30 34"/></svg>"#;
const SCRIBBLE: &str = r#"<svg class="scribble" viewBox="0 0 420 190" aria-hidden="true"><path pathLength="1" d="M28 128 C 6 62, 118 18, 160 74 C 204 132, 92 168, 70 116 C 48 64, 196 26, 244 84 C 292 140, 184 176, 172 124 C 160 74, 304 36, 346 92 C 388 148, 290 170, 306 118 C 318 82, 380 70, 404 96"/></svg>"#;
const SQUIGGLE: &str = r#"<svg class="doodle d-squig" viewBox="0 0 260 30" aria-hidden="true"><path pathLength="1" d="M4 18 C 24 4, 40 28, 62 14 S 102 4, 124 18 S 166 28, 188 12 S 232 6, 256 16"/></svg>"#;

/// Badge de circulos (cluster asimetrico) que gira hacia el mouse.
fn badge() -> Markup {
    let dots: [(f32, f32, f32); 3] = [
        (38.0, 40.0, 17.0), (68.0, 62.0, 10.0), (40.0, 74.0, 5.5),
    ];
    let mut s = String::from(r##"<svg viewBox="0 0 100 100" aria-hidden="true"><circle cx="50" cy="50" r="48" fill="#f4f2f7"/>"##);
    for (x, y, r) in dots {
        s.push_str(&format!(r##"<circle cx="{x}" cy="{y}" r="{r}" fill="#0d0d10"/>"##));
    }
    s.push_str("</svg>");
    html! { (PreEscaped(s)) }
}

pub fn home() -> Markup {
    html! {
        (DOCTYPE)
        html lang="es" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { "Fundamentos" }
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Rubik:wght@400;500;600&family=Space+Mono:wght@400;700&display=swap";
                link rel="stylesheet" href="style.css";
            }
            body {
                main.banner id="banner" {
                    div.field aria-hidden="true" {
                        div.blk.b1 data-d="0.5" {}
                        div.blk.b2 data-d="0.9" {}
                        div.blk.b3 data-d="0.35" {}
                        div.blk.b4 data-d="0.8" {}
                        div.blk.b5 data-d="1.1" {}
                        div.blk.b6 data-d="0.6" {}
                        div.blk.b7 data-d="1.3" {}
                        div.blk.b8 data-d="0.7" {}
                    }
                    canvas id="trail" aria-hidden="true" {}

                    div.panel {
                        nav.tabs aria-label="Secciones" {
                            @for (i, (href, label)) in TABS.iter().enumerate() {
                                a.tab.on[i == 0] href=(href) { (label) }
                            }
                        }
                        p.kicker {
                            "Repasar, visualizar," br;
                            "practicar y escribir:" br;
                            "un hub de"
                            (PreEscaped(SQUIGGLE))
                        }
                        div.meta {
                            div.col { span.k { "Edición" } span.v { "2026" } }
                            div.col { span.k { "Pilares" } span.v { "04" } (PreEscaped(LOOP)) }
                            div.col { span.k { "Capas" } span.v { "03" } }
                            div.col { span.k { "Método" } span.v { "R·V·P·E" } }
                        }
                        h1.mega { "Fundamentos" }
                        (PreEscaped(SCRIBBLE))
                    }

                    aside.stub {
                        div.badge id="badge" { (badge()) }
                        span.code { "F01" }
                        span.vtext { "Búsqueda · Ciberseguridad · IA · Arquitectura" }
                        span.serial { "FND-2026-0412" }
                    }
                }
                script src="app.js" {}
            }
        }
    }
}
