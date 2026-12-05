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
            procesamiento_texto(),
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

// ============================================================ 1.2
fn procesamiento_texto() -> Leccion {
    Leccion {
        slug: "procesamiento-texto",
        titulo: "Procesamiento de texto y vocabulario",
        bajada: "Cómo pasar de texto crudo a términos, y cómo buscar cuando la consulta no calza exacto.",
        fuente: "IIR cap. 2.1–2.2 y 3",
        horas: "5 a 7 horas",
        prerrequisitos: &[
            "Lección 1.1: índice invertido y listas de postings.",
            "Expresiones regulares básicas.",
            "Programación dinámica (para la distancia de edición).",
        ],
        objetivos: &[
            "Distinguir token, tipo y término, y describir la tubería de preprocesamiento.",
            "Identificar los problemas de la tokenización y escribir un tokenizador con expresiones regulares.",
            "Aplicar normalización, stop words, stemming y lematización, y explicar su efecto en precision y recall.",
            "Resolver consultas con comodines con índices permuterm y de k-gramas.",
            "Calcular la distancia de edición con programación dinámica y usarla para corregir ortografía.",
            "Generar candidatos de corrección con k-gramas, Jaccard y Soundex.",
        ],
        secciones: &[
            // ---------------------------------------------------------------- 1
            Seccion {
                titulo: "Del documento al término",
                pasos: &[
                    Paso {
                        titulo: "La tubería de preprocesamiento",
                        bloques: &[
                            Bloque::P("En la lección 1.1 dimos por hecho que sabíamos cuáles eran los términos de cada documento. Esta lección abre esa caja: ¿cómo se pasa de una secuencia de caracteres a la lista de términos que va al índice?"),
                            Bloque::P("La respuesta es una <strong>tubería</strong> de pasos, cada uno con decisiones de diseño. Mira cómo cambia una oración al pasar por ella:"),
                            Bloque::Visual("tuberia", "De texto crudo a términos"),
                            Bloque::Clave("La misma tubería se aplica a los documentos <strong>y</strong> a las consultas. Si no, \"Ministros\" en la consulta nunca encontraría \"ministr\" en el índice."),
                        ],
                    },
                    Paso {
                        titulo: "Unidad de documento y codificación",
                        bloques: &[
                            Bloque::P("Antes de tokenizar hay dos decisiones que se suelen pasar por alto."),
                            Bloque::P("<strong>La codificación.</strong> Los bytes del archivo deben convertirse en caracteres: UTF-8, Latin-1, etc. Además el formato puede ser HTML, PDF o Word, y hay que extraer el texto y descartar el marcado. Un error aquí corrompe todo lo que sigue (\"canciÃ³n\" en vez de \"canción\")."),
                            Bloque::P("<strong>La unidad de documento.</strong> ¿Indexamos un libro entero, cada capítulo o cada párrafo? Un correo con adjuntos, ¿es un documento o varios?"),
                            Bloque::Tabla(&["unidad", "ventaja", "riesgo"], &[
                                &["grande (libro)", "pocas unidades, contexto completo", "una consulta \"chinese toys\" calza con un libro que dice <em>chinese</em> en la página 1 y <em>toys</em> en la 300: baja la <strong>precision</strong>"],
                                &["chica (oración)", "las coincidencias son muy específicas", "la información relevante queda repartida en varias unidades: baja el <strong>recall</strong>"],
                            ]),
                            Bloque::Nota("Esta tensión vuelve con fuerza en RAG (lección 2.5), donde elegir el tamaño de los <em>chunks</em> es una de las decisiones más importantes."),
                        ],
                    },
                    Paso {
                        titulo: "Token, tipo y término",
                        bloques: &[
                            Bloque::Def("Token", "Una instancia de una secuencia de caracteres en un documento, agrupada como unidad semántica útil. Cada aparición cuenta."),
                            Bloque::Def("Tipo", "La clase de todos los tokens con la misma secuencia de caracteres. Es la versión \"sin repetidos\"."),
                            Bloque::Def("Término", "Un tipo, posiblemente normalizado, que se incluye en el diccionario del índice."),
                            Bloque::Ejemplo("<em>to sleep perchance to dream</em> (IIR, sección 2.2)", &[
                                "Tokens: <em>to, sleep, perchance, to, dream</em> → 5.",
                                "Tipos: <em>to</em> aparece dos veces → 4.",
                                "Términos: si <em>to</em> es una stop word y se descarta → 3.",
                            ]),
                            Bloque::Py(r##"texto = "to sleep perchance to dream"
stop = {"to"}

tokens = texto.split()
tipos = set(tokens)
terminos = tipos - stop

print(len(tokens), "tokens:", tokens)
print(len(tipos), "tipos:", sorted(tipos))
print(len(terminos), "terminos:", sorted(terminos))"##),
                        ],
                    },
                ],
            },
            // ---------------------------------------------------------------- 2
            Seccion {
                titulo: "Tokenización",
                pasos: &[
                    Paso {
                        titulo: "Separar por espacios no basta",
                        bloques: &[
                            Bloque::P("La idea obvia es cortar en los espacios y botar la puntuación. Funciona para \"Friends, Romans, Countrymen, lend me your ears\", pero falla en muchos casos reales. Para cada uno hay que decidir:"),
                            Bloque::Tabla(&["texto", "opciones", "problema"], &[
                                &["O'Neill", "<code>o'neill</code>, <code>oneill</code>, <code>o</code> + <code>neill</code>", "la consulta debe tokenizarse igual"],
                                &["aren't", "<code>aren't</code>, <code>arent</code>, <code>are</code> + <code>n't</code>", "¿se busca por <em>are</em>?"],
                                &["Hewlett-Packard", "una palabra o dos", "<em>co-education</em> sí es una; <em>San Francisco-Los Angeles</em> no"],
                                &["San Francisco", "dos tokens", "separado por espacio, pero es un solo nombre"],
                                &["3/20/91, 192.168.0.1, C++", "mantener como unidad", "la puntuación es parte del token"],
                            ]),
                            Bloque::P("No existe una respuesta correcta universal: depende del idioma, del dominio (un buscador de código necesita <code>C++</code> y <code>C#</code>) y de lo que la gente escribe en sus consultas."),
                        ],
                    },
                    Paso {
                        titulo: "La regla de oro: consistencia",
                        bloques: &[
                            Bloque::P("Sea cual sea la decisión, debe ser la misma al indexar y al consultar. Si el índice guarda <code>hewlett-packard</code> como un token y la consulta se corta en <code>hewlett</code> y <code>packard</code>, la búsqueda falla aunque el documento esté ahí."),
                            Bloque::P("Una técnica común para los guiones es <strong>indexar varias formas</strong>: guardar <code>hewlett-packard</code>, <code>hewlettpackard</code> y también <code>hewlett</code> y <code>packard</code> como frase. Así cualquier forma de la consulta encuentra el documento."),
                            Bloque::Clave("El tokenizador es parte del contrato entre índice y consulta. Cambiarlo obliga a reindexar."),
                        ],
                    },
                    Paso {
                        titulo: "Idiomas sin espacios y palabras compuestas",
                        bloques: &[
                            Bloque::P("En chino y japonés no hay espacios entre palabras. Hay dos enfoques: <strong>segmentar</strong> el texto con un diccionario o un modelo estadístico, o renunciar a las palabras e indexar <strong>k-gramas de caracteres</strong> (secuencias cortas de caracteres consecutivos)."),
                            Bloque::P("En alemán, holandés o sueco las palabras compuestas se escriben juntas: <em>Computerlinguistik</em> (lingüística computacional) o <em>Lebensversicherungsgesellschaftsangestellter</em> (empleado de una compañía de seguros de vida). Para que la consulta <em>Versicherung</em> encuentre esos documentos se usa un <strong>separador de compuestos</strong> (<em>compound splitter</em>)."),
                            Bloque::Nota("El español es relativamente amable con la tokenización, pero tiene otros desafíos: tildes, eñes y una morfología verbal rica (amo, amas, amamos, amaríamos…), que veremos en stemming."),
                        ],
                    },
                    Paso {
                        titulo: "Práctica: un tokenizador con expresiones regulares",
                        bloques: &[
                            Bloque::Reto(
                                "Escribe <code>tokenizar(texto)</code>: pasa a minúsculas y devuelve las secuencias de letras y dígitos (incluidas tildes y ñ). Una palabra puede tener <code>-</code>, <code>'</code> o <code>.</code> <strong>en el medio</strong> (<em>hewlett-packard's</em>, <em>192.168.0.1</em>), pero no al principio ni al final. Pista: <code>re.findall</code> con un grupo <code>(?:...)*</code>.",
                                r##"import re

def tokenizar(texto):
    # tu codigo aqui
    return texto.lower().split()"##,
                                r##"casos = [
    ("Hewlett-Packard's new server, v2.0!", ["hewlett-packard's", "new", "server", "v2.0"]),
    ("O'Neill vive en San Francisco.", ["o'neill", "vive", "en", "san", "francisco"]),
    ("IP 192.168.0.1 y precio 3.5", ["ip", "192.168.0.1", "y", "precio", "3.5"]),
    ("¿Qué pasó, Peña?", ["qué", "pasó", "peña"]),
    ("--hola--", ["hola"]),
]
for texto, esperado in casos:
    r = tokenizar(texto)
    assert r == esperado, f"tokenizar({texto!r}) devolvio {r}; se esperaba {esperado}"
    print("✓", repr(texto), "→", r)
print("Todas las pruebas pasaron.")"##,
                                r##"import re

PALABRA = r"[a-z0-9áéíóúüñ]+(?:[-'.][a-z0-9áéíóúüñ]+)*"

def tokenizar(texto):
    return re.findall(PALABRA, texto.lower())"##,
                            ),
                        ],
                    },
                ],
            },
            // ---------------------------------------------------------------- 3
            Seccion {
                titulo: "Normalización",
                pasos: &[
                    Paso {
                        titulo: "Clases de equivalencia",
                        bloques: &[
                            Bloque::P("Un usuario que busca <em>USA</em> quiere también los documentos que dicen <em>U.S.A.</em> La <strong>normalización</strong> hace que secuencias de caracteres superficialmente distintas cuenten como el mismo término."),
                            Bloque::Def("Clase de equivalencia", "Conjunto de tokens que se mapean a un mismo término, normalmente con reglas implícitas como borrar puntos o guiones: <em>U.S.A.</em> y <em>USA</em> → <code>usa</code>; <em>anti-discriminatory</em> y <em>antidiscriminatory</em> → <code>antidiscriminatory</code>."),
                            Bloque::P("La ventaja de las reglas que borran caracteres es que no hace falta listar las equivalencias: se aplican igual a documentos y consultas y las clases se forman solas."),
                            Bloque::Clave("Normalizar aumenta el <strong>recall</strong> (encontramos más variantes), pero cada regla puede juntar cosas que no son iguales y bajar la <strong>precision</strong>."),
                        ],
                    },
                    Paso {
                        titulo: "Mayúsculas y tildes",
                        bloques: &[
                            Bloque::P("<strong>Pasar todo a minúsculas</strong> (<em>case folding</em>) es la normalización más común, porque la gente rara vez usa mayúsculas al consultar. Pero tiene costos: <em>C.A.T.</em> (una empresa) se vuelve <em>cat</em>, y <em>Bush</em> o <em>Black</em> como apellidos se confunden con palabras comunes."),
                            Bloque::P("Una alternativa es el <strong>truecasing</strong>: un modelo decide cuándo una mayúscula es significativa (un nombre propio) y cuándo es solo inicio de oración."),
                            Bloque::P("<strong>Quitar tildes</strong> tiene el mismo dilema, y en español es especialmente visible. La gente suele escribir consultas sin tildes, pero hay pares donde la tilde cambia el significado:"),
                            Bloque::Tabla(&["con tilde", "sin tilde", "¿colisión?"], &[
                                &["peña (roca)", "pena (tristeza)", "sí: la ñ es otra letra"],
                                &["papá", "papa", "sí"],
                                &["canción", "cancion", "no: misma palabra mal escrita"],
                            ]),
                            Bloque::Py(r##"import unicodedata

def sin_tildes(s):
    # NFD separa "ñ" en "n" + tilde combinada; luego botamos las marcas (categoria Mn)
    return "".join(c for c in unicodedata.normalize("NFD", s)
                   if unicodedata.category(c) != "Mn")

for w in ["Canción", "PEÑA", "pena", "Papá", "papa"]:
    print(f"{w:8} → {sin_tildes(w.lower())}")"##),
                        ],
                    },
                    Paso {
                        titulo: "Expansión asimétrica",
                        bloques: &[
                            Bloque::P("Las clases de equivalencia son simétricas: si A equivale a B, B equivale a A. A veces queremos algo más fino. La <strong>expansión asimétrica</strong> define, para cada forma de la consulta, qué formas busca en el índice (IIR, sección 2.2.3):"),
                            Bloque::Tabla(&["si la consulta dice", "busca"], &[
                                &["window", "window, windows"],
                                &["windows", "Windows, windows, window"],
                                &["Windows", "Windows"],
                            ]),
                            Bloque::P("Quien escribe <em>Windows</em> con mayúscula probablemente se refiere al sistema operativo; quien escribe <em>window</em> probablemente no. Es más expresivo, pero menos eficiente: la consulta se convierte en un OR de varias listas de postings."),
                        ],
                    },
                ],
            },
            // ---------------------------------------------------------------- 4
            Seccion {
                titulo: "Stop words",
                pasos: &[
                    Paso {
                        titulo: "Qué son y cómo se eligen",
                        bloques: &[
                            Bloque::Def("Stop words", "Palabras extremadamente frecuentes y con poco valor para distinguir documentos, que se excluyen del vocabulario: <em>the, a, of, to</em>; en español <em>de, la, que, el, en</em>."),
                            Bloque::P("La forma estándar de elegirlas es ordenar los términos por <strong>frecuencia en la colección</strong> (cuántas veces aparecen en total) y tomar los primeros, revisándolos a mano según su contenido semántico. Pruébalo con un texto corto:"),
                            Bloque::Py(r##"from collections import Counter

texto = """la recuperacion de informacion consiste en encontrar documentos
que satisfacen una necesidad de informacion dentro de una coleccion grande.
la coleccion se indexa una vez y la consulta se responde con el indice
de la coleccion y no recorriendo cada uno de los documentos"""

frec = Counter(texto.split())
for palabra, n in frec.most_common(10):
    print(f"{n:3}  {palabra}")"##),
                            Bloque::P("Las más frecuentes son casi todas palabras funcionales. Pero fíjate que <em>coleccion</em> e <em>informacion</em> también aparecen arriba: en un texto sobre IR son frecuentes y sí importan. Por eso las listas se revisan a mano."),
                        ],
                    },
                    Paso {
                        titulo: "Por qué los buscadores modernos ya no las eliminan",
                        bloques: &[
                            Bloque::P("Eliminar stop words ahorra espacio, pero rompe consultas reales:"),
                            Bloque::Lista(&[
                                "Frases: <em>\"to be or not to be\"</em> está compuesta solo de stop words.",
                                "Relaciones: <em>flights to London</em> no es lo mismo que <em>flights from London</em>.",
                                "Nombres: <em>The Who</em>, <em>Let It Be</em>, <em>President of the United States</em>.",
                            ]),
                            Bloque::P("La tendencia histórica fue de listas grandes (200 a 300 palabras) a listas muy chicas (7 a 12) y, en los buscadores web, a ninguna. Dos técnicas lo hicieron posible: la <strong>compresión</strong> hace barato guardar las listas largas (lección 1.3), y la <strong>ponderación</strong> de términos hace que las palabras comunes pesen poco en el ranking (lecciones 1.4 y 1.5)."),
                            Bloque::Clave("Hoy las stop words se tratan con pesos bajos, no eliminándolas. El modelo, no una lista, decide cuánto importan."),
                        ],
                    },
                ],
            },
            // ---------------------------------------------------------------- 5
            Seccion {
                titulo: "Stemming y lematización",
                pasos: &[
                    Paso {
                        titulo: "Un mismo objetivo, dos métodos",
                        bloques: &[
                            Bloque::P("Los documentos usan distintas formas de una palabra (<em>organize, organizes, organizing</em>) y la consulta puede usar cualquiera. Queremos reducir esas formas a una base común."),
                            Bloque::Def("Stemming", "Proceso heurístico que corta los finales de las palabras con reglas, esperando llegar a la raíz. Rápido y sin diccionario, pero burdo: <em>operational</em> → <code>oper</code>."),
                            Bloque::Def("Lematización", "Usa un vocabulario y análisis morfológico para obtener la forma de diccionario, el <strong>lema</strong>: <em>am, are, is</em> → <code>be</code>; <em>saw</em> → <code>see</code> o <code>saw</code> según sea verbo o sustantivo."),
                            Bloque::Tabla(&["palabra", "stemming (Porter)", "lematización"], &[
                                &["cars", "car", "car"],
                                &["ponies", "poni", "pony"],
                                &["better", "better", "good"],
                                &["are", "ar", "be"],
                            ]),
                        ],
                    },
                    Paso {
                        titulo: "El algoritmo de Porter",
                        bloques: &[
                            Bloque::P("El stemmer más usado para inglés es el de Porter (1980). Aplica cinco fases de reglas en orden; en cada fase, dentro de un grupo de reglas, se usa la que calza con el <strong>sufijo más largo</strong>. La primera fase (paso 1a) trata los plurales:"),
                            Bloque::Tabla(&["regla", "ejemplo"], &[
                                &["SSES → SS", "caresses → caress"],
                                &["IES → I", "ponies → poni"],
                                &["SS → SS", "caress → caress"],
                                &["S → (nada)", "cats → cat"],
                            ]),
                            Bloque::Visual("porter", "Paso 1a de Porter, palabra por palabra"),
                            Bloque::P("Las fases siguientes usan una medida \\(m\\) del largo de la raíz para no cortar demasiado. Por ejemplo, la regla \\((m > 1)\\ \\text{EMENT} \\to \\varnothing\\) convierte <em>replacement</em> en <code>replac</code>, pero deja <em>cement</em> intacto, porque la raíz <em>c</em> es muy corta."),
                        ],
                    },
                    Paso {
                        titulo: "Práctica: implementa el paso 1a",
                        bloques: &[
                            Bloque::Reto(
                                "Implementa <code>paso_1a(palabra)</code> con las cuatro reglas de la tabla. Recuerda: se aplica <strong>solo una</strong> regla, la del sufijo más largo que calce.",
                                r##"def paso_1a(palabra):
    # reglas: sses -> ss, ies -> i, ss -> ss, s -> ""
    return palabra"##,
                                r##"casos = {"caresses": "caress", "ponies": "poni", "ties": "ti",
         "caress": "caress", "cats": "cat", "cat": "cat", "glasses": "glass"}
for w, esperado in casos.items():
    r = paso_1a(w)
    assert r == esperado, f"paso_1a({w!r}) devolvio {r!r}; se esperaba {esperado!r}"
    print("✓", w, "→", r)
print("Todas las pruebas pasaron.")"##,
                                r##"def paso_1a(palabra):
    reglas = [("sses", "ss"), ("ies", "i"), ("ss", "ss"), ("s", "")]
    for sufijo, reemplazo in reglas:          # ordenadas de mas largo a mas corto
        if palabra.endswith(sufijo):
            return palabra[: -len(sufijo)] + reemplazo
    return palabra"##,
                            ),
                        ],
                    },
                    Paso {
                        titulo: "¿Realmente ayuda?",
                        bloques: &[
                            Bloque::P("Stemming aumenta el <strong>recall</strong>: la consulta <em>organizing</em> encuentra documentos que dicen <em>organization</em>. Pero puede dañar la <strong>precision</strong> al juntar palabras de significado distinto. El ejemplo clásico de Porter:"),
                            Bloque::Ejemplo("Todo se vuelve <em>oper</em>", &[
                                "<em>operate, operating, operates, operation, operative, operatives, operational</em> → <code>oper</code>.",
                                "La consulta <em>operational research</em> encuentra documentos sobre <em>operating system</em> y <em>operative dentistry</em>.",
                            ]),
                            Bloque::P("En inglés el efecto neto suele ser pequeño. En idiomas con morfología rica, como el español, el finés o el alemán, ayuda bastante más. Para español se usa el stemmer de <strong>Snowball</strong>, del mismo Porter, que trata terminaciones como <em>-aron, -amos, -mente, -ción</em>."),
                            Bloque::Clave("Stemming cambia precision por recall. Mídelo en tu colección (lección 1.6) antes de decidir."),
                        ],
                    },
                ],
            },
            // ---------------------------------------------------------------- 6
            Seccion {
                titulo: "El diccionario y las consultas con comodines",
                pasos: &[
                    Paso {
                        titulo: "Hash o árbol",
                        bloques: &[
                            Bloque::P("El diccionario tiene que encontrar rápido cada término de la consulta. Hay dos familias de estructuras:"),
                            Bloque::Tabla(&["", "tabla hash", "árbol de búsqueda (B-tree)"], &[
                                &["búsqueda exacta", "\\(O(1)\\) esperado", "\\(O(\\log M)\\)"],
                                &["prefijos (<code>mon*</code>)", "imposible: el hash dispersa términos vecinos", "natural: los términos están ordenados"],
                                &["vocabulario que crece", "hay que rehashear", "se rebalancea solo"],
                            ]),
                            Bloque::P("Por eso los motores que soportan comodines o autocompletado usan árboles (o tries, o autómatas como los FST de Lucene)."),
                        ],
                    },
                    Paso {
                        titulo: "Comodines al final, al inicio y en el medio",
                        bloques: &[
                            Bloque::P("Con un B-tree, <em>mon*</em> es fácil: recorremos los términos entre <em>mon</em> y <em>moo</em>. Eso da todos los términos con ese prefijo, y luego hacemos OR de sus listas."),
                            Bloque::P("¿Y <em>*mon</em>? Mantenemos un <strong>segundo B-tree con los términos al revés</strong>: <em>lemon</em> se guarda como <em>nomel</em>. La consulta <em>*mon</em> se vuelve el prefijo <em>nom*</em> en el árbol invertido."),
                            Bloque::P("Para <em>se*mon</em> combinamos ambos: los términos con prefijo <em>se</em> (árbol normal) intersectados con los de sufijo <em>mon</em> (árbol invertido)."),
                            Bloque::Nota("Comodines con varios asteriscos, como <em>fi*mo*er</em>, ya no se resuelven bien así. Para eso están las dos técnicas que siguen."),
                        ],
                    },
                    Paso {
                        titulo: "El índice permuterm",
                        bloques: &[
                            Bloque::P("Idea: agregar un símbolo de fin <code>$</code> a cada término y guardar <strong>todas sus rotaciones</strong> en el árbol, apuntando al término original. Así cualquier comodín se puede rotar hasta quedar al final, donde un árbol lo resuelve como prefijo."),
                            Bloque::Visual("permuterm", "Rotaciones de hello$"),
                            Bloque::P("La regla es: rotar la consulta hasta que el <code>*</code> quede al final. <em>X*</em> → <code>$X*</code>; <em>*X</em> → <code>X$*</code>; <em>X*Y</em> → <code>Y$X*</code>. El costo es espacio: cada término se guarda tantas veces como letras tiene más uno; en inglés, el diccionario crece alrededor de 10 veces."),
                        ],
                    },
                    Paso {
                        titulo: "El índice de k-gramas",
                        bloques: &[
                            Bloque::Def("k-grama", "Secuencia de \\(k\\) caracteres consecutivos. Con <code>$</code> marcando inicio y fin, los 3-gramas de <em>castle</em> son <code>$ca, cas, ast, stl, tle, le$</code>."),
                            Bloque::P("Un <strong>índice de k-gramas</strong> es otro índice invertido: cada k-grama apunta a los <em>términos del diccionario</em> que lo contienen. Para <em>re*ve</em> buscamos <code>$re AND ve$</code> y obtenemos términos como <em>relive, remove, retrieve</em>."),
                            Bloque::Ejemplo("Hace falta un filtro final", &[
                                "Para <em>red*</em> buscamos <code>$re AND red</code>.",
                                "<em>retired</em> contiene ambos 3-gramas (empieza con <em>re</em> y tiene <em>red</em> al final), pero no calza con <em>red*</em>.",
                                "Por eso los candidatos se verifican contra el patrón original antes de buscar sus postings.",
                            ]),
                            Bloque::Py(r##"def kgramas(termino, k=3):
    t = "$" + termino + "$"
    return {t[i:i + k] for i in range(len(t) - k + 1)}

vocab = ["red", "redo", "reduce", "retired", "bored", "remove", "retrieve"]
indice = {}
for w in vocab:
    for g in kgramas(w):
        indice.setdefault(g, set()).add(w)

candidatos = indice["$re"] & indice["red"]
print("candidatos:", sorted(candidatos))
print("tras filtrar:", sorted(w for w in candidatos if w.startswith("red")))"##),
                        ],
                    },
                ],
            },
            // ---------------------------------------------------------------- 7
            Seccion {
                titulo: "Corrección ortográfica",
                pasos: &[
                    Paso {
                        titulo: "Dos principios",
                        bloques: &[
                            Bloque::P("Cuando la consulta tiene un error (<em>carot</em>), el sistema puede sugerir o buscar directamente la forma correcta. Todos los algoritmos se apoyan en dos principios (IIR, sección 3.3):"),
                            Bloque::Lista(&[
                                "Entre las correcciones posibles, elegir la <strong>más cercana</strong> a lo que se escribió.",
                                "Si hay empate o casi empate, elegir la <strong>más común</strong>: en la colección o en las consultas de otros usuarios.",
                            ]),
                            Bloque::P("Hay dos variantes. La corrección de <strong>términos aislados</strong> mira cada palabra por separado. La <strong>sensible al contexto</strong> mira la frase: en <em>flew form Heathrow</em>, <em>form</em> es una palabra válida, pero en ese contexto debería ser <em>from</em>."),
                            Bloque::P("Para hablar de \"más cercana\" necesitamos una medida de distancia entre palabras."),
                        ],
                    },
                    Paso {
                        titulo: "Distancia de edición",
                        bloques: &[
                            Bloque::Def("Distancia de edición (Levenshtein)", "El número mínimo de operaciones para transformar \\(s_1\\) en \\(s_2\\), donde las operaciones son insertar, borrar o reemplazar un carácter, cada una con costo 1."),
                            Bloque::P("Se calcula con programación dinámica. \\(D[i][j]\\) es la distancia entre los primeros \\(i\\) caracteres de \\(s_1\\) y los primeros \\(j\\) de \\(s_2\\):"),
                            Bloque::F("D[i][j] = \\min \\begin{cases} D[i-1][j] + 1 & \\text{borrar} \\\\ D[i][j-1] + 1 & \\text{insertar} \\\\ D[i-1][j-1] + [\\,s_1[i] \\neq s_2[j]\\,] & \\text{reemplazar o copiar} \\end{cases}"),
                            Bloque::P("Con \\(D[i][0] = i\\) y \\(D[0][j] = j\\). Llena la tabla de <em>fast</em> contra <em>cats</em> fila por fila:"),
                            Bloque::Visual("edicion", "Distancia de edición entre fast y cats"),
                            Bloque::P("El costo es \\(O(|s_1| \\cdot |s_2|)\\) en tiempo y espacio (o \\(O(|s_2|)\\) en espacio si se guardan solo dos filas)."),
                        ],
                    },
                    Paso {
                        titulo: "Práctica: implementa Levenshtein",
                        bloques: &[
                            Bloque::Reto(
                                "Implementa <code>distancia(a, b)</code> con la tabla de programación dinámica del paso anterior.",
                                r##"def distancia(a, b):
    D = [[0] * (len(b) + 1) for _ in range(len(a) + 1)]
    # 1. llena la primera columna y la primera fila
    # 2. llena el resto con la recurrencia
    return D[len(a)][len(b)]"##,
                                r##"casos = [("fast", "cats", 3), ("cat", "dog", 3), ("kitten", "sitting", 3),
         ("flaw", "lawn", 2), ("", "abc", 3), ("abc", "abc", 0), ("paris", "alice", 4)]
for a, b, esperado in casos:
    r = distancia(a, b)
    assert r == esperado, f"distancia({a!r}, {b!r}) devolvio {r}; se esperaba {esperado}"
    print("✓", a, "→", b, "=", r)
print("Todas las pruebas pasaron.")"##,
                                r##"def distancia(a, b):
    D = [[0] * (len(b) + 1) for _ in range(len(a) + 1)]
    for i in range(len(a) + 1):
        D[i][0] = i
    for j in range(len(b) + 1):
        D[0][j] = j
    for i in range(1, len(a) + 1):
        for j in range(1, len(b) + 1):
            D[i][j] = min(D[i - 1][j] + 1,
                          D[i][j - 1] + 1,
                          D[i - 1][j - 1] + (a[i - 1] != b[j - 1]))
    return D[len(a)][len(b)]"##,
                            ),
                        ],
                    },
                    Paso {
                        titulo: "Candidatos con k-gramas y Jaccard",
                        bloques: &[
                            Bloque::P("Calcular la distancia de edición contra todo el vocabulario sería carísimo. Primero se filtran <strong>candidatos</strong> con el índice de k-gramas: los términos que comparten muchos k-gramas con la consulta. Para medir \"muchos\" se usa el coeficiente de Jaccard:"),
                            Bloque::F("J(A, B) = \\frac{|A \\cap B|}{|A \\cup B|}"),
                            Bloque::Ejemplo("bord contra boardroom (IIR, sección 3.3.4)", &[
                                "Bigramas de <em>bord</em>: <code>bo, or, rd</code> (3).",
                                "Bigramas de <em>boardroom</em>: <code>bo, oa, ar, rd, dr, ro, oo, om</code> (8).",
                                "Comparten <code>bo</code> y <code>rd</code>: \\(J = 2 / (3 + 8 - 2) = 2/9 \\approx 0{,}22\\). Bajo un umbral de, digamos, 0,4, se descarta.",
                            ]),
                            Bloque::Py(r##"def bigramas(w):
    return {w[i:i + 2] for i in range(len(w) - 1)}

def jaccard(a, b):
    A, B = bigramas(a), bigramas(b)
    return len(A & B) / len(A | B)

consulta = "bord"
for w in ["board", "boardroom", "border", "lord", "bored", "sword"]:
    print(f"{w:10} J = {jaccard(consulta, w):.2f}")"##),
                            Bloque::P("Solo a los candidatos que superan el umbral se les calcula la distancia de edición, y se elige el más cercano (y, en empate, el más frecuente)."),
                        ],
                    },
                    Paso {
                        titulo: "Corrección fonética: Soundex",
                        bloques: &[
                            Bloque::P("Algunos errores no son de tipeo sino de oído: alguien escribe un apellido como suena. <strong>Soundex</strong> convierte cada término en un código de 4 caracteres de modo que palabras que suenan parecido compartan código:"),
                            Bloque::Lista(&[
                                "Conservar la primera letra.",
                                "Cambiar las demás: A E I O U H W Y → 0; B F P V → 1; C G J K Q S X Z → 2; D T → 3; L → 4; M N → 5; R → 6.",
                                "Juntar dígitos iguales consecutivos en uno solo.",
                                "Borrar los ceros y completar con ceros o cortar hasta tener letra + 3 dígitos.",
                            ]),
                            Bloque::Ejemplo("Herman", &[
                                "H + e r m a n → H 0 6 5 0 5 → sin repetidos: H06505 → sin ceros: H655.",
                            ]),
                            Bloque::Py(r##"CODIGO = {}
for letras, d in [("AEIOUHWY", "0"), ("BFPV", "1"), ("CGJKQSXZ", "2"),
                  ("DT", "3"), ("L", "4"), ("MN", "5"), ("R", "6")]:
    for c in letras:
        CODIGO[c] = d

def soundex(palabra):
    p = palabra.upper()
    digitos = [CODIGO.get(c, "") for c in p[1:]]
    sin_rep = []
    for d in digitos:
        if not sin_rep or sin_rep[-1] != d:
            sin_rep.append(d)
    resto = "".join(sin_rep).replace("0", "")
    return (p[0] + resto + "000")[:4]

for w in ["Herman", "Hermann", "Robert", "Rupert", "Tymczak"]:
    print(f"{w:8} {soundex(w)}")"##),
                            Bloque::Clave("Soundex es tosco y pensado para apellidos en inglés, pero la idea, indexar una representación fonética, sigue en uso en búsqueda de nombres."),
                        ],
                    },
                ],
            },
        ],
        demo: None,
        ejercicios: &[
            Ejercicio { nivel: "básico", enunciado: "¿Cuántos tokens, tipos y términos tiene <em>a rose is a rose is a rose</em>, si las stop words son {a, is}?", solucion: "8 tokens; 3 tipos (a, rose, is); 1 término (rose)." },
            Ejercicio { nivel: "básico", enunciado: "Calcula el código Soundex de <em>Tymczak</em> a mano.", solucion: "T + y m c z a k → T 0 5 2 2 0 2 → sin repetidos: T05202 → sin ceros: T522." },
            Ejercicio { nivel: "intermedio", enunciado: "Calcula la tabla de distancia de edición entre <em>paris</em> y <em>alice</em>. ¿Qué secuencia de operaciones logra la distancia mínima?", solucion: "La distancia es 4. Una secuencia óptima: borrar p (aris), reemplazar r → l (alis), reemplazar s → c (alic) e insertar e al final (alice)." },
            Ejercicio { nivel: "intermedio", enunciado: "¿Qué consulta se busca en el índice permuterm para <em>s*ng</em>? ¿Y para <em>fi*mo*er</em>?", solucion: "s*ng → ng$s*. Para fi*mo*er se busca er$fi* y luego se filtran los candidatos que además contienen mo entre el prefijo y el sufijo (verificación contra el patrón completo)." },
            Ejercicio { nivel: "avanzado", enunciado: "Con una lista de 50.000 palabras en español, construye un índice de bigramas y un corrector: candidatos con Jaccard ≥ 0,4 y orden por distancia de edición. Mide cuántas distancias calculas por consulta frente a la fuerza bruta.", solucion: "Abierto. Lo esperable es reducir los cálculos de distancia en uno o dos órdenes de magnitud; discute qué errores se pierden con el filtro (por ejemplo, palabras muy cortas)." },
        ],
        quiz: &[
            Pregunta { q: "¿Qué regla debe cumplir siempre la tokenización?", opciones: &["Separar siempre por guiones", "Ser la misma para documentos y consultas", "Eliminar toda la puntuación", "Pasar todo a mayúsculas"], correcta: 1, por_que: "Si índice y consulta tokenizan distinto, los términos no calzan aunque el documento sea relevante." },
            Pregunta { q: "¿Por qué los buscadores web modernos no eliminan las stop words?", opciones: &["Porque no hay stop words en la web", "Porque las frases y relaciones las necesitan, y la ponderación ya les da poco peso", "Porque eliminarlas es lento", "Porque Porter las elimina solo"], correcta: 1, por_que: "Consultas como \"to be or not to be\" o \"flights to London\" dependen de ellas; compresión y pesos hacen innecesario borrarlas." },
            Pregunta { q: "En general, el stemming…", opciones: &["aumenta precision y recall", "aumenta recall y puede bajar precision", "baja recall", "no afecta la búsqueda"], correcta: 1, por_que: "Junta variantes (más recall), pero también palabras distintas como operate y operative (menos precision)." },
            Pregunta { q: "¿Cuál es la distancia de edición entre cat y dog?", opciones: &["1", "2", "3", "6"], correcta: 2, por_que: "No comparten ninguna letra en la misma posición: hay que reemplazar las tres." },
        ],
        referencias: &[
            Referencia { cita: "Manning, C. D., Raghavan, P. y Schütze, H. (2008). <em>Introduction to Information Retrieval</em>. Cambridge University Press. Caps. 2 y 3.", url: Some(IIR_URL) },
            Referencia { cita: "Porter, M. F. (1980). An algorithm for suffix stripping. <em>Program</em>, 14(3), 130–137.", url: Some("https://tartarus.org/martin/PorterStemmer/") },
            Referencia { cita: "Snowball: stemmers para español y otros idiomas.", url: Some("https://snowballstem.org/algorithms/spanish/stemmer.html") },
            Referencia { cita: "Levenshtein, V. I. (1966). Binary codes capable of correcting deletions, insertions, and reversals. <em>Soviet Physics Doklady</em>, 10(8), 707–710.", url: None },
            Referencia { cita: "Jurafsky, D. y Martin, J. H. <em>Speech and Language Processing</em> (3.ª ed., borrador). Cap. 2: expresiones regulares, tokenización y distancia de edición.", url: Some("https://web.stanford.edu/~jurafsky/slp3/") },
        ],
    }
}
