# Rockport Engine: implementación y aceptación

**Implementación funcional disponible. H8 no se declara cerrado.** Los siguientes resultados distinguen pruebas ejecutadas de aceptación manual y mediciones pendientes.

## Correcciones H8 — 2026-10-30

Informe: [H8-EDITOR-FIXES.md](H8-EDITOR-FIXES.md). Se corrigieron el streaming de
edición, la confirmación de uploads GPU y los gizmos; se añadieron navegación
vertical, velocidad, foco y exploración del registro completo. La nueva ejecución
pasó 268 pruebas ordinarias y 52 con assets, Clippy estricto y comparación exacta
de simulación/tres capturas standalone. El recorrido GPU de edición registró 148
cargas y 121 descargas, con regreso al inicio, sin fallos reportados. Los 605
sectores son elegibles por el planificador; no se ha certificado visualmente cada
uno. Evidencia nueva en `analysis/rockport-engine/h8`; la tabla histórica siguiente
conserva los resultados de la migración anterior.

El usuario no autorizó Computer Use. No se realizaron pruebas manuales de ratón,
teclado, DPI o escucha; las pruebas sintéticas no sustituyen esa aceptación.

## Implementado

- Crates assets, world, document, runtime y desktop; editor Windows propio sobre el renderer existente.
- Bevy ECS aislado, documentos con UUID y sesión temporal. Preparación asíncrona cancelable sin dispositivo de audio en el worker.
- Viewport de edición/Play, jerarquía por capas, inspector, catálogo de ocho assets originales, selección geométrica, gizmos, puntos, rutas y spawn.
- Undo/Redo, JSON v1, conservación de contenido desconocido, guardado por archivo, conflictos externos, bloqueo cooperativo y recuperación separada.
- Play/Pause/Resume/Step/Stop. Step neutral de 120 Hz. El documento no recibe cambios de la sesión.
- Standalone abre proyectos guardados sin tomar el bloqueo del editor y conserva el arranque anterior sin proyecto.
- Collider como contrato persistente, sin implementar nueva respuesta física.
- CI Windows, lanzadores que reconstruyen y documentación/ADRs.

## Evidencia ejecutada

Todos los logs se conservan en `analysis/rockport-engine/h0`.

| Comprobación | Resultado |
|---|---|
| Base anterior a la extracción | 249 pruebas ordinarias y 51 con instalación correctas |
| Suite completa posterior | 313 correctas, cero fallos (`tests-final.log`) |
| Últimos módulos afectados por preparación y selección | 87 correctas, cero fallos, incluidas pruebas con assets (`async-tests.log`); no sumar a las 313 porque se solapan |
| Build del workspace | Correcto (`async-build-final.log`) |
| Clippy workspace/all-targets con `-D warnings` | Correcto (`clippy-async.log`) |
| Formato de módulos nuevos principales / whitespace del diff | Correctos (`new-module-format.log`, `diff-check.log`) |
| Traza de simulación standalone | Coincidencia byte por byte con H0 (`simulation-comparison.txt`) |
| Capturas GPU del sector 141 | Tres PNG idénticos en ticks 119, 359 y 1439 (`gpu-comparison.txt`) |
| Smoke real del editor | Cancelar preparación, Play, Pause, 100 Steps exactos, Resume, Stop; documento intacto (`../editor-smoke-03/editor-smoke.txt`) |
| Audio durante smoke | Cero errores de callback y de plazo; dispositivo cerrado. No sustituye escucha manual |
| Proyecto en CLI | Valida capas incluidas y conserva componente futuro en capa excluida (`project-cli.log`) |
| Compatibilidad gráfica | wgpu 0.19.4, winit 0.29.15, glam 0.27.0; egui 0.27.2, bevy_ecs 0.18.1 |
| Fuentes originales | Física y formatos sin cambios; 26 módulos trasladados de audio/cámara/perfiles/HUD conservan contenido, con cambios de finales de línea |

## Gates pendientes para aceptar H8

1. Ensayo manual Windows: teclado, foco, DPI, manipulación de gizmos, flujo de autoría y escucha de Pause/Step/Resume.
2. Recorridos extensos de Rockport y medición p50/p95 comparada, sin compilaciones concurrentes. No se ha certificado el límite de regresión del 10 %.
3. Medición y ajuste de presupuestos adicionales de picking y objetos propios. Los límites actuales son provisionales y generan diagnósticos cuando se alcanzan.
4. Inyección exhaustiva de fallos de almacenamiento y cierre abrupto. Las pruebas cubren conflictos, reemplazo, guardados parciales, retención y recuperación representativos; no prueban todas las interrupciones del sistema operativo.
5. Validación visual detallada de cada entrada de catálogo y picking en materiales con alpha. La selección es geométrica, no por píxel.

## Límites explícitos

- Cancelar preparación descarta su resultado; una lectura de disco ya iniciada puede terminar antes de liberar sus recursos. No puede publicar una sesión tardía.
- No hay esquemas históricos definidos: la copia de migración valida v1 y rechaza versiones desconocidas; no inventa conversiones.
- Los colliders nuevos no responden físicamente. No se añadieron tráfico, policía, carreras, misiones ni scripting.
- No se han certificado todos los sectores de spawn: la preparación valida la colisión disponible y rechaza datos insuficientes; no sustituye la pose por otra.
- Se mantienen los adaptadores de compatibilidad hasta aceptar las regresiones extensas.

## Recuperación y rollback

Base Git: `5d3f005`; SHA completo, hashes y ejecutable anterior en H0. Snapshot de implementación: `analysis/rockport-engine/implementation-source.zip`, con manifiesto SHA-256. Incluye fuentes/configuración/documentación y excluye los assets originales. Los documentos propios permanecen separados de la instalación.

Para revisar o recuperar, extraer el snapshot en una carpeta aparte y validar; no mezclar bibliotecas de diferentes versiones ni sobrescribir la instalación original. Los cambios permanecen disponibles para revisión en el workspace; no se creó un commit de aceptación H8.
