//! Contenidos de cada pilar como un curso: un temario ordenado (de fundamentos a
//! investigacion) y, para cada leccion escrita, una pagina con formato academico:
//! prerrequisitos, objetivos, secciones numeradas con definiciones, formulas,
//! pseudocodigo y ejemplos resueltos, ejercicios graduados con solucion,
//! autoevaluacion y referencias.
//!
//! Formulas en LaTeX (KaTeX): en linea con \( ... \), en bloque con Bloque::F.
//! Los textos admiten HTML en linea (<em>, <strong>, <code>).

/// Un bloque de contenido dentro de un paso.
pub enum Bloque {
    P(&'static str),                                   // parrafo
    Def(&'static str, &'static str),                   // definicion: nombre, texto
    F(&'static str),                                   // formula en bloque (LaTeX)
    Code(&'static str),                                // pseudocodigo
    Lista(&'static [&'static str]),                    // pasos numerados
    Tabla(&'static [&'static str], &'static [&'static [&'static str]]),
    Ejemplo(&'static str, &'static [&'static str]),    // titulo, parrafos
    Nota(&'static str),                                // observacion al margen
    Clave(&'static str),                               // idea clave para recordar
    Visual(&'static str, &'static str),                // diagrama animado (id en app.js), titulo
    Py(&'static str),                                  // Python ejecutable en el navegador
    Reto(&'static str, &'static str, &'static str, &'static str), // enunciado, codigo inicial, pruebas, solucion
}

/// Un paso es una ventana: una idea, explicada con calma.
pub struct Paso {
    pub titulo: &'static str,
    pub bloques: &'static [Bloque],
}

/// Una seccion agrupa varios pasos.
pub struct Seccion {
    pub titulo: &'static str,
    pub pasos: &'static [Paso],
}

pub struct Ejercicio {
    pub nivel: &'static str, // "básico" | "intermedio" | "avanzado"
    pub enunciado: &'static str,
    pub solucion: &'static str,
}

pub struct Pregunta {
    pub q: &'static str,
    pub opciones: &'static [&'static str],
    pub correcta: usize,
    pub por_que: &'static str,
}

pub struct Referencia {
    pub cita: &'static str,
    pub url: Option<&'static str>,
}

pub struct Leccion {
    pub slug: &'static str,
    pub titulo: &'static str,
    pub bajada: &'static str,
    pub fuente: &'static str, // de donde sale el temario (capitulos)
    pub horas: &'static str,
    pub prerrequisitos: &'static [&'static str],
    pub objetivos: &'static [&'static str],
    pub secciones: &'static [Seccion],
    pub demo: Option<&'static str>,
    pub ejercicios: &'static [Ejercicio],
    pub quiz: &'static [Pregunta],
    pub referencias: &'static [Referencia],
}

impl Leccion {
    /// Leccion del temario que todavia no esta escrita.
    const fn pendiente(slug: &'static str, titulo: &'static str, fuente: &'static str) -> Leccion {
        Leccion {
            slug, titulo, bajada: "", fuente, horas: "", prerrequisitos: &[], objetivos: &[],
            secciones: &[], demo: None, ejercicios: &[], quiz: &[], referencias: &[],
        }
    }
    pub fn escrita(&self) -> bool {
        !self.secciones.is_empty()
    }
}

/// Temario de una capa (pilar + codigo de capa). Vacio = el pilar aun no tiene curso.
pub fn lecciones(pilar: &str, capa: &str) -> Vec<Leccion> {
    match (pilar, capa) {
        ("busqueda", "01") => vec![
            booleano_indice(),
            Leccion::pendiente("procesamiento-texto", "Procesamiento de texto y vocabulario", "IIR cap. 2–3"),
            Leccion::pendiente("construccion-compresion", "Construcción y compresión de índices", "IIR cap. 4–5"),
            Leccion::pendiente("modelo-vectorial", "Modelo vectorial y TF-IDF", "IIR cap. 6–7"),
            Leccion::pendiente("bm25", "Modelo probabilístico y BM25", "IIR cap. 11; Robertson y Zaragoza (2009)"),
            Leccion::pendiente("evaluacion", "Evaluación: colecciones de prueba, precision y recall", "IIR cap. 8"),
        ],
        ("busqueda", "02") => vec![
            Leccion::pendiente("representaciones-densas", "Representaciones densas y embeddings", "Reimers y Gurevych (2019)"),
            Leccion::pendiente("ann", "Vecinos aproximados: IVF, PQ y HNSW", "Jégou et al. (2011); Malkov y Yashunin (2018)"),
            Leccion::pendiente("hibrida", "Búsqueda híbrida y fusión de rankings", "Cormack et al. (2009)"),
            Leccion::pendiente("reranking", "Reranking con transformers", "Nogueira y Cho (2019)"),
            Leccion::pendiente("rag", "Retrieval-Augmented Generation", "Lewis et al. (2020)"),
        ],
        ("busqueda", "03") => vec![
            Leccion::pendiente("evaluacion-avanzada", "Evaluación avanzada: nDCG, MAP y significancia", "Järvelin y Kekäläinen (2002); Sakai (2014)"),
            Leccion::pendiente("benchmarks", "Benchmarks y generalización: TREC, MS MARCO, BEIR, MTEB", "Thakur et al. (2021); Muennighoff et al. (2022)"),
            Leccion::pendiente("entrenar-densos", "Entrenamiento de recuperadores densos", "Karpukhin et al. (2020); Xiong et al. (2021)"),
            Leccion::pendiente("colbert-splade", "Interacción tardía y sparse aprendido: ColBERT y SPLADE", "Khattab y Zaharia (2020); Formal et al. (2021)"),
            Leccion::pendiente("learning-to-rank", "Learning to rank", "Liu (2009); Burges (2010)"),
        ],
        _ => vec![],
    }
}

const IIR_URL: &str = "https://nlp.stanford.edu/IR-book/";


// ============================================================ 1.1
fn booleano_indice() -> Leccion {
    Leccion {
        slug: "modelo-booleano-indice-invertido",
        titulo: "Modelo booleano e índice invertido",
        bajada: "La estructura de datos sobre la que se construye toda la recuperación de información.",
        fuente: "IIR cap. 1 y 2.3–2.4",
        horas: "4 a 6 horas",
        prerrequisitos: &[
            "Listas, arreglos, tablas hash y ordenamiento.",
            "Notación asintótica (O grande).",
            "Leer Python básico: el código de esta lección se ejecuta en tu navegador.",
        ],
        objetivos: &[
            "Definir el problema de recuperación <em>ad hoc</em> y el modelo booleano.",
            "Explicar por qué la matriz término-documento no escala y cómo la reemplaza el índice invertido.",
            "Construir un índice invertido por ordenamiento, a mano y en código.",
            "Implementar la intersección de listas de postings y analizar su costo.",
            "Optimizar consultas conjuntivas usando la frecuencia de documento.",
            "Describir skip pointers e índices posicionales, y resolver consultas de frase.",
        ],
        secciones: &[
            // ---------------------------------------------------------------- 1
            Seccion {
                titulo: "El problema de la recuperación ad hoc",
                pasos: &[
                    Paso {
                        titulo: "¿Qué significa recuperar información?",
                        bloques: &[
                            Bloque::P("La <strong>recuperación de información</strong> (IR, por <em>information retrieval</em>) consiste en encontrar material, normalmente documentos de texto no estructurado, que satisface una necesidad de información, dentro de una colección grande."),
                            Bloque::P("La usas todos los días: un buscador web, la barra de búsqueda de tu correo, el buscador de archivos de tu computador o el de una biblioteca. En todos los casos hay una persona con una pregunta y una montaña de documentos donde puede estar la respuesta."),
                            Bloque::Def("Necesidad de información y consulta", "La <strong>necesidad de información</strong> es lo que la persona quiere saber. La <strong>consulta</strong> es lo que efectivamente escribe para comunicárselo al sistema. Son cosas distintas: la consulta es una traducción imperfecta de la necesidad."),
                            Bloque::P("En la tarea <strong>ad hoc</strong> la persona formula una consulta arbitraria, que el sistema no conocía de antemano, y el sistema debe devolver los documentos relevantes de una colección que no cambia entre consultas. Es la tarea clásica de IR y la que estudiaremos aquí."),
                            Bloque::Clave("IR no busca palabras: busca documentos que respondan a una necesidad. Las palabras de la consulta son solo la pista que tenemos."),
                        ],
                    },
                    Paso {
                        titulo: "Colección, documento y término",
                        bloques: &[
                            Bloque::P("Antes de construir nada necesitamos vocabulario preciso. Estas tres palabras aparecen en todo el curso."),
                            Bloque::Def("Colección y documento", "Una <strong>colección</strong> (o corpus) es un conjunto \\(C = \\{d_1, \\dots, d_N\\}\\) de \\(N\\) documentos. Un <strong>documento</strong> es la unidad que el sistema devuelve: una página web, un correo, un capítulo, un párrafo. Elegir esa unidad es una decisión de diseño."),
                            Bloque::Def("Término y vocabulario", "Un <strong>término</strong> es la unidad que se indexa, normalmente una palabra normalizada (por ejemplo, en minúsculas). El conjunto de términos distintos de la colección es el <strong>vocabulario</strong> \\(V\\), y su tamaño se escribe \\(M = |V|\\)."),
                            Bloque::P("Veámoslo con una colección de juguete. Ejecuta el código y luego cámbialo: agrega un documento y mira cómo cambian \\(N\\) y \\(M\\)."),
                            Bloque::Py(r##"coleccion = {
    1: "new home sales top forecasts",
    2: "home sales rise in july",
    3: "increase in home sales in july",
}

N = len(coleccion)
vocabulario = set()
for texto in coleccion.values():
    vocabulario.update(texto.split())

print("N =", N)
print("M =", len(vocabulario))
print(sorted(vocabulario))"##),
                            Bloque::Nota("Hay 16 palabras en total pero solo 9 términos distintos: el vocabulario crece mucho más lento que el texto. Esa observación (la ley de Heaps) vuelve en la lección 1.3."),
                        ],
                    },
                    Paso {
                        titulo: "Relevancia",
                        bloques: &[
                            Bloque::Def("Relevancia", "Un documento es <strong>relevante</strong> si la persona percibe que contiene información valiosa para su necesidad de información."),
                            Bloque::P("La definición habla de la <em>necesidad</em>, no de la consulta. Esto tiene una consecuencia importante: un documento puede contener todas las palabras de la consulta y aun así no ser relevante, y al revés."),
                            Bloque::Ejemplo("Consulta y necesidad no son lo mismo (IIR, sección 8.1)", &[
                                "Necesidad: <em>saber si beber vino tinto es más efectivo que el vino blanco para reducir el riesgo de infarto</em>.",
                                "Consulta: <em>wine red white heart attack effective</em>.",
                                "Un documento que use todas esas palabras para hablar de otra cosa no sirve. Uno que responda la pregunta con otras palabras (\"cardiopatía\", \"tinto\") sí sirve, aunque no calce con la consulta.",
                            ]),
                            Bloque::Clave("La relevancia se juzga contra la necesidad. Por eso evaluar un buscador requiere personas que juzguen documentos, como veremos en la lección 1.6."),
                        ],
                    },
                    Paso {
                        titulo: "La solución ingenua: recorrer todo",
                        bloques: &[
                            Bloque::P("La forma más simple de buscar es leer todos los documentos, uno por uno, y quedarse con los que contienen las palabras. Es lo que hace el comando <code>grep</code> de Unix."),
                            Bloque::Py(r##"coleccion = {
    1: "new home sales top forecasts",
    2: "home sales rise in july",
    3: "increase in home sales in july",
    4: "july new home sales rise",
}

def buscar_lineal(coleccion, consulta):
    terminos = consulta.lower().split()
    resultado = []
    for doc_id, texto in coleccion.items():   # recorre TODA la coleccion
        palabras = set(texto.lower().split())
        if all(t in palabras for t in terminos):
            resultado.append(doc_id)
    return resultado

print(buscar_lineal(coleccion, "home july"))
print(buscar_lineal(coleccion, "new rise"))"##),
                            Bloque::P("Funciona, y para unos pocos megabytes es razonable. Pero tiene tres problemas serios:"),
                            Bloque::Lista(&[
                                "<strong>Costo por consulta.</strong> Cada consulta lee la colección completa: el tiempo crece linealmente con su tamaño, y se paga de nuevo en cada búsqueda.",
                                "<strong>Poca flexibilidad.</strong> Operaciones como \"estas dos palabras cerca una de otra\" son incómodas de expresar y caras de ejecutar.",
                                "<strong>Sin orden.</strong> Devuelve un conjunto, no una lista ordenada de los mejores documentos primero.",
                            ]),
                            Bloque::Clave("La idea central de IR: pagar una vez por preprocesar la colección (indexarla) para que cada consulta sea barata."),
                        ],
                    },
                ],
            },
            // ---------------------------------------------------------------- 2
            Seccion {
                titulo: "Modelo booleano y matriz término-documento",
                pasos: &[
                    Paso {
                        titulo: "Consultas como expresiones lógicas",
                        bloques: &[
                            Bloque::P("En el <strong>modelo booleano</strong> la consulta es una expresión lógica: términos unidos por AND, OR y NOT. Cada documento se ve como el conjunto de términos que contiene, y la pregunta es binaria: ¿satisface la expresión o no?"),
                            Bloque::P("Si a cada término \\(t\\) le asociamos el conjunto \\(D(t)\\) de documentos que lo contienen, cada operador lógico corresponde a una operación de conjuntos:"),
                            Bloque::Tabla(&["consulta", "operación", "significado"], &[
                                &["a AND b", "\\(D(a) \\cap D(b)\\)", "documentos con ambos términos"],
                                &["a OR b", "\\(D(a) \\cup D(b)\\)", "documentos con al menos uno"],
                                &["NOT a", "\\(C \\setminus D(a)\\)", "documentos sin el término"],
                                &["a AND NOT b", "\\(D(a) \\setminus D(b)\\)", "con a pero sin b"],
                            ]),
                            Bloque::Clave("Responder una consulta booleana es hacer operaciones de conjuntos. Todo lo que sigue en la lección es sobre cómo hacerlas rápido."),
                        ],
                    },
                    Paso {
                        titulo: "La matriz de incidencia",
                        bloques: &[
                            Bloque::Def("Matriz de incidencia término-documento", "Matriz binaria \\(A \\in \\{0,1\\}^{M \\times N}\\) con \\(A_{t,d} = 1\\) si el término \\(t\\) aparece en el documento \\(d\\). Cada fila es el <strong>vector de incidencia</strong> de un término; cada columna, un documento."),
                            Bloque::P("El ejemplo clásico del libro usa seis obras de Shakespeare como documentos. Un 1 en la fila <em>Brutus</em>, columna <em>Hamlet</em>, significa que la palabra Brutus aparece en Hamlet."),
                            Bloque::Tabla(&["término", "Antony & Cleopatra", "Julius Caesar", "The Tempest", "Hamlet", "Othello", "Macbeth"], &[
                                &["Antony", "1", "1", "0", "0", "0", "1"],
                                &["Brutus", "1", "1", "0", "1", "0", "0"],
                                &["Caesar", "1", "1", "0", "1", "1", "1"],
                                &["Calpurnia", "0", "1", "0", "0", "0", "0"],
                                &["Cleopatra", "1", "0", "0", "0", "0", "0"],
                                &["mercy", "1", "0", "1", "1", "1", "1"],
                                &["worser", "1", "0", "1", "1", "1", "0"],
                            ]),
                            Bloque::Nota("Fuente: IIR, figura 1.1. Con la matriz, los conjuntos \\(D(t)\\) del paso anterior son simplemente filas de bits."),
                        ],
                    },
                    Paso {
                        titulo: "Responder una consulta bit a bit",
                        bloques: &[
                            Bloque::P("Queremos las obras que mencionan a Brutus y a César pero no a Calpurnia: <em>Brutus AND Caesar AND NOT Calpurnia</em>. Con la matriz basta tomar tres filas y operarlas bit a bit. Avanza el diagrama paso a paso:"),
                            Bloque::Visual("matriz", "Brutus AND Caesar AND NOT Calpurnia"),
                            Bloque::F("110100 \\wedge 110111 \\wedge \\lnot 010000 = 110100 \\wedge 110111 \\wedge 101111 = 100100"),
                            Bloque::P("Los computadores hacen AND de 64 bits en una sola instrucción, así que esto es muy rápido. En Python los enteros sirven de vectores de bits:"),
                            Bloque::Py(r##"obras = ["Antony and Cleopatra", "Julius Caesar", "The Tempest",
         "Hamlet", "Othello", "Macbeth"]
fila = {"brutus": "110100", "caesar": "110111", "calpurnia": "010000"}

def bits(t):
    return int(fila[t], 2)

mascara = (1 << 6) - 1          # 111111: NOT no debe inventar bits extra
r = bits("brutus") & bits("caesar") & (~bits("calpurnia") & mascara)

print(format(r, "06b"))
print([obras[i] for i, b in enumerate(format(r, "06b")) if b == "1"])"##),
                        ],
                    },
                    Paso {
                        titulo: "Por qué la matriz no escala",
                        bloques: &[
                            Bloque::P("Seis obras caben en una tabla. Una colección real no. Hagamos la cuenta con números moderados, los del libro:"),
                            Bloque::Lista(&[
                                "\\(N = 10^6\\) documentos de unas 1.000 palabras cada uno. A unos 6 bytes por palabra, son cerca de <strong>6 GB</strong> de texto.",
                                "Esos documentos tienen \\(M = 500.000\\) términos distintos.",
                                "La matriz tiene \\(M \\times N = 5 \\times 10^{11}\\) celdas: <strong>medio billón</strong> de bits, unos 62 GB, más que el texto mismo.",
                                "Pero cada documento tiene a lo más 1.000 palabras distintas, así que hay como máximo \\(10^6 \\times 1.000 = 10^9\\) unos.",
                            ]),
                            Bloque::F("\\frac{10^9}{5 \\times 10^{11}} = 0{,}2\\,\\% \\text{ de celdas con 1} \\;\\Rightarrow\\; \\text{más del } 99{,}8\\,\\% \\text{ son ceros}"),
                            Bloque::Clave("La matriz es extremadamente <strong>dispersa</strong>. Guardar los ceros es desperdicio puro: basta con guardar dónde están los unos."),
                        ],
                    },
                    Paso {
                        titulo: "Fortalezas y límites del modelo booleano",
                        bloques: &[
                            Bloque::P("El modelo booleano es preciso y predecible: la persona sabe exactamente por qué un documento aparece. Por eso se usó durante décadas en búsqueda legal y bibliográfica; servicios como Westlaw lo ofrecieron como modo principal por mucho tiempo, y quienes buscan profesionalmente todavía escriben consultas booleanas largas."),
                            Bloque::P("Pero tiene límites claros:"),
                            Bloque::Lista(&[
                                "<strong>Sin ranking.</strong> El resultado es un conjunto: todos los documentos que calzan valen lo mismo.",
                                "<strong>Todo o nada.</strong> Con AND se obtienen muy pocos resultados; con OR, demasiados. Ajustar la consulta es difícil.",
                                "<strong>Exige expertise.</strong> Escribir buenas expresiones lógicas no es natural para la mayoría.",
                            ]),
                            Bloque::Nota("Los modelos con ranking (vectorial y BM25, lecciones 1.4 y 1.5) resuelven estos límites, pero usan exactamente la misma estructura de datos que construiremos ahora."),
                        ],
                    },
                ],
            },
            // ---------------------------------------------------------------- 3
            Seccion {
                titulo: "El índice invertido",
                pasos: &[
                    Paso {
                        titulo: "La idea: guardar solo los unos",
                        bloques: &[
                            Bloque::P("Si la matriz es casi toda ceros, guardemos solo la posición de los unos. Para cada término, en vez de su fila de bits completa, guardamos la lista de documentos donde aparece. Mira la transformación:"),
                            Bloque::Visual("invertir", "De fila de bits a lista de postings"),
                            Bloque::P("Esa lista de identificadores es todo lo que necesitamos para responder consultas booleanas, y su tamaño depende del número de unos, no del tamaño de la colección."),
                        ],
                    },
                    Paso {
                        titulo: "Diccionario, df y postings",
                        bloques: &[
                            Bloque::Def("Índice invertido", "Estructura que asocia a cada término \\(t\\) del <strong>diccionario</strong> una <strong>lista de postings</strong> \\(P_t\\): los identificadores (docID) de los documentos que contienen \\(t\\), ordenados de forma creciente. Cada elemento de la lista es un <em>posting</em>."),
                            Bloque::Def("Frecuencia de documento", "\\(\\mathrm{df}_t = |P_t|\\): el número de documentos que contienen \\(t\\). Se guarda en el diccionario, junto al término."),
                            Bloque::P("Se llama <em>invertido</em> porque invierte la relación natural: un documento conoce sus términos, y el índice responde lo contrario, qué documentos tiene cada término. Así se ve una parte del índice de una colección más grande:"),
                            Bloque::Tabla(&["término", "df", "postings"], &[
                                &["Brutus", "8", "1 → 2 → 4 → 11 → 31 → 45 → 173 → 174"],
                                &["Caesar", "9", "1 → 2 → 4 → 5 → 6 → 16 → 57 → 132 → …"],
                                &["Calpurnia", "4", "2 → 31 → 54 → 101"],
                            ]),
                        ],
                    },
                    Paso {
                        titulo: "Orden y almacenamiento",
                        bloques: &[
                            Bloque::P("Dos decisiones de diseño hacen que el índice funcione bien."),
                            Bloque::P("<strong>Las listas van ordenadas por docID.</strong> Así dos listas se pueden combinar en un solo recorrido, como el paso de mezcla de mergesort. Sin orden, intersectar dos listas costaría mucho más."),
                            Bloque::P("<strong>Cada parte vive donde conviene.</strong> El diccionario es relativamente chico y se consulta en cada búsqueda, así que vive en memoria. Las listas de postings son enormes y se leen de forma secuencial, así que viven en disco."),
                            Bloque::Tabla(&["parte", "estructura típica", "por qué"], &[
                                &["diccionario", "tabla hash o árbol (B-tree, trie)", "búsqueda rápida del término; el árbol además permite prefijos (<code>hous*</code>)"],
                                &["postings en memoria", "arreglos dinámicos", "contiguos en memoria, rápidos de recorrer"],
                                &["postings en disco", "secuencias comprimidas", "se leen de corrido; comprimir ahorra espacio y tiempo de lectura"],
                            ]),
                            Bloque::Clave("Diccionario en memoria, postings ordenados en disco. Esta arquitectura se mantiene en Lucene, Elasticsearch y casi todo motor de búsqueda."),
                        ],
                    },
                ],
            },
            // ---------------------------------------------------------------- 4
            Seccion {
                titulo: "Construcción del índice",
                pasos: &[
                    Paso {
                        titulo: "Visión general",
                        bloques: &[
                            Bloque::P("El método más simple para construir el índice es por <strong>ordenamiento</strong>. Tiene seis pasos:"),
                            Bloque::Lista(&[
                                "Recolectar los documentos y asignar a cada uno un docID creciente.",
                                "<strong>Tokenizar</strong> el texto de cada documento: separarlo en unidades.",
                                "Aplicar preprocesamiento lingüístico (minúsculas, normalización) para obtener términos.",
                                "Emitir un par <strong>(término, docID)</strong> por cada aparición.",
                                "<strong>Ordenar</strong> los pares por término y, a igualdad de término, por docID.",
                                "Fusionar los pares repetidos y agrupar por término: cada grupo es una lista de postings, y su largo es el df.",
                            ]),
                            Bloque::Nota("Los pasos 2 y 3 tienen bastantes sutilezas (¿qué hacemos con <em>i'</em>, <em>U.S.A.</em> o <em>e-mail</em>?). Son el tema de la lección 1.2; aquí usamos una versión simple."),
                        ],
                    },
                    Paso {
                        titulo: "Ejemplo trabajado",
                        bloques: &[
                            Bloque::P("Construyamos el índice de dos documentos, el ejemplo de la figura 1.4 del libro:"),
                            Bloque::Ejemplo("La colección", &[
                                "<em>Doc 1</em>: I did enact Julius Caesar: I was killed i' the Capitol; Brutus killed me.",
                                "<em>Doc 2</em>: So let it be with Caesar. The noble Brutus hath told you Caesar was ambitious:",
                            ]),
                            Bloque::P("Avanza el diagrama: primero los pares en orden de aparición, después ordenados y por último fusionados en el índice."),
                            Bloque::Visual("construccion", "Tokenizar, ordenar y fusionar"),
                            Bloque::P("Fíjate en <em>killed</em>: aparece dos veces en el documento 1 pero su df es 1, porque al fusionar se eliminan los pares repetidos. Y <em>caesar</em> tiene df 2 aunque aparece tres veces en total."),
                        ],
                    },
                    Paso {
                        titulo: "Implementación",
                        bloques: &[
                            Bloque::Code("construir_indice(docs):\n    pares ← []\n    para cada (docID, texto) en docs:\n        para cada t en preprocesar(tokenizar(texto)):\n            pares.agregar((t, docID))\n    ordenar(pares)                      # por término, luego docID\n    índice ← diccionario vacío\n    para cada (t, docID) en pares:\n        si índice[t] vacío o último(índice[t]) ≠ docID:\n            índice[t].agregar(docID)\n    devolver índice"),
                            Bloque::P("El mismo algoritmo en Python. Ejecútalo y prueba a agregar un tercer documento:"),
                            Bloque::Py(r##"import re
from collections import defaultdict

docs = {
    1: "I did enact Julius Caesar: I was killed i' the Capitol; Brutus killed me.",
    2: "So let it be with Caesar. The noble Brutus hath told you Caesar was ambitious:",
}

def tokenizar(texto):
    return re.findall(r"[a-z']+", texto.lower())

pares = [(t, d) for d, texto in docs.items() for t in tokenizar(texto)]
print(len(pares), "pares (termino, docID)")

pares.sort()                          # paso 5: ordenar
indice = defaultdict(list)
for t, d in pares:                    # paso 6: fusionar
    if not indice[t] or indice[t][-1] != d:
        indice[t].append(d)

print(len(indice), "terminos en el diccionario")
for t in ["brutus", "caesar", "capitol", "killed"]:
    print(f"{t:8} df={len(indice[t])}  {indice[t]}")"##),
                            Bloque::P("El paso dominante es el ordenamiento. Con \\(T\\) pares (uno por cada aparición de cada término):"),
                            Bloque::F("\\text{costo} = O(T \\log T)"),
                        ],
                    },
                    Paso {
                        titulo: "Cuando no cabe en memoria",
                        bloques: &[
                            Bloque::P("Para colecciones grandes, los \\(T\\) pares no caben en memoria y no se pueden ordenar de una vez. Hay dos algoritmos clásicos para eso:"),
                            Bloque::Lista(&[
                                "<strong>BSBI</strong> (<em>blocked sort-based indexing</em>): divide la colección en bloques, ordena los pares de cada bloque en memoria, los escribe a disco y al final fusiona todos los bloques.",
                                "<strong>SPIMI</strong> (<em>single-pass in-memory indexing</em>): construye un diccionario por bloque agregando postings directamente, sin ordenar pares globalmente, y fusiona al final.",
                            ]),
                            Bloque::Nota("Ambos se estudian en detalle, junto con la compresión de las listas, en la lección 1.3."),
                        ],
                    },
                ],
            },
            // ---------------------------------------------------------------- 5
            Seccion {
                titulo: "Intersección de listas de postings",
                pasos: &[
                    Paso {
                        titulo: "La idea de los dos punteros",
                        bloques: &[
                            Bloque::P("La consulta más común es una conjunción: <em>Brutus AND Calpurnia</em>. Hay que encontrar los docID que están en ambas listas. Como las listas están ordenadas, basta recorrerlas una vez con dos punteros, uno por lista:"),
                            Bloque::Lista(&[
                                "Si ambos punteros apuntan al mismo docID, ese documento va al resultado y avanzan los dos.",
                                "Si no, el menor de los dos no puede estar en la otra lista (todo lo que queda allá es mayor), así que avanza solo ese.",
                                "Cuando una lista se acaba, terminamos.",
                            ]),
                            Bloque::Code("intersectar(p1, p2):\n    respuesta ← []\n    mientras p1 ≠ nulo y p2 ≠ nulo:\n        si docID(p1) = docID(p2):\n            respuesta.agregar(docID(p1))\n            p1 ← siguiente(p1);  p2 ← siguiente(p2)\n        si no, si docID(p1) < docID(p2):\n            p1 ← siguiente(p1)\n        si no:\n            p2 ← siguiente(p2)\n    devolver respuesta"),
                        ],
                    },
                    Paso {
                        titulo: "Traza paso a paso",
                        bloques: &[
                            Bloque::P("Ejecutemos el algoritmo con \\(P_{\\text{Brutus}} = [1, 2, 4, 11, 31, 45, 173, 174]\\) y \\(P_{\\text{Calpurnia}} = [2, 31, 54, 101]\\). Avanza una comparación a la vez:"),
                            Bloque::Visual("interseccion", "Brutus AND Calpurnia"),
                            Bloque::P("Resultado: \\([2, 31]\\), con 8 comparaciones. Nota que nunca miramos 174: la segunda lista se acabó antes."),
                        ],
                    },
                    Paso {
                        titulo: "Por qué cuesta O(x + y)",
                        bloques: &[
                            Bloque::P("Sean \\(x = |P_1|\\) e \\(y = |P_2|\\). En cada iteración del ciclo se hace una comparación y avanza <strong>al menos un</strong> puntero. Cada puntero puede avanzar a lo más el largo de su lista. Por lo tanto el número de iteraciones es como máximo \\(x + y\\):"),
                            Bloque::F("\\text{comparaciones} \\le x + y \\quad\\Rightarrow\\quad \\text{costo} = O(x + y)"),
                            Bloque::P("Compara con la alternativa ingenua, buscar cada elemento de una lista en la otra recorriéndola completa: \\(O(x \\cdot y)\\). Con listas de un millón de postings, la diferencia es entre dos millones de operaciones y un billón."),
                            Bloque::Clave("El orden por docID es lo que convierte una intersección cuadrática en lineal."),
                        ],
                    },
                    Paso {
                        titulo: "Práctica: implementa la intersección",
                        bloques: &[
                            Bloque::Reto(
                                "Completa <code>intersectar(p1, p2)</code> con dos punteros, sin usar <code>set</code>. Debe devolver la lista ordenada de docID comunes. Pulsa <em>Comprobar</em> para correr las pruebas.",
                                r##"def intersectar(p1, p2):
    respuesta = []
    i, j = 0, 0
    # tu codigo aqui
    return respuesta"##,
                                r##"casos = [
    ([1, 2, 4, 11, 31, 45, 173, 174], [2, 31, 54, 101], [2, 31]),
    ([2, 4, 8, 16, 32, 64, 128], [1, 2, 3, 5, 8, 13, 21, 34], [2, 8]),
    ([1, 3, 5], [2, 4, 6], []),
    ([], [1, 2, 3], []),
    ([7], [7], [7]),
]
for a, b, esperado in casos:
    r = intersectar(a, b)
    assert r == esperado, f"intersectar({a}, {b}) devolvio {r}; se esperaba {esperado}"
    print("✓", a, "∩", b, "=", r)
print("Todas las pruebas pasaron.")"##,
                                r##"def intersectar(p1, p2):
    respuesta = []
    i, j = 0, 0
    while i < len(p1) and j < len(p2):
        if p1[i] == p2[j]:
            respuesta.append(p1[i])
            i += 1
            j += 1
        elif p1[i] < p2[j]:
            i += 1
        else:
            j += 1
    return respuesta"##,
                            ),
                        ],
                    },
                    Paso {
                        titulo: "Optimizar consultas de varios términos",
                        bloques: &[
                            Bloque::P("Para \\(t_1 \\text{ AND } t_2 \\text{ AND } \\dots \\text{ AND } t_k\\) intersectamos de a dos. ¿En qué orden? El resultado intermedio nunca es más largo que la lista más corta que ya procesamos. Si empezamos por los términos más raros, todo lo que sigue es más barato."),
                            Bloque::Ejemplo("Orden por df", &[
                                "Consulta: <em>Brutus AND Caesar AND Calpurnia</em>, con df 8, 9 y 4.",
                                "Conviene <em>(Calpurnia AND Brutus) AND Caesar</em>: la primera intersección deja a lo más 4 documentos, y la segunda compara contra esa lista mínima.",
                            ]),
                            Bloque::Code("intersectar_varios(términos):\n    términos ← ordenar por df creciente\n    resultado ← postings(términos[1])\n    para cada t en términos[2..]:\n        si resultado vacío: terminar\n        resultado ← intersectar(resultado, postings(t))\n    devolver resultado"),
                            Bloque::P("Para expresiones con OR, como <em>(a OR b) AND (c OR d)</em>, se estima el tamaño de cada disyunción con la suma de los df de sus términos, que es una cota superior, y se procesa primero la más chica."),
                            Bloque::Clave("Empieza por la lista más corta: es la regla de optimización más simple y más efectiva."),
                        ],
                    },
                ],
            },
            // ---------------------------------------------------------------- 6
            Seccion {
                titulo: "Skip pointers",
                pasos: &[
                    Paso {
                        titulo: "La idea: saltar lo que no puede coincidir",
                        bloques: &[
                            Bloque::P("¿Se puede intersectar en menos de \\(O(x+y)\\)? Si una lista es mucho más corta que la otra, recorrer entera la larga es desperdicio. Un <strong>skip pointer</strong> es un atajo dentro de la lista que permite saltar varios postings de una vez."),
                            Bloque::P("Durante la intersección, si el destino del atajo sigue siendo menor o igual que el docID que buscamos en la otra lista, saltar es seguro: nada de lo que saltamos podía coincidir. Mira el ejemplo de la figura 2.9 del libro (los atajos se marcan con ↷):"),
                            Bloque::Visual("saltos", "Intersección con skip pointers"),
                        ],
                    },
                    Paso {
                        titulo: "El algoritmo",
                        bloques: &[
                            Bloque::P("Solo cambia el caso en que los docID no coinciden: antes de avanzar de a uno, se intenta saltar."),
                            Bloque::Code("intersectar_con_saltos(p1, p2):\n    respuesta ← []\n    mientras p1 ≠ nulo y p2 ≠ nulo:\n        si docID(p1) = docID(p2):\n            respuesta.agregar(docID(p1))\n            p1 ← siguiente(p1);  p2 ← siguiente(p2)\n        si no, si docID(p1) < docID(p2):\n            si tiene_salto(p1) y docID(salto(p1)) ≤ docID(p2):\n                mientras tiene_salto(p1) y docID(salto(p1)) ≤ docID(p2):\n                    p1 ← salto(p1)\n            si no:\n                p1 ← siguiente(p1)\n        si no:\n            (lo mismo con p2)\n    devolver respuesta"),
                        ],
                    },
                    Paso {
                        titulo: "¿Dónde poner los saltos?",
                        bloques: &[
                            Bloque::P("Hay un compromiso. Muchos saltos cortos se pueden usar seguido, pero cada uno ahorra poco y hay que comparar contra ellos. Pocos saltos largos ahorran mucho cuando se usan, pero se usan menos."),
                            Bloque::P("Una heurística simple que funciona bien en la práctica es poner saltos equiespaciados, cada \\(\\sqrt{L}\\) postings, en una lista de largo \\(L\\):"),
                            Bloque::F("L = 10.000 \\;\\Rightarrow\\; \\sqrt{L} = 100 \\text{ saltos, cada } 100 \\text{ postings}"),
                            Bloque::Nota("Los saltos solo ayudan en intersecciones (AND), no en uniones (OR). Y su beneficio bajó con el hardware moderno: leer una lista comprimida de corrido es tan rápido que el costo de las comparaciones extra pesa más (IIR, sección 2.3)."),
                        ],
                    },
                ],
            },
            // ---------------------------------------------------------------- 7
            Seccion {
                titulo: "Consultas de frase e índices posicionales",
                pasos: &[
                    Paso {
                        titulo: "El problema de las frases",
                        bloques: &[
                            Bloque::P("La consulta <em>\"stanford university\"</em>, entre comillas, pide las dos palabras <strong>juntas y en ese orden</strong>. Un índice con solo docID no basta: sabe que ambos términos están en el documento, pero no dónde."),
                            Bloque::P("Una primera solución es el <strong>índice de bipalabras</strong> (<em>biword index</em>): indexar cada par de palabras consecutivas como un término. <em>\"Friends, Romans, countrymen\"</em> genera <em>friends romans</em> y <em>romans countrymen</em>."),
                            Bloque::Ejemplo("Falsos positivos con bipalabras", &[
                                "La frase <em>stanford university palo alto</em> se aproxima como <em>stanford university AND university palo AND palo alto</em>.",
                                "Un documento puede contener los tres pares en lugares distintos sin contener la frase. Además el diccionario crece mucho: hay muchísimos más pares que palabras.",
                            ]),
                        ],
                    },
                    Paso {
                        titulo: "El índice posicional",
                        bloques: &[
                            Bloque::Def("Índice posicional", "Para cada término y cada documento de su lista, guarda también las <strong>posiciones</strong> donde aparece: \\(t \\to \\langle d_1 : p_1, p_2, \\dots \\rangle, \\langle d_2 : \\dots \\rangle\\)."),
                            Bloque::P("Para resolver <em>\"to be\"</em>: primero se intersecta por documento, como siempre. Luego, dentro de cada documento común, se busca una posición \\(p\\) de <em>to</em> tal que \\(p + 1\\) sea posición de <em>be</em>."),
                            Bloque::Visual("frase", "Buscar \"to be\" con posiciones"),
                            Bloque::Tabla(&["término", "postings con posiciones"], &[
                                &["to", "1: ⟨1, 5⟩ · 2: ⟨3⟩"],
                                &["be", "1: ⟨2, 6⟩ · 2: ⟨7⟩"],
                                &["not", "1: ⟨4⟩ · 2: ⟨4⟩"],
                            ]),
                            Bloque::P("La misma idea resuelve consultas de <strong>proximidad</strong>, como <em>a /k b</em> (\"a lo más \\(k\\) palabras de distancia\"): se cambia \\(p + 1\\) por \\(|p_a - p_b| \\le k\\)."),
                        ],
                    },
                    Paso {
                        titulo: "Práctica: consulta de frase",
                        bloques: &[
                            Bloque::Reto(
                                "Completa <code>frase(indice, t1, t2)</code>: devuelve, ordenados, los docID donde <code>t2</code> aparece justo después de <code>t1</code>. El índice es un diccionario término → {docID: [posiciones]}.",
                                r##"indice = {
    "to":  {1: [1, 5], 2: [3]},
    "be":  {1: [2, 6], 2: [7]},
    "or":  {1: [3]},
    "not": {1: [4], 2: [4]},
}

def frase(indice, t1, t2):
    resultado = []
    # 1. documentos que contienen ambos terminos
    # 2. en cada uno, alguna posicion p de t1 con p + 1 en t2
    return resultado"##,
                                r##"indice = {
    "to":  {1: [1, 5], 2: [3]},
    "be":  {1: [2, 6], 2: [7]},
    "or":  {1: [3]},
    "not": {1: [4], 2: [4]},
}
casos = [
    (("to", "be"), [1]),
    (("not", "to"), [1]),
    (("to", "not"), [2]),
    (("be", "or"), [1]),
    (("or", "to"), []),
    (("to", "xyz"), []),
]
for (a, b), esperado in casos:
    r = frase(indice, a, b)
    assert r == esperado, f'frase "{a} {b}" devolvio {r}; se esperaba {esperado}'
    print("✓", f'"{a} {b}"', "→", r)
print("Todas las pruebas pasaron.")"##,
                                r##"def frase(indice, t1, t2):
    resultado = []
    a, b = indice.get(t1, {}), indice.get(t2, {})
    for d in sorted(set(a) & set(b)):
        pos2 = set(b[d])
        if any(p + 1 in pos2 for p in a[d]):
            resultado.append(d)
    return resultado"##,
                            ),
                        ],
                    },
                    Paso {
                        titulo: "Costo y alternativas",
                        bloques: &[
                            Bloque::P("Las posiciones no son gratis. Un índice posicional ocupa típicamente entre <strong>2 y 4 veces</strong> lo que uno sin posiciones, y en total entre un 35 % y un 50 % del tamaño del texto original (IIR, sección 2.4.2). Las palabras frecuentes, como <em>the</em>, tienen listas de posiciones enormes."),
                            Bloque::P("Por eso los sistemas reales combinan ideas: indexan como bipalabras las frases más consultadas (<em>Michael Jackson</em>) y usan el índice posicional para el resto."),
                            Bloque::Clave("Índice posicional = postings + posiciones. Cuesta espacio, pero habilita frases y proximidad, y es el estándar en motores como Lucene."),
                        ],
                    },
                ],
            },
        ],
        demo: Some("indice"),
        ejercicios: &[
            Ejercicio { nivel: "básico", enunciado: "Construye a mano el índice invertido (con df) de: d1 = \"new home sales top forecasts\", d2 = \"home sales rise in july\", d3 = \"increase in home sales in july\", d4 = \"july new home sales rise\".", solucion: "home → 1,2,3,4 (df 4); sales → 1,2,3,4 (4); july → 2,3,4 (3); new → 1,4 (2); rise → 2,4 (2); in → 2,3 (2); top → 1; forecasts → 1; increase → 3 (df 1 cada uno)." },
            Ejercicio { nivel: "básico", enunciado: "Intersecta [2, 4, 8, 16, 32, 64, 128] con [1, 2, 3, 5, 8, 13, 21, 34]. ¿Cuántas comparaciones hace el algoritmo?", solucion: "Resultado [2, 8]. Cada comparación avanza al menos un puntero; el algoritmo se detiene cuando la segunda lista se agota en 34, después de 11 comparaciones." },
            Ejercicio { nivel: "intermedio", enunciado: "Para (tangerine OR trees) AND (marmalade OR skies) AND (kaleidoscope OR eyes), con df: eyes 213.312; kaleidoscope 87.009; marmalade 107.913; skies 271.658; tangerine 46.653; trees 316.812, ¿en qué orden procesarías las conjunciones?", solucion: "Estimando cada OR por la suma de df: (kaleidoscope OR eyes) = 300.321; (tangerine OR trees) = 363.465; (marmalade OR skies) = 379.571. Orden: kaleidoscope/eyes, luego tangerine/trees, luego marmalade/skies." },
            Ejercicio { nivel: "intermedio", enunciado: "Escribe el algoritmo para x AND NOT y en tiempo O(|Px| + |Py|). ¿Por qué x OR NOT y no se puede responder en ese tiempo?", solucion: "Se recorren ambas listas; un docID de Px se agrega si no aparece en Py (si docID(p1) < docID(p2), agregar y avanzar p1; si son iguales, avanzar ambos sin agregar; si no, avanzar p2). x OR NOT y incluye casi toda la colección: el resultado puede ser de tamaño O(N), independiente de las listas." },
            Ejercicio { nivel: "avanzado", enunciado: "Implementa en Python un índice invertido y la intersección con skip pointers (√L saltos). Mide el tiempo de 1.000 consultas AND sobre un corpus de al menos 100.000 documentos, con y sin saltos.", solucion: "Abierto. Reporta tiempos, número de comparaciones y discute en qué consultas ayudan los saltos (listas de largos muy distintos) y en cuáles no." },
        ],
        quiz: &[
            Pregunta { q: "¿Por qué la matriz término-documento no se usa en la práctica?", opciones: &["Porque no permite consultas AND", "Porque es extremadamente dispersa y ocupa demasiado", "Porque no tiene orden", "Porque no admite términos nuevos"], correcta: 1, por_que: "Con un millón de documentos y medio millón de términos, más del 99,8 % de sus celdas son ceros." },
            Pregunta { q: "Intersectas dos listas ordenadas de largo x e y con el algoritmo de dos punteros. ¿Cuál es el costo?", opciones: &["O(x · y)", "O(log x + log y)", "O(x + y)", "O(min(x, y))"], correcta: 2, por_que: "Cada comparación avanza al menos un puntero, y cada lista se recorre a lo más una vez." },
            Pregunta { q: "En una consulta conjuntiva de varios términos, ¿por cuál conviene empezar?", opciones: &["El de mayor df", "El de menor df", "El primero de la consulta", "Da lo mismo"], correcta: 1, por_que: "El resultado intermedio no supera la lista más corta, así que las intersecciones siguientes son más baratas." },
            Pregunta { q: "¿Qué permite un índice posicional que uno normal no?", opciones: &["Consultas OR", "Consultas de frase y de proximidad", "Calcular df", "Comprimir las listas"], correcta: 1, por_que: "Guarda las posiciones de cada término, así se puede verificar que sean consecutivas o cercanas." },
        ],
        referencias: &[
            Referencia { cita: "Manning, C. D., Raghavan, P. y Schütze, H. (2008). <em>Introduction to Information Retrieval</em>. Cambridge University Press. Caps. 1 y 2.", url: Some(IIR_URL) },
            Referencia { cita: "Zobel, J. y Moffat, A. (2006). Inverted files for text search engines. <em>ACM Computing Surveys</em>, 38(2).", url: Some("https://doi.org/10.1145/1132956.1132959") },
            Referencia { cita: "Büttcher, S., Clarke, C. L. A. y Cormack, G. V. (2010). <em>Information Retrieval: Implementing and Evaluating Search Engines</em>. MIT Press. Cap. 2.", url: None },
            Referencia { cita: "Stanford CS276: Information Retrieval and Web Search. Clases 1 y 2.", url: Some("https://web.stanford.edu/class/cs276/") },
        ],
    }
}
