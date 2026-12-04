//! Presentacion (maud). Paso a paso: por ahora solo la vista de entrada (estilo Yoko).

use maud::{html, Markup, DOCTYPE};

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

/// Sombras difusas tipo luz entre hojas: x%, y%, ancho%, alto%, rotacion, opacidad.
const SOMBRAS: [(f32, f32, f32, f32, f32, f32); 13] = [
    (4.0, 6.0, 38.0, 13.0, -20.0, 0.55), (58.0, 0.0, 30.0, 10.0, 25.0, 0.40),
    (76.0, 20.0, 26.0, 40.0, -35.0, 0.45), (-8.0, 38.0, 32.0, 22.0, 15.0, 0.60),
    (20.0, 28.0, 24.0, 11.0, 40.0, 0.35), (44.0, 56.0, 40.0, 22.0, -10.0, 0.50),
    (70.0, 58.0, 34.0, 18.0, 30.0, 0.55), (-6.0, 76.0, 42.0, 26.0, -25.0, 0.65),
    (30.0, 84.0, 30.0, 18.0, 20.0, 0.50), (84.0, 84.0, 28.0, 24.0, -40.0, 0.55),
    (50.0, 18.0, 18.0, 30.0, 60.0, 0.30), (8.0, 58.0, 16.0, 26.0, -50.0, 0.40),
    (62.0, 36.0, 14.0, 22.0, 70.0, 0.30),
];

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
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Inter+Tight:wght@400;500;900&display=swap";
                link rel="stylesheet" href="style.css";
            }
            body {
                main.hero id="hero" {
                    div.sombras aria-hidden="true" {
                        @for (x, y, w, h, r, o) in SOMBRAS {
                            div.sh data-r=(r) style={
                                "left:" (x) "%;top:" (y) "%;width:" (w) "%;height:" (h)
                                "%;opacity:" (o) ";transform:rotate(" (r) "deg)"
                            } {}
                        }
                    }

                    nav.tabs aria-label="Secciones" {
                        @for (i, (href, label)) in TABS.iter().enumerate() {
                            a.tab.on[i == 0] href=(href) { (label) }
                        }
                    }

                    div.addr {
                        p { "Repasar, visualizar," br; "practicar y escribir." }
                    }

                    span.vert.v-top { "edición 2026" }
                    span.vert.v-bot { "4 pilares · 3 capas" }
                    span.pill id="pill" { "HUB DE ESTUDIO" }

                    h1.mark { "fundamentos" }
                }
                script src="app.js" {}
            }
        }
    }
}
