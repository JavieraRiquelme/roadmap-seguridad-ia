//! Presentacion (maud). Paso a paso: portada + cabecera de cada pilar.

use maud::{html, Markup, DOCTYPE};

use crate::content;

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

/// Archivo html de cada pilar (el slug "ia-engineering" vive en ia.html).
pub fn archivo_pilar(slug: &str) -> String {
    if slug == "ia-engineering" { "ia.html".to_string() } else { format!("{slug}.html") }
}

/// Documento completo: head, contenido y scripts.
fn shell(titulo: &str, body: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="es" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (titulo) }
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Inter+Tight:wght@400;500;600;900&family=IBM+Plex+Mono&display=swap";
                link rel="stylesheet" href="style.css";
            }
            body {
                (body)
                script src="app.js" {}
            }
        }
    }
}

/// Cabecera estilo Yoko (portada y pilares comparten esta pieza).
struct Hero<'a> {
    activo: &'a str,
    palabra: &'a str,
    linea1: &'a str,
    linea2: &'a str,
    v_top: &'a str,
    v_bot: &'a str,
    sub: bool, // true en paginas internas (un poco mas baja)
    tema: &'a str, // combinacion de la paleta (clase css)
}

/// Sombras de hojas borrosas (las mismas en la cabecera y en la introduccion).
fn sombras() -> Markup {
    html! {
        div.sombras aria-hidden="true" {
            @for (x, y, w, hh, r, o) in SOMBRAS {
                div.sh data-r=(r) style={
                    "left:" (x) "%;top:" (y) "%;width:" (w) "%;height:" (hh)
                    "%;opacity:" (o) ";transform:rotate(" (r) "deg)"
                } {}
            }
        }
    }
}

fn hero(h: &Hero) -> Markup {
    // todas las palabras gigantes miden lo mismo: el tamano lo fija la mas larga
    let largo = content::pilares()
        .iter()
        .map(|p| p.nombre.chars().count())
        .chain([h.palabra.chars().count()])
        .max()
        .unwrap_or(8) as f32;
    let vw = 134.0 / largo;
    let vw_m = 154.0 / largo;
    html! {
        main.hero.sub[h.sub].(h.tema) id="hero" style={ "--mark:" (format!("{vw:.2}")) "vw;--mark-m:" (format!("{vw_m:.2}")) "vw" } {
            (sombras())
            nav.tabs aria-label="Secciones" {
                @for (href, label) in TABS {
                    a.tab.on[href == h.activo] href=(href) aria-current=[(href == h.activo).then_some("page")] { (label) }
                }
            }
            div.addr { p { (h.linea1) br; (h.linea2) } }
            span.vert.v-top { (h.v_top) }
            span.vert.v-bot { (h.v_bot) }
            h1.mark { (h.palabra) }
        }
    }
}

/// Accesos directos: (href, numero, titulo, bajada).
fn accesos() -> Vec<(String, String, String, String)> {
    let mut v: Vec<(String, String, String, String)> = content::pilares()
        .into_iter()
        .map(|p| (archivo_pilar(p.slug), p.codigo.to_string(), p.nombre.to_string(), p.lema.to_string()))
        .collect();
    v.push(("panel.html".into(), "05".into(), "Panel".into(), "Tu semana, tus metas y cuánto llevas.".into()));
    v.push(("biblioteca.html".into(), "06".into(), "Biblioteca".into(), "Todo el material, filtrable por pilar.".into()));
    v
}

pub fn home() -> Markup {
    shell("Fundamentos", html! {
        (hero(&Hero {
            activo: "index.html",
            palabra: "Fundamentos",
            linea1: "Repasar, visualizar,",
            linea2: "practicar y escribir.",
            v_top: "edición 2026",
            v_bot: "4 pilares · 3 capas",
            sub: false,
            tema: "t-wasabi",
        }))
        section.accesos aria-labelledby="acc-t" {
            div.acc-head {
                h2 id="acc-t" { "Contenidos" }
                span { "accesos directos" }
            }
            div.grid {
                @for (i, (href, num, titulo, bajada)) in accesos().iter().enumerate() {
                    a.sq.cafe[(i % 2 == 0)].celeste[(i % 2 == 1)] href=(href) {
                        div.sq-top { span.num { (num) } span.arr { "↗" } }
                        div {
                            h3 { (titulo) }
                            p { (bajada) }
                        }
                    }
                }
            }
        }
        section.intro aria-labelledby="intro-t" {
            (sombras())
            h2.etiqueta id="intro-t" { "DE VUELTA A LA BASE" }
            p.intro-txt {
                "Para quienes ya pasaron por la carrera y necesitan volver a lo esencial sin "
                "empezar de cero. Cuatro pilares, búsqueda, ciberseguridad, IA engineering y "
                "arquitectura, cada uno en tres capas: base, sólido e investigación. En cada "
                "capa repasas lo importante, lo ves en un esquema, lo practicas con las manos "
                "y lo escribes con tus palabras, porque solo entiendes de verdad lo que "
                "puedes explicar."
            }
        }
    })
}

/// Parte el lema en dos lineas por el ":" (o por la mitad si no tiene).
fn dos_lineas(lema: &str) -> (String, String) {
    if let Some(i) = lema.find(':') {
        (lema[..=i].to_string(), lema[i + 1..].trim().to_string())
    } else {
        let palabras: Vec<&str> = lema.split_whitespace().collect();
        let mitad = palabras.len() / 2;
        (palabras[..mitad].join(" "), palabras[mitad..].join(" "))
    }
}

/// Pagina de un pilar. Paso a paso: por ahora solo la cabecera.
pub fn pilar(slug: &str) -> Markup {
    let p = content::pilares().into_iter().find(|p| p.slug == slug).expect("pilar inexistente");
    let archivo = archivo_pilar(p.slug);
    let (l1, l2) = dos_lineas(p.lema);
    let palabra = p.nombre;
    let v_top = format!("pilar {}", p.codigo);
    shell(p.nombre, html! {
        (hero(&Hero {
            activo: &archivo,
            palabra,
            linea1: &l1,
            linea2: &l2,
            v_top: &v_top,
            v_bot: "base · sólido · investigación",
            sub: true,
            tema: tema_pilar(p.slug),
        }))
        @if let Some(n) = p.nota {
            section.etica aria-labelledby="nota-t" {
                h2.etiqueta id="nota-t" { "ANTES DE EMPEZAR" }
                p.etica-txt { (n) }
            }
        }
        section.capas aria-label="Capas del pilar" {
            @for (i, c) in p.capas.iter().enumerate() {
                article.capa.cafe[i % 2 == 0].celeste[i % 2 == 1] aria-labelledby={ "capa-" (c.codigo) } {
                    header.capa-head {
                        span.capa-num { (c.codigo) }
                        h2 id={ "capa-" (c.codigo) } { (c.nivel) }
                        p.capa-obj { (c.objetivo) }
                    }
                    div.capa-cols {
                        div.col {
                            h3.rot { "REPASAR" }
                            ol { @for r in &c.repasar { li { (flechas(r)) } } }
                        }
                        div.col {
                            h3.rot { "PRACTICAR" }
                            p { (c.practicar) }
                            button.paso.marcar type="button" aria-pressed="false"
                                data-id={ (p.slug) "-" (c.codigo) "-practicar" } { "marcar como hecho" }
                        }
                        div.col {
                            h3.rot { "ESCRIBIR" }
                            p { (c.escribir) }
                            button.paso.marcar type="button" aria-pressed="false"
                                data-id={ (p.slug) "-" (c.codigo) "-escribir" } { "marcar como hecho" }
                        }
                        div.col {
                            h3.rot { "RECURSOS" }
                            ul.recursos {
                                @for r in &c.recursos {
                                    li {
                                        span.tipo { (r.tipo.etiqueta()) }
                                        @if let Some(u) = r.url {
                                            a href=(u) target="_blank" rel="noopener" { (r.nombre) "\u{a0}↗" }
                                        } @else {
                                            span.nombre { (r.nombre) }
                                        }
                                        span.nota { (r.nota) }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    })
}

/// Cada pilar combina la paleta distinto; la portada queda en wasabi.
fn tema_pilar(slug: &str) -> &'static str {
    match slug {
        "busqueda" => "t-celeste",
        "ciberseguridad" => "t-cafe",
        "ia-engineering" => "t-noche",
        _ => "t-hielo",
    }
}

/// "a -> b" se muestra como "a → b".
fn flechas(t: &str) -> String {
    t.replace("->", "→")
}

/// Cabecera de herramientas (Panel, Biblioteca): banda cafe baja, distinta del hero de los pilares.
fn banda(activo: &str, palabra: &str, l1: &str, l2: &str, dato: &str) -> Markup {
    html! {
        header.banda {
            nav.tabs aria-label="Secciones" {
                @for (href, label) in TABS {
                    a.tab.on[href == activo] href=(href) aria-current=[(href == activo).then_some("page")] { (label) }
                }
            }
            div.banda-fila {
                h1.banda-t { (palabra) }
                div.banda-lado {
                    p { (l1) br; (l2) }
                    span.banda-dato { (dato) }
                }
            }
        }
    }
}

/// Los 7 dias mas una casilla de metas, para llenar la grilla de 4 x 2.
fn dias_semana() -> Vec<(&'static str, &'static str, &'static str)> {
    let mut v: Vec<_> = content::dias().iter().map(|d| (d.id, d.nombre, "¿Qué toca?")).collect();
    v.push(("metas", "Metas", "¿Qué quieres lograr esta semana?"));
    v
}

/// Panel: progreso por pilar y plan de la semana.
pub fn panel() -> Markup {
    shell("Panel", html! {
        (banda("panel.html", "Panel", "Tu semana, tus metas", "y cuánto llevas.", "seguimiento"))
        section.progreso aria-labelledby="prog-t" {
            div.sec-head {
                h2.etiqueta id="prog-t" { "PROGRESO POR PILAR" }
                span.sec-nota { "Avanza solo a medida que marcas como hecho cada contenido de los pilares." }
            }
            @for p in content::pilares() {
                div.prog-fila data-pilar=(p.slug) {
                    div.prog-id {
                        span.prog-cod { (p.codigo) "  " (p.nombre.to_uppercase()) }
                        a.prog-link href=(archivo_pilar(p.slug)) { "ver pilar ↗" }
                    }
                    div.prog-barra aria-hidden="true" { span {} }
                    div.prog-num { span.hechos { "0" } span.total { "/" (p.capas.len() * 2) } }
                }
            }
        }
        section.semana aria-labelledby="sem-t" {
            div.sec-head {
                h2.etiqueta id="sem-t" { "PLAN DE LA SEMANA" }
                span.sec-nota { "Escribe qué toca cada día. También se guarda solo." }
            }
            div.dias {
                @for (i, (id, nombre, ph)) in dias_semana().iter().enumerate() {
                    // tablero de ajedrez en 4 columnas x 2 filas
                    @let cafe = (i / 4 + i % 4) % 2 == 0;
                    label.dia.cafe[cafe].celeste[!cafe] {
                        span.dia-n { (nombre) }
                        textarea data-dia=(id) rows="6" placeholder=(ph) {}
                        span.dia-estado aria-live="polite" {}
                    }
                }
            }
        }
    })
}

/// Biblioteca: por ahora solo la cabecera.
pub fn biblioteca() -> Markup {
    let total: usize = content::pilares().iter().flat_map(|p| &p.capas).map(|c| c.recursos.len()).sum();
    let v_top = format!("{total} recursos");
    shell("Biblioteca", html! {
        (banda("biblioteca.html", "Biblioteca", "Todo el material,", "ordenado por pilar.", &v_top))
        section.indice aria-label="Índice de recursos" {
            span.lado.izq aria-hidden="true" { "PILARES" }
            span.lado.der aria-hidden="true" { "PILARES" }
            div.indice-cols {
                @for p in content::pilares().iter() {
                    div.grupo {
                        h2.grupo-t { span.grupo-n { (p.codigo) } (p.nombre.to_uppercase()) }
                        @for c in &p.capas {
                            @for r in &c.recursos {
                                div.item {
                                    @if let Some(u) = r.url {
                                        a.item-n href=(u) target="_blank" rel="noopener" { (r.nombre) "\u{a0}↗" }
                                    } @else {
                                        span.item-n { (r.nombre) }
                                    }
                                    span.item-s { (r.nota) }
                                    span.item-k { (c.nivel) " · " (r.tipo.etiqueta()) }
                                }
                            }
                        }
                    }
                }
            }
        }
    })
}
