//! Plantillas maud. Sitio multipagina con shell compartida y cinco vistas.
//! Titulos: Playfair combinando roman (normal) + italic (cursiva, en <em>).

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
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&family=Playfair+Display:ital,wght@0,500;0,600;0,700;1,400;1,500;1,600&display=swap";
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
                        span class="credito" { "Rust + maud · Javiera Riquelme" }
                    }
                }
                script src="app.js" {}
            }
        }
    }
}

const DIAGRAMA: &str = r##"
<svg viewBox="0 0 640 320" role="img" aria-label="Diagrama de la interseccion de competencias">
  <defs>
    <radialGradient id="nucleo" cx="50%" cy="42%" r="72%">
      <stop offset="0%" stop-color="#5566d8"/><stop offset="60%" stop-color="#2a38ac"/><stop offset="100%" stop-color="#1d2b9c"/>
    </radialGradient>
  </defs>
  <g stroke="#b9b4cc" stroke-width="1.3" stroke-dasharray="3 5">
    <line x1="140" y1="78" x2="320" y2="160"/><line x1="140" y1="242" x2="320" y2="160"/>
    <line x1="500" y1="78" x2="320" y2="160"/><line x1="500" y1="242" x2="320" y2="160"/>
    <line x1="320" y1="44" x2="320" y2="160"/>
  </g>
  <g font-family="Inter, sans-serif" fill="#141219">
    <circle cx="140" cy="78" r="6" fill="#1d2b9c"/>
    <text x="140" y="56" text-anchor="middle" font-size="13" font-weight="600">Redes · Distribuido</text>
    <text x="140" y="98" text-anchor="middle" font-size="11" fill="#575060">Telematica</text>
    <circle cx="140" cy="242" r="6" fill="#1d2b9c"/>
    <text x="140" y="268" text-anchor="middle" font-size="13" font-weight="600">Datos · ML</text>
    <text x="140" y="226" text-anchor="middle" font-size="11" fill="#575060">data science</text>
    <circle cx="500" cy="78" r="6" fill="#ef4a23"/>
    <text x="500" y="56" text-anchor="middle" font-size="13" font-weight="600">IoT · Ciberfisico</text>
    <text x="500" y="98" text-anchor="middle" font-size="11" fill="#575060">ESP32 + sensores</text>
    <circle cx="500" cy="242" r="6" fill="#ef4a23"/>
    <text x="500" y="268" text-anchor="middle" font-size="13" font-weight="600">Paradigmas</text>
    <text x="500" y="226" text-anchor="middle" font-size="11" fill="#575060">Haskell · C · Rust</text>
    <circle cx="320" cy="44" r="6" fill="#c7a300"/>
    <text x="320" y="26" text-anchor="middle" font-size="13" font-weight="600">Diseno · Escritura</text>
  </g>
  <circle cx="320" cy="160" r="60" fill="url(#nucleo)"/>
  <text x="320" y="156" text-anchor="middle" font-size="15" font-style="italic" font-family="'Playfair Display', serif" fill="#ffffff">Seguridad</text>
  <text x="320" y="177" text-anchor="middle" font-size="15" font-style="italic" font-family="'Playfair Display', serif" fill="#ffffff">de IA / agentes</text>
</svg>
"##;

// ============================= INICIO =============================
pub fn home() -> Markup {
    let body = html! {
        header class="hero" {
            div class="wrap" {
                div class="hero-split" {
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
                    div class="hero-aura" {}
                }
            }
        }

        section class="band inky" {
            div class="wrap" {
                div class="tesis-grid" {
                    div {
                        p class="eyebrow" { "La tesis" }
                        p class="tesis" { "Las cuatro áreas no son cuatro caminos: " em { "son uno." } }
                    }
                    div class="desc" {
                        p { "La habilidad de fondo es siempre la misma: " strong { "modelar un sistema complejo, encontrar dónde se rompe, y comunicarlo." } }
                        p { "Research es eso en lo desconocido; ciberseguridad, en cómo abusar algo; arquitectura, en cómo evitar que se rompa. La IA es donde todo eso está más vivo hoy." }
                    }
                }
            }
        }

        section {
            div class="wrap" {
                p class="eyebrow" { "La intersección" }
                h2 class="title" { "Tu " em { "identidad" } " técnica" }
                p class="muted" style="max-width:60ch" {
                    "El foco: seguridad de sistemas de IA y agentes, apoyada en redes e IoT. Cada satélite es algo que ya tienes; el núcleo es dónde convergen — y dónde casi nadie reúne las cinco cosas a la vez."
                }
                div class="panel diagrama" { (PreEscaped(DIAGRAMA)) }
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
            span class="code" { (code) }
            span class="t" { (titulo) }
            p class="d" { (desc) }
            span class="arrow" { "→" }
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
                div class="summary" {
                    div class="stat" { div class="big" id="s-tasks" { "0" } div class="lbl" { "tareas completadas" } }
                    div class="stat" { div class="big" id="s-goals" { "0" } div class="lbl" { "metas pendientes" } }
                    div class="stat" { div class="big" id="s-days" { "0" } div class="lbl" { "días con plan" } }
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
