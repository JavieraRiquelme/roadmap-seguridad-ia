//! Datos del hub de estudio. Separar contenido de presentacion hace el proyecto
//! replicable: para adaptarlo, edita aqui y vuelve a correr `cargo run`.
//!
//! El sitio es transversal (sobre los temas, no sobre una persona). Esta pensado
//! para alguien con formacion previa que necesita REPASAR, VISUALIZAR lo abstracto
//! con esquemas, PRACTICAR y ESCRIBIR. Se organiza en 4 pilares; cada pilar tiene
//! 3 capas de profundidad: Base -> Solido -> Investigacion.

/// Tipo de recurso (para etiqueta y filtro en la biblioteca).
#[derive(Clone, Copy)]
pub enum Tipo {
    Libro,
    Curso,
    Lab,
    Paper,
    Video,
    Herramienta,
}

impl Tipo {
    pub fn etiqueta(&self) -> &'static str {
        match self {
            Tipo::Libro => "libro",
            Tipo::Curso => "curso",
            Tipo::Lab => "lab",
            Tipo::Paper => "paper",
            Tipo::Video => "video",
            Tipo::Herramienta => "tool",
        }
    }
}

pub struct Recurso {
    pub tipo: Tipo,
    pub nombre: &'static str,
    pub url: Option<&'static str>,
    pub nota: &'static str,
}

/// Una capa de profundidad dentro de un pilar.
pub struct Capa {
    pub codigo: &'static str, // "01" / "02" / "03"
    pub nivel: &'static str,  // "Base", "Solido", "Investigacion"
    pub objetivo: &'static str,
    pub repasar: Vec<&'static str>, // conceptos a reconstruir
    pub practicar: &'static str,    // la prueba concreta (se trackea en el panel)
    pub escribir: &'static str,     // que documentar
    pub recursos: Vec<Recurso>,
}

pub struct Pilar {
    pub slug: &'static str,
    pub codigo: &'static str,
    pub nombre: &'static str,
    pub lema: &'static str,
    pub que_es: &'static str,
    pub esquema: &'static str, // id del diagrama line-art (lo elige render.rs)
    pub nota: Option<&'static str>,
    pub capas: Vec<Capa>,
}

pub struct Concepto {
    pub termino: &'static str,
    pub cuerpo: &'static str, // HTML en linea
}

pub struct Verbo {
    pub nombre: &'static str,
    pub idea: &'static str,
}

pub struct Dia {
    pub id: &'static str,
    pub nombre: &'static str,
}

/// El metodo de estudio, transversal a todo el sitio.
pub fn metodo() -> Vec<Verbo> {
    vec![
        Verbo { nombre: "Repasar", idea: "No releer: reconstruir. Si no lo puedes explicar o programar, aun no lo sabes." },
        Verbo { nombre: "Visualizar", idea: "Dibuja lo abstracto. Un esquema que se dibuja solo fija una idea mejor que un parrafo." },
        Verbo { nombre: "Practicar", idea: "Cada capa termina en algo que hiciste: un lab, un ataque, un sistema." },
        Verbo { nombre: "Escribir", idea: "Publica writeups. Escribir es pensar despacio, y es tu portafolio." },
    ]
}

pub fn pilares() -> Vec<Pilar> {
    vec![
        // ---------------------------------------------------------------- 01
        Pilar {
            slug: "busqueda",
            codigo: "01",
            nombre: "Búsqueda",
            lema: "Encontrar la aguja: de índices invertidos a vectores.",
            que_es: "La recuperación de información es la ciencia de encontrar, entre millones de documentos, los pocos que importan, y ordenarlos por relevancia. Es la base silenciosa de los buscadores, del RAG y de la memoria de los agentes.",
            esquema: "ir",
            nota: None,
            capas: vec![
                Capa {
                    codigo: "01",
                    nivel: "Base",
                    objetivo: "Entender cómo un buscador clásico encuentra y ordena.",
                    repasar: vec![
                        "Índice invertido: del documento a término -> lista de postings",
                        "Tokenización, stemming y stopwords",
                        "Ranking clásico: TF-IDF y BM25",
                        "Métricas básicas: precision, recall, F1",
                    ],
                    practicar: "Construye un mini-buscador: índice invertido + ranking BM25 sobre un corpus de texto, sin librerías de búsqueda.",
                    escribir: "Un writeup que explique por qué BM25 le gana a TF-IDF, con un ejemplo numérico.",
                    recursos: vec![
                        Recurso { tipo: Tipo::Libro, nombre: "Introduction to Information Retrieval", url: Some("https://nlp.stanford.edu/IR-book/"), nota: "El clásico de Manning, gratis online" },
                        Recurso { tipo: Tipo::Curso, nombre: "Stanford CS276", url: Some("https://web.stanford.edu/class/cs276/"), nota: "IR desde los fundamentos" },
                        Recurso { tipo: Tipo::Herramienta, nombre: "rank-bm25 (Python)", url: Some("https://github.com/dorianbrown/rank_bm25"), nota: "Para comparar contra tu implementación" },
                    ],
                },
                Capa {
                    codigo: "02",
                    nivel: "Sólido",
                    objetivo: "Pasar de palabras a significado: búsqueda vectorial y RAG.",
                    repasar: vec![
                        "Embeddings: texto -> vectores densos",
                        "Vecinos aproximados (ANN): HNSW, IVF",
                        "Búsqueda híbrida: léxica (BM25) + densa",
                        "Reranking con cross-encoders",
                        "RAG: recuperar -> aumentar -> generar",
                    ],
                    practicar: "Un RAG propio con búsqueda híbrida + reranker sobre tus apuntes; mídelo con un set de preguntas.",
                    escribir: "Compara, con números, tu RAG con y sin reranking.",
                    recursos: vec![
                        Recurso { tipo: Tipo::Libro, nombre: "AI-Powered Search (Manning)", url: Some("https://www.manning.com/books/ai-powered-search"), nota: "Híbrido, learning-to-rank, señales" },
                        Recurso { tipo: Tipo::Curso, nombre: "DeepLearning.AI, RAG", url: Some("https://www.deeplearning.ai/short-courses/"), nota: "Cada capa de un RAG, de punta a punta" },
                        Recurso { tipo: Tipo::Herramienta, nombre: "sentence-transformers", url: Some("https://www.sbert.net/"), nota: "Embeddings y rerankers listos" },
                        Recurso { tipo: Tipo::Paper, nombre: "HNSW (Malkov & Yashunin)", url: Some("https://arxiv.org/abs/1603.09320"), nota: "El índice vectorial más usado" },
                    ],
                },
                Capa {
                    codigo: "03",
                    nivel: "Investigación",
                    objetivo: "Medir bien y empujar el estado del arte.",
                    repasar: vec![
                        "Evaluación: nDCG, MRR, MAP",
                        "Benchmarks: BEIR, MTEB, TREC",
                        "Dense retrieval: DPR, ColBERT",
                        "Learning to rank",
                    ],
                    practicar: "Reproduce el resultado de un método sobre un dataset de BEIR; propón y prueba una variante.",
                    escribir: "Un informe estilo paper: método, baseline y resultados.",
                    recursos: vec![
                        Recurso { tipo: Tipo::Herramienta, nombre: "BEIR", url: Some("https://github.com/beir-cellar/beir"), nota: "Benchmark de retrieval zero-shot" },
                        Recurso { tipo: Tipo::Herramienta, nombre: "MTEB Leaderboard", url: Some("https://huggingface.co/spaces/mteb/leaderboard"), nota: "Dónde está el estado del arte" },
                        Recurso { tipo: Tipo::Paper, nombre: "ColBERT", url: Some("https://arxiv.org/abs/2004.12832"), nota: "Late interaction, idea elegante" },
                    ],
                },
            ],
        },
        // ---------------------------------------------------------------- 02
        Pilar {
            slug: "ciberseguridad",
            codigo: "02",
            nombre: "Ciberseguridad",
            lema: "Pensar como quien rompe, para saber construir.",
            que_es: "La seguridad ofensiva busca fallas antes que un atacante, siempre con autorización. Se aprende haciendo: laboratorios, CTFs y máquinas vulnerables que son tuyas o que te dieron permiso de tocar.",
            esquema: "sec",
            nota: Some("Regla transversal: solo tocas sistemas que son tuyos o que te autorizaron por escrito. El acceso no autorizado es delito. La ética no frena la carrera: es lo que te hace contratable."),
            capas: vec![
                Capa {
                    codigo: "01",
                    nivel: "Base",
                    objetivo: "Fundamentos de web, Linux y redes, atacando labs legales.",
                    repasar: vec![
                        "OWASP Top 10",
                        "HTTP, cookies, sesiones, CORS",
                        "Inyección: SQLi, XSS, CSRF",
                        "Linux y línea de comandos",
                        "Cliente-servidor y la frontera de confianza",
                    ],
                    practicar: "Completa la ruta web de PortSwigger Academy y los primeros niveles de picoCTF.",
                    escribir: "Un writeup por reto: qué falló, cómo se explota, cómo se arregla.",
                    recursos: vec![
                        Recurso { tipo: Tipo::Lab, nombre: "PortSwigger Web Security Academy", url: Some("https://portswigger.net/web-security"), nota: "Labs guiados y gratis, los mejores" },
                        Recurso { tipo: Tipo::Lab, nombre: "picoCTF", url: Some("https://picoctf.org/"), nota: "Primer CTF, desde cero" },
                        Recurso { tipo: Tipo::Lab, nombre: "OverTheWire, Bandit", url: Some("https://overthewire.org/wargames/bandit/"), nota: "Fundamentos de Linux jugando" },
                    ],
                },
                Capa {
                    codigo: "02",
                    nivel: "Sólido",
                    objetivo: "Explotación real: web avanzada, binario y reversing.",
                    repasar: vec![
                        "Explotación binaria: buffer overflow, ROP",
                        "Reversing: análisis estático y dinámico",
                        "Criptografía aplicada y sus errores comunes",
                        "Escalada de privilegios",
                    ],
                    practicar: "Rootea máquinas de HackTheBox / TryHackMe y resuelve retos de pwn en pwn.college.",
                    escribir: "Documenta cada máquina: enumeración -> foothold -> escalada.",
                    recursos: vec![
                        Recurso { tipo: Tipo::Libro, nombre: "The Web Application Hacker's Handbook", url: None, nota: "La biblia del web hacking" },
                        Recurso { tipo: Tipo::Lab, nombre: "HackTheBox", url: Some("https://www.hackthebox.com/"), nota: "Máquinas reales, de guiadas a libres" },
                        Recurso { tipo: Tipo::Lab, nombre: "pwn.college", url: Some("https://pwn.college/"), nota: "Explotación binaria, en serio y gratis" },
                    ],
                },
                Capa {
                    codigo: "03",
                    nivel: "Investigación",
                    objetivo: "Descubrir lo que nadie ha reportado.",
                    repasar: vec![
                        "Fuzzing (AFL++) y descubrimiento de bugs",
                        "MITRE ATT&CK y modelado de amenazas",
                        "Divulgación responsable y bug bounty",
                        "AI red teaming: atacar modelos y agentes",
                    ],
                    practicar: "Un reporte real en un programa de bug bounty (en alcance autorizado) o reproduce un CVE.",
                    escribir: "Un informe de vulnerabilidad claro: impacto, reproducción, mitigación.",
                    recursos: vec![
                        Recurso { tipo: Tipo::Herramienta, nombre: "HackerOne", url: Some("https://www.hackerone.com/"), nota: "Bug bounty legal y remunerado" },
                        Recurso { tipo: Tipo::Herramienta, nombre: "MITRE ATT&CK", url: Some("https://attack.mitre.org/"), nota: "El mapa de tácticas y técnicas" },
                        Recurso { tipo: Tipo::Curso, nombre: "AI Red Team Academy", url: Some("https://0x4d31.github.io/airt/"), nota: "Red teaming de LLMs, gratis" },
                        Recurso { tipo: Tipo::Herramienta, nombre: "OWASP Top 10 for LLMs", url: Some("https://genai.owasp.org/"), nota: "Riesgos de apps con LLM" },
                    ],
                },
            ],
        },
        // ---------------------------------------------------------------- 03
        Pilar {
            slug: "ia-engineering",
            codigo: "03",
            nombre: "IA Engineering",
            lema: "Construir el motor antes de usar el framework.",
            que_es: "Ingeniería de IA es llevar modelos desde el paper hasta producción: entender el transformer por dentro, construir RAG y agentes, y medirlos de verdad. Se entiende implementando de cero, no importando librerías.",
            esquema: "ia",
            nota: None,
            capas: vec![
                Capa {
                    codigo: "01",
                    nivel: "Base",
                    objetivo: "El transformer por dentro, construido a mano.",
                    repasar: vec![
                        "Del perceptrón al backpropagation",
                        "Embeddings, atención y bloques del transformer",
                        "Tokenización y muestreo (temperature, top-p)",
                        "Álgebra lineal y gradientes: la intuición",
                    ],
                    practicar: "Construye un GPT mínimo de cero y entrénalo sobre un corpus pequeño.",
                    escribir: "Explica la autoatención con tus palabras y un diagrama propio.",
                    recursos: vec![
                        Recurso { tipo: Tipo::Video, nombre: "Karpathy, Neural Networks: Zero to Hero", url: Some("https://karpathy.ai/zero-to-hero.html"), nota: "De micrograd a un GPT, a mano" },
                        Recurso { tipo: Tipo::Video, nombre: "3Blue1Brown, Neural Networks", url: Some("https://www.3blue1brown.com/topics/neural-networks"), nota: "La intuición visual" },
                        Recurso { tipo: Tipo::Curso, nombre: "fast.ai", url: Some("https://course.fast.ai/"), nota: "Práctico, de arriba hacia abajo" },
                    ],
                },
                Capa {
                    codigo: "02",
                    nivel: "Sólido",
                    objetivo: "LLMs en serio: RAG, agentes y evaluación.",
                    repasar: vec![
                        "Prompting, fine-tuning y cuándo usar cada uno",
                        "Agentes: el loop LLM -> herramienta -> observación",
                        "Evaluación de LLMs y guardarraíles",
                        "Costos, latencia y despliegue",
                    ],
                    practicar: "Un agente con herramientas + RAG, con evals automatizadas y límites de seguridad.",
                    escribir: "Un informe de evaluación: qué mides, cómo, y qué falla.",
                    recursos: vec![
                        Recurso { tipo: Tipo::Libro, nombre: "AI Engineering (Chip Huyen)", url: Some("https://www.oreilly.com/library/view/ai-engineering/9781098166298/"), nota: "El manual del oficio, 2025" },
                        Recurso { tipo: Tipo::Libro, nombre: "Designing Machine Learning Systems", url: Some("https://www.oreilly.com/library/view/designing-machine-learning/9781098107956/"), nota: "ML en producción" },
                        Recurso { tipo: Tipo::Curso, nombre: "Full Stack Deep Learning", url: Some("https://fullstackdeeplearning.com/"), nota: "Del notebook al producto" },
                    ],
                },
                Capa {
                    codigo: "03",
                    nivel: "Investigación",
                    objetivo: "Leer, reproducir y cuestionar papers.",
                    repasar: vec![
                        "Lectura de papers en 3 pasadas",
                        "Adversarial ML: ejemplos adversarios, prompt injection",
                        "Interpretabilidad mecanicista",
                        "Alineamiento y seguridad de modelos",
                    ],
                    practicar: "Reproduce un paper de ML o de seguridad de IA y publica el código y el writeup.",
                    escribir: "Un cuaderno de \"¿y si...?\": cada pregunta de investigación que se te ocurra.",
                    recursos: vec![
                        Recurso { tipo: Tipo::Herramienta, nombre: "Papers with Code", url: Some("https://paperswithcode.com/"), nota: "Papers + implementaciones" },
                        Recurso { tipo: Tipo::Paper, nombre: "arXiv cs.LG / cs.CL", url: Some("https://arxiv.org/list/cs.LG/recent"), nota: "La fuente, fresca" },
                        Recurso { tipo: Tipo::Herramienta, nombre: "Transformer Circuits", url: Some("https://transformer-circuits.pub/"), nota: "Interpretabilidad, muy visual" },
                    ],
                },
            ],
        },
        // ---------------------------------------------------------------- 04
        Pilar {
            slug: "arquitectura",
            codigo: "04",
            nombre: "Arquitectura",
            lema: "De la compuerta lógica al sistema distribuido.",
            que_es: "Arquitectura es entender cómo se sostiene un sistema: desde cómo una computadora ejecuta tu código hasta cómo miles de máquinas acuerdan un mismo dato. Es el piso firme sobre el que todo lo demás corre.",
            esquema: "arq",
            nota: None,
            capas: vec![
                Capa {
                    codigo: "01",
                    nivel: "Base",
                    objetivo: "Qué hace la máquina cuando corre tu programa.",
                    repasar: vec![
                        "Memoria, caché, pila vs. heap",
                        "Procesos, hilos y concurrencia",
                        "Cómo viaja un paquete: TCP/IP, TLS",
                        "El sistema operativo como intermediario",
                    ],
                    practicar: "Implementa algo de bajo nivel: un shell, un allocator simple o un servidor TCP.",
                    escribir: "Diagrama y explica, capa por capa, qué pasa cuando abres una URL.",
                    recursos: vec![
                        Recurso { tipo: Tipo::Libro, nombre: "Computer Systems: A Programmer's Perspective", url: Some("https://csapp.cs.cmu.edu/"), nota: "CS:APP, cómo corre tu código" },
                        Recurso { tipo: Tipo::Libro, nombre: "Operating Systems: Three Easy Pieces", url: Some("https://pages.cs.wisc.edu/~remzi/OSTEP/"), nota: "SO, gratis y claro" },
                        Recurso { tipo: Tipo::Curso, nombre: "nand2tetris", url: Some("https://www.nand2tetris.org/"), nota: "De compuertas a un computador" },
                    ],
                },
                Capa {
                    codigo: "02",
                    nivel: "Sólido",
                    objetivo: "Sistemas de datos y diseño a escala.",
                    repasar: vec![
                        "Replicación, particionado, consistencia",
                        "Modelos de datos e índices",
                        "Colas, caché y balanceo de carga",
                        "Trade-offs: CAP, latencia vs. consistencia",
                    ],
                    practicar: "Diseña y escribe un sistema con réplicas; o resuelve un system design de punta a punta.",
                    escribir: "Un documento de diseño: requisitos, decisiones y sus trade-offs.",
                    recursos: vec![
                        Recurso { tipo: Tipo::Libro, nombre: "Designing Data-Intensive Applications", url: Some("https://dataintensive.net/"), nota: "Kleppmann, el libro de sistemas" },
                        Recurso { tipo: Tipo::Herramienta, nombre: "System Design Primer", url: Some("https://github.com/donnemartin/system-design-primer"), nota: "Guía abierta, muy completa" },
                        Recurso { tipo: Tipo::Libro, nombre: "Software Architecture: The Hard Parts", url: None, nota: "Trade-offs distribuidos" },
                    ],
                },
                Capa {
                    codigo: "03",
                    nivel: "Investigación",
                    objetivo: "Los papers que definieron los sistemas modernos.",
                    repasar: vec![
                        "Consenso: Paxos y Raft",
                        "Sistemas clásicos: MapReduce, Dynamo, Spanner",
                        "Bases de datos: el \"Red Book\"",
                        "Tolerancia a fallas",
                    ],
                    practicar: "Implementa Raft (labs de MIT 6.824) o reproduce un paper de sistemas.",
                    escribir: "Un resumen crítico de un paper: qué resuelve, cómo, y qué no.",
                    recursos: vec![
                        Recurso { tipo: Tipo::Curso, nombre: "MIT 6.824, Distributed Systems", url: Some("https://pdos.csail.mit.edu/6.824/"), nota: "El curso + labs de Raft" },
                        Recurso { tipo: Tipo::Paper, nombre: "Raft (consenso entendible)", url: Some("https://raft.github.io/raft.pdf"), nota: "Consenso explicado bien" },
                        Recurso { tipo: Tipo::Libro, nombre: "Readings in Database Systems", url: Some("http://www.redbook.io/"), nota: "El Red Book, gratis" },
                    ],
                },
            ],
        },
    ]
}

/// Vocabulario transversal para repasar rápido.
pub fn conceptos() -> Vec<Concepto> {
    vec![
        Concepto {
            termino: "Prompt injection",
            cuerpo: "Hacer que un modelo obedezca instrucciones que no vienen del usuario legítimo, sino escondidas en el <strong>contenido que lee</strong> (una web, un PDF, datos). El modelo no distingue bien \"instrucción\" de \"dato\". <em>Directa</em>: la escribe el atacante. <em>Indirecta</em>: el veneno está en lo que el modelo ingiere después, la más peligrosa en agentes.",
        },
        Concepto {
            termino: "Embeddings",
            cuerpo: "Representar texto (o imágenes) como <strong>vectores</strong> en un espacio donde la cercanía es parecido de significado. Son la base de la búsqueda vectorial y del RAG: comparar significados se vuelve medir distancias.",
        },
        Concepto {
            termino: "RAG",
            cuerpo: "<em>Retrieval-Augmented Generation</em>: antes de responder, el sistema <strong>busca</strong> fragmentos relevantes y se los pasa al modelo como contexto. Así responde con información fuera de sus pesos, y abre una superficie de ataque: quien controla lo que se recupera, controla la respuesta.",
        },
        Concepto {
            termino: "Agente",
            cuerpo: "Un LLM dentro de un <strong>bucle</strong> que llama herramientas (buscar, ejecutar código, leer archivos) y actúa sobre el resultado. El salto de riesgo es enorme: ya no solo <em>dice</em> cosas, <strong>hace</strong> cosas.",
        },
        Concepto {
            termino: "CTF",
            cuerpo: "<em>Capture The Flag</em>: competencias donde resuelves retos (web, binario, cripto, forense) para encontrar una \"flag\". Es la forma estándar y <strong>legal</strong> de practicar hacking ofensivo. Para empezar: picoCTF.",
        },
        Concepto {
            termino: "Divulgación responsable",
            cuerpo: "Reportar una vulnerabilidad de forma privada a quien la puede arreglar, sin publicarla antes. En <em>bug bounty</em> una organización <strong>autoriza</strong> la búsqueda dentro de un alcance y reconoce o paga el hallazgo. Research ofensivo, legal y remunerado.",
        },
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
