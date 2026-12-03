# Roadmap · Seguridad de Sistemas de IA

Sitio estático e interactivo con mi plan personal para pasar de base amplia a
profundidad en el cruce entre **ciberseguridad, ingeniería de IA, redes y research**.

Está generado con **Rust + [maud](https://maud.lambda.xyz/)**: el contenido vive
en datos tipados y el HTML se produce en tiempo de compilación. La estética es
*aura gradients + grano riso + glassmorphism*, solo modo claro.

## Qué tiene

- **Diagrama** de la intersección de competencias.
- **Conceptos clave** explicados (prompt injection, RAG, agentes, CTF, IoT sec, bug bounty).
- **Punto de partida** con estados por área.
- **5 fases** con checkboxes que guardan el progreso.
- **Planificador semanal** (recuadros por día, autoguardado) y **metas con fecha**.
- **Recomendador de recursos** filtrable por pata.
- Todo el estado se guarda en `localStorage` de tu navegador.

## Estructura

```
src/
  content.rs   # los datos: fases, tareas, conceptos, recursos, checkpoints
  render.rs    # plantillas maud (HTML)
  main.rs      # genera ./dist
static/
  style.css    # estética (tokens de color/tipo, aura, grano, glass)
  app.js       # interactividad (progreso, planner, metas, filtros)
dist/          # salida generada (abrir index.html)
```

## Cómo correrlo

```bash
cargo run          # genera ./dist/index.html
open dist/index.html
```

Para adaptarlo a otra persona o tema, edita `src/content.rs` y vuelve a correr `cargo run`.

## Publicar en GitHub Pages

Sube `dist/` (o configura Pages para servir desde esa carpeta) y listo.

---

Diseño y contenido: Javiera Riquelme.
