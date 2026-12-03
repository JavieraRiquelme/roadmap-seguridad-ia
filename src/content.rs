//! Datos del roadmap. Separar contenido de presentacion hace el proyecto
//! replicable: para adaptarlo, edita aqui y vuelve a correr `cargo run`.

/// Estado de un area de conocimiento.
#[derive(Clone, Copy)]
pub enum Estado {
    Solido,
    Medio,
    Hueco,
}

impl Estado {
    pub fn clase(&self) -> &'static str {
        match self {
            Estado::Solido => "t-ok",
            Estado::Medio => "t-mid",
            Estado::Hueco => "t-gap",
        }
    }
    pub fn etiqueta(&self) -> &'static str {
        match self {
            Estado::Solido => "solido",
            Estado::Medio => "a repasar",
            Estado::Hueco => "hueco",
        }
    }
}

pub struct AreaFila {
    pub area: &'static str,
    pub estado: Estado,
    pub accion: &'static str,
}

pub struct Tarea {
    pub id: &'static str,
    pub lead: &'static str,
    pub resto: &'static str,
}

pub struct Fase {
    pub num: &'static str,
    pub titulo: &'static str,
    pub cuando: &'static str,
    pub intro: &'static str,
    pub tareas: Vec<Tarea>,
    pub nota: Option<&'static str>,
}

pub struct Concepto {
    pub pregunta: &'static str,
    /// HTML en linea (se inyecta tal cual).
    pub cuerpo: &'static str,
}

pub struct Recurso {
    pub pata: &'static str,
    pub tag: &'static str, // clase de filtro
    pub nombre: &'static str,
    pub url: Option<&'static str>,
    pub nota: &'static str,
    pub inicio: bool, // recomendado para empezar
}

pub struct Checkpoint {
    pub hito: &'static str,
    pub senal: &'static str,
}

pub struct Dia {
    pub id: &'static str,
    pub nombre: &'static str,
}

pub fn areas() -> Vec<AreaFila> {
    vec![
        AreaFila { area: "Algoritmos y estructuras (C)", estado: Estado::Solido, accion: "Mantener con CTFs" },
        AreaFila { area: "Paradigmas (Haskell, C, Java)", estado: Estado::Solido, accion: "Ventaja para research" },
        AreaFila { area: "Data mining / data science", estado: Estado::Solido, accion: "Reorientar a LLMs" },
        AreaFila { area: "Full-stack (Next, React, MySQL)", estado: Estado::Medio, accion: "Usar como herramienta" },
        AreaFila { area: "Hardware (ESP32, sensores)", estado: Estado::Solido, accion: "Reactivar para IoT sec" },
        AreaFila { area: "Python", estado: Estado::Medio, accion: "Fase 0" },
        AreaFila { area: "Rust", estado: Estado::Hueco, accion: "Subir de a poco" },
        AreaFila { area: "Redes / SO profundo", estado: Estado::Medio, accion: "Lo da Telematica" },
        AreaFila { area: "Seguridad ofensiva practica", estado: Estado::Hueco, accion: "CTFs ya" },
        AreaFila { area: "Internals de IA (RAG, agentes)", estado: Estado::Hueco, accion: "Construir de cero" },
        AreaFila { area: "Research (reproducir papers)", estado: Estado::Hueco, accion: "Practica dirigida" },
    ]
}

pub fn conceptos() -> Vec<Concepto> {
    vec![
        Concepto {
            pregunta: "¿Qué es <em>prompt injection</em>?",
            cuerpo: "<p>Hacer que un modelo obedezca instrucciones que no vienen del usuario legítimo, sino escondidas en el <strong>contenido que el modelo lee</strong> (una web, un PDF, un correo, datos). El modelo no distingue bien \"instrucción\" de \"dato\", y ahí está el agujero.</p><p><strong>Directa:</strong> el atacante escribe el prompt. <strong>Indirecta:</strong> el veneno está en datos que el modelo ingiere después — la más peligrosa en agentes con acceso a herramientas.</p>",
        },
        Concepto {
            pregunta: "¿Qué es un <em>RAG</em>?",
            cuerpo: "<p><em>Retrieval-Augmented Generation</em>: antes de responder, el sistema <strong>busca</strong> fragmentos relevantes en una base de conocimiento (vía <code>embeddings</code> + índice vectorial) y se los pasa al modelo como contexto. Así responde con información que no estaba en sus pesos. Es la arquitectura más común hoy — y una superficie de ataque: si envenenas lo que se recupera, controlas la respuesta.</p>",
        },
        Concepto {
            pregunta: "¿Qué es un <em>agente</em> de IA?",
            cuerpo: "<p>Un LLM dentro de un <strong>bucle</strong> que puede llamar herramientas (buscar, ejecutar código, leer archivos, mandar correos) y actuar sobre el resultado. El salto de riesgo es enorme: ya no solo <em>dice</em> cosas, <strong>hace</strong> cosas. Una inyección en un agente puede exfiltrar datos o ejecutar acciones reales.</p>",
        },
        Concepto {
            pregunta: "¿Qué es un <em>CTF</em>?",
            cuerpo: "<p><em>Capture The Flag</em>: competencias de seguridad donde resuelves retos (web, binario, cripto, forense) para encontrar una \"flag\". Es la forma estándar y <strong>legal</strong> de practicar hacking ofensivo. Empezar: <code>picoCTF</code>.</p>",
        },
        Concepto {
            pregunta: "¿Qué es <em>seguridad de IoT</em>?",
            cuerpo: "<p>Proteger dispositivos ciberfísicos (sensores, actuadores, microcontroladores como tu ESP32) y sus comunicaciones. Combina redes, hardware y criptografía. Nicho con pocos expertos — y tú ya construiste uno de estos sistemas completos.</p>",
        },
        Concepto {
            pregunta: "¿Qué es <em>bug bounty</em> y divulgación responsable?",
            cuerpo: "<p>Programas donde una organización <strong>autoriza</strong> que busques vulnerabilidades en sus sistemas, dentro de un alcance definido, y te paga o reconoce por reportarlas de forma responsable (sin publicarlas antes de que las arreglen). Plataforma típica: <code>HackerOne</code>. Es research ofensivo, legal y remunerado.</p>",
        },
    ]
}

pub fn fases() -> Vec<Fase> {
    vec![
        Fase {
            num: "00",
            titulo: "Soltar la mano",
            cuando: "1–2 semanas · repaso activo construyendo, no releyendo",
            intro: "Se recupera fluidez construyendo cosas pequeñas. Con vacaciones y hartas horas, esto se cierra en días.",
            tareas: vec![
                Tarea { id: "t0a", lead: "Python:", resto: " 10 ejercicios tipo (parsing, HTTP, archivos, scraper) con pytest desde el día uno." },
                Tarea { id: "t0b", lead: "C / punteros:", resto: " un par de retos de memoria (buffer, strings) — sirven para la parte binaria de CTFs." },
                Tarea { id: "t0c", lead: "Rust:", resto: " rustlings completo + reescribir 1 script de Python en Rust." },
                Tarea { id: "t0d", lead: "Redes:", resto: " levantar un server HTTP mínimo y ver su tráfico en Wireshark; identificar el handshake TLS." },
                Tarea { id: "t0e", lead: "Git:", resto: " crear el repo donde vivirán todos tus proyectos y writeups." },
            ],
            nota: None,
        },
        Fase {
            num: "01",
            titulo: "Seguridad ofensiva práctica",
            cuando: "continua · el hueco #1 se cierra haciendo",
            intro: "La teoría la tienes; falta hacer. Corre en paralelo a todo lo demás, para siempre.",
            tareas: vec![
                Tarea { id: "t1a", lead: "picoCTF:", resto: " empezar por web, luego binario/pwn." },
                Tarea { id: "t1b", lead: "TryHackMe → HackTheBox:", resto: " máquinas guiadas, luego libres." },
                Tarea { id: "t1c", lead: "OWASP Top 10:", resto: " reproducir cada categoría en un lab propio." },
                Tarea { id: "t1d", lead: "Lab en casa:", resto: " VMs vulnerables en tu red (solo lo tuyo)." },
                Tarea { id: "t1e", lead: "Hábito clave:", resto: " un writeup publicado por semana." },
            ],
            nota: Some("No negociable: solo tocas lo que es tuyo o lo que tiene autorización expresa y por escrito. En Chile el acceso no autorizado es delito (Ley 21.459). La ética no frena tu carrera: es lo que te hace contratable."),
        },
        Fase {
            num: "02",
            titulo: "IA por dentro",
            cuando: "1–2 meses · implementar de cero antes de usar frameworks",
            intro: "Tienes data science, pero no aún IA moderna por dentro. Entender el motor vale más que 10 librerías.",
            tareas: vec![
                Tarea { id: "t2a", lead: "Transformer mínimo", resto: " de cero (Let's build GPT, Karpathy)." },
                Tarea { id: "t2b", lead: "RAG mínimo sin framework:", resto: " embeddings + índice propio + un LLM." },
                Tarea { id: "t2c", lead: "Agente con tools:", resto: " un loop que llama funciones." },
                Tarea { id: "t2d", lead: "Tu diferencial — romperlo:", resto: " atacar tu RAG y tu agente con prompt injection y documentar mitigaciones." },
            ],
            nota: None,
        },
        Fase {
            num: "03",
            titulo: "Research como práctica",
            cuando: "continua · reproduce antes de crear",
            intro: "El salto de buena a investigadora no es más cursos. Es esto, y empieza ya en paralelo.",
            tareas: vec![
                Tarea { id: "t3a", lead: "Leer con método (3 pasadas):", resto: " abstract+conclusión → figuras → detalle." },
                Tarea { id: "t3b", lead: "Reproducir UN paper", resto: " de prompt injection / seguridad de agentes." },
                Tarea { id: "t3c", lead: "Cuaderno de preguntas:", resto: " cada \"¿y si…?\" anotado." },
                Tarea { id: "t3d", lead: "Escribir en público:", resto: " blog con writeups y reproducciones." },
            ],
            nota: None,
        },
        Fase {
            num: "04",
            titulo: "Profundidad en la intersección",
            cuando: "6–18 meses · de seguir un plan a ser referente",
            intro: "Aquí dejas de seguir un plan y empiezas a ser referente en algo. Tu intersección: seguridad de agentes e IoT.",
            tareas: vec![
                Tarea { id: "t4a", lead: "Proyecto largo propio", resto: " que crezca meses (auditar prompt injection en agentes, o seguridad de un IoT real)." },
                Tarea { id: "t4b", lead: "Especializar el cruce:", resto: " seguridad de sistemas de IA." },
                Tarea { id: "t4c", lead: "Rodearte:", resto: " CTF, grupos USM, Discords, open source." },
                Tarea { id: "t4d", lead: "Academia:", resto: " ayudantía o proyecto de título en el tema con un profe de redes/seguridad." },
            ],
            nota: None,
        },
    ]
}

pub fn recursos() -> Vec<Recurso> {
    vec![
        Recurso { pata: "Seguridad", tag: "seguridad", nombre: "picoCTF", url: Some("https://picoctf.org/"), nota: "Primer CTF, desde cero", inicio: true },
        Recurso { pata: "Seguridad", tag: "seguridad", nombre: "PortSwigger Web Security Academy", url: Some("https://portswigger.net/web-security"), nota: "Labs de web, guiados y gratis", inicio: true },
        Recurso { pata: "Seguridad", tag: "seguridad", nombre: "OverTheWire", url: Some("https://overthewire.org/wargames/"), nota: "Fundamentos Linux/binario", inicio: false },
        Recurso { pata: "Seguridad", tag: "seguridad", nombre: "The Web Application Hacker's Handbook", url: None, nota: "Biblia de web hacking", inicio: false },
        Recurso { pata: "IA", tag: "ia", nombre: "Let's build GPT (Karpathy)", url: Some("https://www.youtube.com/watch?v=kCc8FmEb1nY"), nota: "Transformer de cero", inicio: true },
        Recurso { pata: "IA", tag: "ia", nombre: "Spinning Up (OpenAI)", url: Some("https://spinningup.openai.com/"), nota: "Bases solidas de IA moderna", inicio: false },
        Recurso { pata: "AI security", tag: "aisec", nombre: "OWASP Top 10 for LLMs", url: Some("https://genai.owasp.org/"), nota: "Riesgos de apps con LLM", inicio: true },
        Recurso { pata: "AI security", tag: "aisec", nombre: "arXiv cs.CR — prompt injection", url: Some("https://arxiv.org/list/cs.CR/recent"), nota: "Papers frescos del tema", inicio: false },
        Recurso { pata: "Redes / Arq.", tag: "redes", nombre: "Designing Data-Intensive Applications", url: None, nota: "Sistemas distribuidos (el libro)", inicio: false },
        Recurso { pata: "Redes / Arq.", tag: "redes", nombre: "Blogs de ingenieria (Cloudflare, Netflix)", url: None, nota: "Arquitecturas reales", inicio: false },
        Recurso { pata: "Research", tag: "research", nombre: "Papers with Code", url: Some("https://paperswithcode.com/"), nota: "Papers + implementaciones", inicio: true },
        Recurso { pata: "Research", tag: "research", nombre: "arXiv cs.LG / cs.AI", url: Some("https://arxiv.org/list/cs.LG/recent"), nota: "Fuente de papers de IA", inicio: false },
        Recurso { pata: "Math", tag: "math", nombre: "3Blue1Brown — Álgebra lineal", url: Some("https://www.3blue1brown.com/topics/linear-algebra"), nota: "Intuicion para IA", inicio: false },
    ]
}

pub fn filtros() -> Vec<(&'static str, &'static str)> {
    vec![
        ("todos", "Todos"),
        ("seguridad", "Seguridad"),
        ("ia", "IA"),
        ("aisec", "AI security"),
        ("redes", "Redes / Arq."),
        ("research", "Research"),
        ("math", "Math"),
    ]
}

pub fn checkpoints() -> Vec<Checkpoint> {
    vec![
        Checkpoint { hito: "Mes 1", senal: "Mano suelta + primeros 5 retos de picoCTF resueltos y escritos" },
        Checkpoint { hito: "Mes 3", senal: "RAG propio hecho y roto con prompt injection; 10+ writeups" },
        Checkpoint { hito: "Mes 6", senal: "Un paper de cs.CR reproducido; proyecto largo en marcha" },
        Checkpoint { hito: "Mes 12", senal: "Reporte real (bug bounty/CVE) o primera pregunta de research propia" },
        Checkpoint { hito: "Mes 18", senal: "Referente en tu nicho: te citan, te invitan, o usan tu proyecto" },
    ]
}

pub fn dias() -> Vec<Dia> {
    vec![
        Dia { id: "lun", nombre: "Lunes" },
        Dia { id: "mar", nombre: "Martes" },
        Dia { id: "mie", nombre: "Miércoles" },
        Dia { id: "jue", nombre: "Jueves" },
        Dia { id: "vie", nombre: "Viernes" },
        Dia { id: "sab", nombre: "Sábado" },
        Dia { id: "dom", nombre: "Domingo" },
    ]
}
