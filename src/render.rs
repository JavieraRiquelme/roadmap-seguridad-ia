//! Plantillas maud. Sitio multipagina con shell compartida y cinco vistas.
//! Reglas visuales de la dueña:
//!   - Gráfico generativo iridiscente (p5.js) que "juega con la forma", con grano.
//!   - Sobre inky (azul): SOLO line-art blanco (se dibuja con anime.js).
//!   - Info en cajas blancas puras. Títulos Playfair roman + italic.

use crate::content::*;
use maud::{html, Markup, PreEscaped, DOCTYPE};

/// (archivo, codigo, nombre)
const NAV: [(&str, &str, &str); 5] = [
    ("index.html", "00", "Inicio"),
    ("guia.html", "01", "Guía"),
    ("ruta.html", "02", "Ruta"),
    ("panel.html", "03", "Panel"),
    ("recursos.html", "04", "Recursos"),
];

fn shell(active: &str, body: Markup) -> Markup {
    let (_, code, nombre) = NAV.iter().find(|(f, _, _)| *f == active).copied().unwrap();
    html! {
        (DOCTYPE)
        html lang="es" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { "Seguridad de IA · " (nombre) }
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&family=Space+Grotesk:wght@500;600;700&display=swap";
                link rel="stylesheet" href="style.css";
            }
            body {
                div class="grain" aria-hidden="true" {}
                div class="metarow" {
                    div class="wrap" {
                        span { (code) " — " (nombre.to_uppercase()) }
                        span class="mid" { "✦ Panel de aprendizaje" }
                        span { "SEG·IA / 2026" }
                    }
                }
                nav class="nav" {
                    div class="wrap" {
                        a class="brand" href="index.html" { span class="mk" { "✦" } " seg" em { "·IA" } }
                        div class="navlinks" {
                            @for (file, n, name) in NAV.iter() {
                                @let is = *file == active;
                                a class={ "navlink" @if is { " active" } } href=(file) {
                                    span class="n" { (n) } span { (name) }
                                }
                            }
                        }
                    }
                }
                (body)
                footer {
                    div class="wrap" {
                        span { "Documento vivo · tu progreso, planificador y metas se guardan en este navegador." }
                        span class="credito" { "Rust · maud · anime.js — Javiera Riquelme" }
                    }
                }
                script src="https://cdn.jsdelivr.net/npm/animejs@3.2.2/lib/anime.min.js" {}
                script src="app.js" {}
                script src="visual.js" {}
            }
        }
    }
}

/// Diagrama de intersección: line-art BLANCO sobre inky (solo trazo, sin relleno).
/// Cada elemento con clase `draw` lo anima anime.js (stroke-dashoffset).
const DIAGRAMA: &str = r##"
<svg id="diagram" viewBox="0 0 640 330" role="img" aria-label="Interseccion de competencias">
  <g fill="none" stroke="#ffffff" stroke-width="1.4" stroke-linecap="round">
    <line class="draw" x1="150" y1="86" x2="320" y2="165"/>
    <line class="draw" x1="150" y1="244" x2="320" y2="165"/>
    <line class="draw" x1="490" y1="86" x2="320" y2="165"/>
    <line class="draw" x1="490" y1="244" x2="320" y2="165"/>
    <line class="draw" x1="320" y1="56" x2="320" y2="165"/>
    <circle class="draw" cx="150" cy="86" r="5"/>
    <circle class="draw" cx="150" cy="244" r="5"/>
    <circle class="draw" cx="490" cy="86" r="5"/>
    <circle class="draw" cx="490" cy="244" r="5"/>
    <circle class="draw" cx="320" cy="56" r="5"/>
    <circle class="draw" cx="320" cy="165" r="58"/>
  </g>
  <g font-family="Inter, sans-serif" fill="#ffffff">
    <text x="150" y="66" text-anchor="middle" font-size="12.5" font-weight="600">Redes · Distribuido</text>
    <text x="150" y="266" text-anchor="middle" font-size="12.5" font-weight="600">Datos · ML</text>
    <text x="490" y="66" text-anchor="middle" font-size="12.5" font-weight="600">IoT · Ciberfisico</text>
    <text x="490" y="266" text-anchor="middle" font-size="12.5" font-weight="600">Paradigmas</text>
    <text x="320" y="40" text-anchor="middle" font-size="12.5" font-weight="600">Diseno · Escritura</text>
  </g>
  <g font-family="'Playfair Display', serif" fill="#ffffff" font-style="italic" text-anchor="middle">
    <text x="320" y="161" font-size="15">Seguridad</text>
    <text x="320" y="182" font-size="15">de IA / agentes</text>
  </g>
</svg>
"##;

/// Medidor de arco con ticks (estilo "0.9" de Oncopath), line-art.
/// Los ticks arrancan en gris; visual.js colorea los activos y anima el número.
fn gauge_svg() -> Markup {
    let (cx, cy, r1, r2) = (200.0_f64, 185.0_f64, 118.0_f64, 150.0_f64);
    let n = 40;
    let mut ticks = String::new();
    for i in 0..=n {
        let th = std::f64::consts::PI * (1.0 - (i as f64) / (n as f64));
        let (c, s) = (th.cos(), th.sin());
        ticks.push_str(&format!(
            "<line class=\"tick\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\"/>",
            cx + r1 * c, cy - r1 * s, cx + r2 * c, cy - r2 * s
        ));
    }
    maud::PreEscaped(format!(
        "<svg id=\"gauge\" viewBox=\"0 0 400 200\" aria-hidden=\"true\">{}\
         <text id=\"g-num\" x=\"200\" y=\"168\" text-anchor=\"middle\">0%</text></svg>",
        ticks
    ))
}

// ============================= INICIO =============================
pub fn home() -> Markup {
    let body = html! {
        header class="hero" {
            div class="wrap" {
                div class="hero-left" {
                    p class="eyebrow" { "De ratona a experta · 2026" }
                    h1 class="title" { "Seguridad de" span class="l2" { "Sistemas de IA" } }
                    p class="sub" {
                        "Un panel de aprendizaje vivo: guía, ruta por fases y herramientas para avanzar
                        en el cruce entre ciberseguridad, ingeniería de IA, redes y research."
                    }
                    div class="hero-actions" {
                        a href="ruta.html" { span class="q" { "¿Por dónde empiezo?" } span class="go" { "→ Ver la ruta" } }
                        a href="guia.html" { span class="q" { "Estudia los conceptos" } span class="go" { "→ Abrir la guía" } }
                        a href="panel.html" { span class="q" { "Organiza tu semana" } span class="go" { "→ Ir al panel" } }
                    }
                }
            }
        }

        section class="band inky" {
            div class="wrap" {
                div class="tesis-grid" {
                    div {
                        p class="eyebrow" { "La tesis · la intersección" }
                        p class="tesis" { "Las cuatro áreas no son cuatro caminos: " em { "son uno." } }
                        p class="desc" {
                            "La habilidad de fondo es siempre la misma: " strong { "modelar un sistema complejo, encontrar dónde se rompe, y comunicarlo." }
                            " Tu foco: seguridad de sistemas de IA y agentes, apoyada en redes e IoT — donde casi nadie reúne las cinco cosas a la vez."
                        }
                    }
                    div class="diagram-wrap" { (PreEscaped(DIAGRAMA)) }
                }
            }
        }

        section {
            div class="wrap" {
                p class="eyebrow" { "Explora el panel" }
                h2 class="title" { em { "Cuatro" } " vistas" }
                div class="dash-grid" {
                    (dash_card("01", "guia.html", "Guía", "Conceptos clave explicados y cómo estudiarlos."))
                    (dash_card("02", "ruta.html", "Ruta", "Las 5 fases con tareas que marcas y guardas."))
                    (dash_card("03", "panel.html", "Panel", "Planifica tu semana y fija metas con fecha."))
                    (dash_card("04", "recursos.html", "Recursos", "Recomendaciones filtrables por pata."))
                }
            }
        }
    };
    shell("index.html", body)
}

fn dash_card(code: &str, href: &str, titulo: &str, desc: &str) -> Markup {
    html! {
        a class="dash-card" href=(href) {
            div class="card-head" {
                span class="chip-ico" { (code) }
                span class="arrow" { "↗" }
            }
            span class="t" { (titulo) }
            p class="d" { (desc) }
        }
    }
}

// ============================= GUIA =============================
pub fn guia() -> Markup {
    let body = html! {
        header class="hero-min" {
            div class="wrap" {
                p class="eyebrow" { "01 — Guía de estudio" }
                h1 class="title" { "Conceptos " em { "clave" } }
                p class="sub" { "El vocabulario del campo. Una línea cada uno; despliega para la versión explicada." }
            }
        }
        section style="padding-top:20px" {
            div class="wrap" {
                div class="concepts" {
                    @for c in conceptos() {
                        details class="concept" {
                            summary { (PreEscaped(c.pregunta)) }
                            div class="concept-body" { (PreEscaped(c.cuerpo)) }
                        }
                    }
                }
            }
        }
        section style="padding-top:12px" {
            div class="wrap" {
                p class="eyebrow" { "Cómo estudiar" }
                h2 class="title" { "El " em { "método" } }
                div class="metodo" {
                    div class="m" { div class="num" { "1" } h4 { "Leer en 3 pasadas" } p { "Abstract + conclusión → figuras → detalle solo si vale la pena." } }
                    div class="m" { div class="num" { "2" } h4 { "Reproducir" } p { "Recrea el paper o el exploit. Cuando falle, ahí aprendes lo que no está escrito." } }
                    div class="m" { div class="num" { "3" } h4 { "Cuaderno de preguntas" } p { "Anota cada \"¿y si…?\". De ahí salen los proyectos reales." } }
                    div class="m" { div class="num" { "4" } h4 { "Escribir en público" } p { "Un writeup por semana. El acto de escribir es el que fija." } }
                }
            }
        }
    };
    shell("guia.html", body)
}

// ============================= RUTA =============================
pub fn ruta() -> Markup {
    let body = html! {
        header class="hero-min" {
            div class="wrap" {
                p class="eyebrow" { "02 — El camino" }
                h1 class="title" { "La " em { "ruta" } }
                p class="sub" { "No estás en cero: estás bastante arriba. El objetivo es soltar la mano y dirigir. Las fases corren en paralelo, no en serie." }
            }
        }
        section style="padding-top:18px" {
            div class="wrap" {
                p class="eyebrow" { "Dónde estás hoy" }
                h2 class="title" { "Punto de " em { "partida" } }
                div class="tabla-wrap" {
                    table {
                        thead { tr { th { "Área" } th { "Estado" } th class="hide" { "Qué hacer" } } }
                        tbody {
                            @for a in areas() {
                                tr {
                                    td { (a.area) }
                                    td { span class={ "tag " (a.estado.clase()) } { (a.estado.etiqueta()) } }
                                    td class="hide" { (a.accion) }
                                }
                            }
                        }
                    }
                }
            }
        }
        section style="padding-top:12px" {
            div class="wrap" {
                p class="eyebrow" { "El plan" }
                h2 class="title" { "Las " em { "fases" } }
                p class="muted" { "Marca cada tarea: tu progreso se guarda solo y alimenta el panel." }
                div class="timeline" {
                    @for f in fases() {
                        div class="phase" data-phase=(f.num) {
                            div class="phase-head" {
                                span class="phase-num" { (f.num) }
                                div { h3 { (f.titulo) } div class="when" { (f.cuando) } }
                            }
                            p class="phase-intro" { (f.intro) }
                            ul class="tasklist" {
                                @for t in &f.tareas {
                                    li {
                                        input #(t.id) type="checkbox" class="task";
                                        label for=(t.id) { strong { (t.lead) } (t.resto) }
                                    }
                                }
                            }
                            @if let Some(n) = f.nota {
                                div class="note" { span class="flag" { "No negociable" } (n) }
                            }
                        }
                    }
                }
            }
        }
        section style="padding-top:12px" {
            div class="wrap" {
                p class="eyebrow" { "Sostenerlo" }
                h2 class="title" { em { "Checkpoints" } }
                div class="tabla-wrap" {
                    table {
                        thead { tr { th { "Hito" } th { "Señal de que lo lograste" } } }
                        tbody {
                            @for c in checkpoints() {
                                tr { td class="hito" { (c.hito) } td { (c.senal) } }
                            }
                        }
                    }
                }
            }
        }
        div class="progress-wrap" {
            div class="wrap" {
                div class="bar" { i id="bar-fill" {} }
                span class="pct" id="pct-label" { "0 / 0 tareas" }
                button class="reset" id="reset-btn" type="button" { "reiniciar" }
            }
        }
    };
    shell("ruta.html", body)
}

// ============================= PANEL =============================
pub fn panel() -> Markup {
    let body = html! {
        header class="hero-min" {
            div class="wrap" {
                p class="eyebrow" { "03 — Manos a la obra" }
                h1 class="title" { "Panel " em { "interactivo" } }
                p class="sub" { "Tu resumen de progreso, un planificador semanal y tus metas con fecha. Todo se guarda solo en este navegador." }
            }
        }
        section style="padding-top:18px" {
            div class="wrap" {
                p class="eyebrow" { "Tu resumen" }
                h2 class="title" { em { "Cómo" } " vas" }
                div class="dash" {
                    div class="gauge-card" {
                        div class="gauge-head" {
                            span { "Progreso de la ruta" }
                            a class="iconbtn" href="ruta.html" aria-label="Ir a la ruta" { "↗" }
                        }
                        (gauge_svg())
                        p class="gauge-sub" id="g-sub" { "Marca tareas en la Ruta para avanzar." }
                    }
                    div class="tiles" {
                        div class="tile" {
                            div class="left" { span class="tnum" id="s-tasks" { "0" } span class="tlbl" { "tareas completadas" } }
                            a class="iconbtn" href="ruta.html" aria-label="Ir a la ruta" { "↗" }
                        }
                        div class="tile" {
                            div class="left" { span class="tnum" id="s-goals" { "0" } span class="tlbl" { "metas pendientes" } }
                        }
                        div class="tile" {
                            div class="left" { span class="tnum" id="s-days" { "0" } span class="tlbl" { "días con plan" } }
                        }
                    }
                }
            }
        }
        section style="padding-top:12px" {
            div class="wrap" {
                p class="eyebrow" { "Programa tus actividades" }
                h2 class="title" { "Planifica tu " em { "semana" } }
                p class="muted" { "Escribe en cada día lo que vas a hacer — se guarda solo mientras escribes." }
                div class="planner" {
                    @for d in dias() {
                        div class="day" {
                            label class="day-name" for=(format!("plan-{}", d.id)) { (d.nombre) }
                            textarea id=(format!("plan-{}", d.id)) class="plan" rows="4"
                                placeholder="p. ej. 2h picoCTF web + writeup" {}
                        }
                    }
                }

                h2 class="title" style="margin-top:46px" { "Próximas " em { "metas" } }
                p class="muted" { "Metas con fecha objetivo. Agrega, marca como logradas y bórralas." }
                div class="goals" {
                    div class="goal-form" {
                        input type="text" id="goal-text" placeholder="Nueva meta (ej. terminar rustlings)" maxlength="120";
                        input type="date" id="goal-date";
                        button type="button" id="goal-add" { "Agregar" }
                    }
                    ul id="goal-list" class="goal-list" {}
                    p id="goal-empty" class="muted empty" { "Aún no hay metas. Agrega la primera ✦" }
                }
            }
        }
    };
    shell("panel.html", body)
}

// ============================= RECURSOS =============================
pub fn recursos() -> Markup {
    let body = html! {
        header class="hero-min" {
            div class="wrap" {
                p class="eyebrow" { "04 — Qué estudiar" }
                h1 class="title" { em { "Recursos" } }
                p class="sub" { "Filtra por pata. Los marcados con ✦ son por dónde empezar." }
            }
        }
        section style="padding-top:18px" {
            div class="wrap" {
                div class="filters" {
                    @for (tag, label) in filtros() {
                        button type="button" class={ "chip" @if tag == "todos" { " active" } } data-filter=(tag) { (label) }
                    }
                }
                div class="resources" id="resources" {
                    @for r in crate::content::recursos() {
                        div class={ "recurso" @if r.inicio { " destacado" } } data-tag=(r.tag) {
                            div class="recurso-top" {
                                span class="recurso-pata" { (r.pata) }
                                @if r.inicio { span class="star" title="Recomendado para empezar" { "✦" } }
                            }
                            @if let Some(u) = r.url {
                                a class="recurso-nombre" href=(u) target="_blank" rel="noopener" { (r.nombre) }
                            } @else {
                                span class="recurso-nombre" { (r.nombre) }
                            }
                            p class="recurso-nota" { (r.nota) }
                        }
                    }
                }
            }
        }
    };
    shell("recursos.html", body)
}
