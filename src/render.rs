//! Presentacion (maud). Paso a paso: portada + cabecera de cada pilar.

use maud::{html, Markup, DOCTYPE};

use crate::content;
use crate::cursos;
use maud::PreEscaped;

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
    shell_con(titulo, false, body)
}

/// `formulas`: carga KaTeX para mostrar LaTeX (solo en lecciones).
fn shell_con(titulo: &str, formulas: bool, body: Markup) -> Markup {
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
                @if formulas {
                    link rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/KaTeX/0.16.9/katex.min.css";
                    script defer src="https://cdnjs.cloudflare.com/ajax/libs/KaTeX/0.16.9/katex.min.js" {}
                    script defer src="https://cdnjs.cloudflare.com/ajax/libs/KaTeX/0.16.9/contrib/auto-render.min.js" {}
                }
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
                        @let lecs = cursos::lecciones(p.slug, c.codigo);
                        div.col {
                            @if lecs.is_empty() {
                                h3.rot { "REPASAR" }
                                ol { @for r in &c.repasar { li { (flechas(r)) } } }
                            } @else {
                                h3.rot { "CONTENIDOS" }
                                ol.lec-lista {
                                    @for l in &lecs {
                                        @if l.escrita() {
                                            li data-id={ (p.slug) "/" (l.slug) } {
                                                a href=(archivo_leccion(p.slug, l.slug)) { (l.titulo) "\u{a0}→" }
                                            }
                                        } @else {
                                            li.pendiente { (l.titulo) span.pronto { "en preparación" } }
                                        }
                                    }
                                }
                            }
                        }
                        div.col {
                            h3.rot { "PRACTICAR" }
                            p { (c.practicar) }
                        }
                        div.col {
                            h3.rot { "ESCRIBIR" }
                            p { (c.escribir) }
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
                span.sec-nota { "Avanza sola cada vez que terminas un contenido y lo marcas como hecho." }
            }
            @for p in content::pilares() {
                @let total = total_lecciones(p.slug);
                div.prog-fila data-pilar=(p.slug) data-total=(total) {
                    div.prog-id {
                        span.prog-cod { (p.codigo) "  " (p.nombre.to_uppercase()) }
                        a.prog-link href=(archivo_pilar(p.slug)) { "ver pilar ↗" }
                    }
                    div.prog-barra aria-hidden="true" { span {} }
                    div.prog-num {
                        @if total == 0 { span.total { "pronto" } }
                        @else { span.hechos { "0" } span.total { "/" (total) } }
                    }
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

// ============================================================ lecciones

/// Archivo de una leccion: plano, junto al resto (asi style.css y app.js resuelven igual).
pub fn archivo_leccion(pilar: &str, slug: &str) -> String {
    format!("{pilar}-{slug}.html")
}

fn total_lecciones(pilar: &str) -> usize {
    content::pilares()
        .iter()
        .find(|p| p.slug == pilar)
        .map(|p| p.capas.iter().map(|c| cursos::lecciones(pilar, c.codigo).len()).sum())
        .unwrap_or(0)
}

/// Lecciones escritas de un pilar en orden, con su capa: (nivel, codigo de capa, leccion).
pub fn lecciones_de(pilar: &str) -> Vec<(&'static str, &'static str, cursos::Leccion)> {
    let p = content::pilares().into_iter().find(|p| p.slug == pilar).expect("pilar inexistente");
    let mut v = vec![];
    for c in p.capas {
        for l in cursos::lecciones(pilar, c.codigo) {
            if l.escrita() {
                v.push((c.nivel, c.codigo, l));
            }
        }
    }
    v
}

fn bloque(b: &cursos::Bloque) -> Markup {
    use cursos::Bloque::*;
    html! {
        @match b {
            P(t) => p.lec-p { (PreEscaped(*t)) },
            Def(n, t) => div.def { span.def-n { "Definición · " (n) } p { (PreEscaped(*t)) } },
            F(t) => div.formula { (PreEscaped(format!("\\[{t}\\]"))) },
            Code(t) => pre.codigo { code { (t) } },
            Lista(xs) => ol.pasos { @for x in xs.iter() { li { (PreEscaped(*x)) } } },
            Tabla(cab, filas) => div.tabla-wrap { table.tabla {
                thead { tr { @for c in cab.iter() { th { (c) } } } }
                tbody { @for f in filas.iter() { tr { @for c in f.iter() { td { (PreEscaped(*c)) } } } } }
            } },
            Ejemplo(t, ps) => div.ejemplo { span.ej-n { "Ejemplo · " (t) } @for x in ps.iter() { p { (PreEscaped(*x)) } } },
            Nota(t) => p.nota-lec { (PreEscaped(*t)) },
            Clave(t) => div.clave { span.clave-n { "Idea clave" } p { (PreEscaped(*t)) } },
            Visual(id, t) => figure.visual data-visual=(id) {
                figcaption { span.vis-n { "Diagrama" } " " (t) }
                div.vis-lienzo {}
                p.vis-txt {}
                div.vis-ctl {
                    button.vis-ant type="button" { "← Atrás" }
                    span.vis-cont {}
                    button.vis-sig type="button" { "Siguiente paso →" }
                    button.vis-rei type="button" { "Reiniciar" }
                }
            },
            Py(code) => (editor_py(code, None)),
            Reto(enun, ini, pruebas, sol) => div.reto {
                span.reto-n { "Reto de código" }
                p { (PreEscaped(*enun)) }
                (editor_py(ini, Some(pruebas)))
                details { summary { "Ver una solución" } pre.codigo { code { (sol) } } }
            },
        }
    }
}

/// Editor de Python que se ejecuta en el navegador (Pyodide, se carga al primer uso).
/// Con `pruebas`, el boton corre el codigo y luego las pruebas.
fn editor_py(code: &str, pruebas: Option<&str>) -> Markup {
    let filas = code.lines().count() + 1;
    html! {
        div.py data-pruebas=[pruebas] {
            div.py-cab {
                span { "Python · se ejecuta en tu navegador" }
                button.py-rest type="button" { "Restaurar" }
                button.py-run type="button" { @if pruebas.is_some() { "▶ Comprobar" } @else { "▶ Ejecutar" } }
            }
            textarea.py-cod spellcheck="false" autocapitalize="off" rows=(filas) aria-label="Código Python" { (code) }
            pre.py-out hidden {}
        }
    }
}

/// Pagina de una leccion, dividida en ventanas: una idea por ventana, con
/// navegacion anterior/siguiente. Sin JavaScript se ven todas seguidas.
pub fn leccion(pilar: &str, i: usize) -> Markup {
    let p = content::pilares().into_iter().find(|p| p.slug == pilar).expect("pilar inexistente");
    let todas = lecciones_de(pilar);
    let (nivel, capa, l) = &todas[i];
    let temario = cursos::lecciones(pilar, capa);
    let pos = temario.iter().position(|t| t.slug == l.slug).unwrap_or(0) + 1;
    let num = format!("{}.{}", capa.trim_start_matches('0'), pos);
    let archivo_p = archivo_pilar(pilar);
    let id = format!("{pilar}/{}", l.slug);

    // numeracion global de ventanas: 0 = inicio, luego cada paso, luego el cierre
    let mut n = 0usize;
    let mut sig = || { n += 1; n };
    let pasos_n: Vec<Vec<usize>> = l.secciones.iter().map(|s| s.pasos.iter().map(|_| sig()).collect()).collect();
    let v_demo = l.demo.map(|_| sig());
    let v_ej = sig();
    let v_quiz = sig();
    let v_fin = sig();
    let total = v_fin + 1;

    shell_con(l.titulo, true, html! {
        header.lec-head {
            nav.tabs aria-label="Secciones" {
                @for (href, label) in TABS {
                    a.tab.on[href == archivo_p] href=(href) aria-current=[(href == archivo_p).then_some("page")] { (label) }
                }
            }
            p.miga {
                a href=(archivo_p) { (p.nombre.to_uppercase()) }
                " · " (nivel.to_uppercase()) " · LECCIÓN " (num)
            }
            h1.lec-t { (l.titulo) }
            p.lec-bajada { (l.bajada) }
            dl.lec-meta {
                div { dt { "Dedicación" } dd { (l.horas) } }
                div { dt { "Basada en" } dd { (l.fuente) } }
                div { dt { "Ventanas" } dd { (total) } }
            }
        }
        div.lec-cuerpo {
            aside.lec-indice aria-label="En esta lección" {
                span.etiqueta { "EN ESTA LECCIÓN" }
                ol {
                    li { a href="#v0" data-v="0" { "Inicio" } }
                    @for (k, s) in l.secciones.iter().enumerate() {
                        li.ind-sec {
                            a href={ "#v" (pasos_n[k][0]) } data-v=(pasos_n[k][0]) { (k + 1) ". " (s.titulo) }
                            ol.ind-pasos {
                                @for (j, ps) in s.pasos.iter().enumerate() {
                                    li { a href={ "#v" (pasos_n[k][j]) } data-v=(pasos_n[k][j]) { (ps.titulo) } }
                                }
                            }
                        }
                    }
                    @if let Some(v) = v_demo { li { a href={ "#v" (v) } data-v=(v) { "Pruébalo" } } }
                    li { a href={ "#v" (v_ej) } data-v=(v_ej) { "Ejercicios" } }
                    li { a href={ "#v" (v_quiz) } data-v=(v_quiz) { "Autoevaluación" } }
                    li { a href={ "#v" (v_fin) } data-v=(v_fin) { "Cierre y referencias" } }
                }
            }
            article.lec-art data-leccion=(id) data-total=(total) {
                section.ventana id="v0" data-t="Inicio" {
                    p.v-sec { "Lección " (num) " · inicio" }
                    h2.v-t { "Antes de empezar" }
                    div.lec-intro {
                        div.intro-col {
                            h3.etiqueta { "PRERREQUISITOS" }
                            ul { @for x in l.prerrequisitos { li { (PreEscaped(*x)) } } }
                        }
                        div.intro-col {
                            h3.etiqueta { "AL TERMINAR PODRÁS" }
                            ol { @for x in l.objetivos { li { (PreEscaped(*x)) } } }
                        }
                    }
                    div.como {
                        p { strong { "Cómo se recorre." } " La lección está dividida en " (total) " ventanas cortas, una idea por ventana. Avanza con los botones de abajo o con las flechas ← → del teclado; el índice de la izquierda te lleva a cualquier punto." }
                        p { strong { "Diagramas y código." } " Los diagramas se avanzan paso a paso. Los bloques de Python se ejecutan en tu navegador: puedes editarlos y volver a correrlos. La primera ejecución tarda unos segundos mientras se carga Python." }
                    }
                }
                @for (k, s) in l.secciones.iter().enumerate() {
                    @for (j, ps) in s.pasos.iter().enumerate() {
                        section.ventana id={ "v" (pasos_n[k][j]) } data-t=(ps.titulo) {
                            p.v-sec { "Sección " (k + 1) " · " (s.titulo) " · paso " (j + 1) " de " (s.pasos.len()) }
                            h2.v-t { span { (num) "." (k + 1) "." (j + 1) } (ps.titulo) }
                            @for b in ps.bloques { (bloque(b)) }
                        }
                    }
                }
                @if let (Some(d), Some(v)) = (l.demo, v_demo) {
                    section.ventana id={ "v" (v) } data-t="Pruébalo" {
                        p.v-sec { "Práctica libre" }
                        h2.v-t { "Pruébalo" }
                        div.demo data-demo=(d) {}
                    }
                }
                section.ventana id={ "v" (v_ej) } data-t="Ejercicios" {
                    p.v-sec { "Para practicar" }
                    h2.v-t { "Ejercicios" }
                    ol.ejercicios {
                        @for e in l.ejercicios {
                            li {
                                span.nivel { (e.nivel) }
                                p { (PreEscaped(e.enunciado)) }
                                details { summary { "Ver solución" } p { (PreEscaped(e.solucion)) } }
                            }
                        }
                    }
                }
                section.ventana id={ "v" (v_quiz) } data-t="Autoevaluación" {
                    p.v-sec { "Comprueba lo que aprendiste" }
                    h2.v-t { "Autoevaluación" }
                    div.quiz {
                        @for (k, q) in l.quiz.iter().enumerate() {
                            div.preg data-correcta=(q.correcta) {
                                p.q { span.q-n { (format!("{:02}", k + 1)) } (PreEscaped(q.q)) }
                                div.opts {
                                    @for (j, o) in q.opciones.iter().enumerate() {
                                        button.opt type="button" data-i=(j) { (PreEscaped(*o)) }
                                    }
                                }
                                p.por-que hidden { (PreEscaped(q.por_que)) }
                            }
                        }
                    }
                }
                section.ventana id={ "v" (v_fin) } data-t="Cierre" {
                    p.v-sec { "Cierre" }
                    h2.v-t { "Referencias" }
                    ol.refs {
                        @for r in l.referencias {
                            li {
                                (PreEscaped(r.cita))
                                @if let Some(u) = r.url { " " a href=(u) target="_blank" rel="noopener" { "enlace\u{a0}↗" } }
                            }
                        }
                    }
                    div.lec-fin {
                        p.lec-fin-t { "¿Terminaste esta lección?" }
                        button.hecho type="button" aria-pressed="false" data-id=(id) { "Marcar como hecho" }
                        nav.lec-nav aria-label="Otras lecciones" {
                            @if i > 0 {
                                @let ant = &todas[i - 1].2;
                                a.prev href=(archivo_leccion(pilar, ant.slug)) { span { "← lección anterior" } (ant.titulo) }
                            } @else {
                                a.prev href=(archivo_p) { span { "← volver" } (p.nombre) }
                            }
                            @if i + 1 < todas.len() {
                                @let sg = &todas[i + 1].2;
                                a.next href=(archivo_leccion(pilar, sg.slug)) { span { "siguiente lección →" } (sg.titulo) }
                            } @else {
                                a.next href=(archivo_p) { span { "volver al temario →" } (p.nombre) }
                            }
                        }
                    }
                }
                nav.pasador aria-label="Avanzar en la lección" hidden {
                    button.pas-ant type="button" { span { "← Anterior" } b {} }
                    span.pas-cont aria-live="polite" {}
                    button.pas-sig type="button" { span { "Siguiente →" } b {} }
                }
            }
        }
    })
}
