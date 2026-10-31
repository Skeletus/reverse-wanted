# H8 — Exploración de Rockport y gizmos 3D

Fecha: 2026-10-30. Rama: `feature/rockport-engine`.
**Correcciones implementadas; H8 sigue abierto para aceptación.**

## Causas verificadas

1. Los antiguos handles eran segmentos de cinco metros con círculos en los extremos,
   incluso al rotar. Su tamaño variaba con la distancia, solo se podía seleccionar
   el extremo y no había resaltado de hover. La conversión de píxeles a metros no
   corregía la perspectiva. El inspector leía el documento, no la previsualización.
2. Edit Mode reutilizaba la priorización y visibilidad de conducción. Aunque el
   registro contenía 605 sectores, esa política no era adecuada para una cámara
   libre que puede volar o saltar a cualquier región.
3. El segundo `pump_stream_uploads` del frame descartaba sus identificadores
   completados. Un sector podía estar dibujado pero seguir pendiente de confirmación
   en streaming, impidiendo continuar las peticiones. Ahora ambos bombeos notifican
   al mundo o a la sesión correspondiente.
4. Faltaban navegación vertical, velocidad configurable, enfoque y acceso directo
   al registro. El signo horizontal del mouse-look se corrigió.

Fuentes anteriores conservadas en `analysis/rockport-engine/h8/editor-before.rs`
y `streaming-before.rs`. No se reinició el trabajo previo ni se modificó la
instalación original.

## Implementación

### Gizmos

`crates/rockport-editor/src/gizmo.rs` concentra proyección, hit-testing, cálculo de
movimiento y dibujo. Flechas XYZ rojas/verdes/azules, etiquetas, anillos de rotación,
contorno negro y resaltado amarillo. Tamaño aproximado de 90 puntos lógicos,
independiente de DPI y distancia; se dibujan sobre el mundo, recortados al viewport.

La traslación resuelve la proyección homogénea sobre un único eje mundial. La
rotación sigue el ángulo del anillo proyectado con continuidad al cruzar ±π y
compone un quaternion normalizado. Los objetos admiten los tres ejes; el spawn
solo yaw; los puntos de ruta solo traslación. Ejes casi alineados con la cámara
son degenerados para arrastrar: se debe cambiar la vista o usar campos numéricos.

El botón izquierdo captura el handle y bloquea el clic hacia el mundo. El preview
actualiza objeto/overlay e inspector; soltar aplica un único comando reversible.
Escape o pérdida de foco descarta el preview. Cámara y controles de edición no
alteran el drag activo. Se respetan bloqueo y visibilidad de capas; originales
permanecen de solo lectura. No hay escalado, multiselección ni jerarquías nuevas.

### Exploración

`rockport-world::Streaming` separa explícitamente la política del editor. En edición,
todos los sectores del registro son elegibles por distancia horizontal a sus bounds,
con prioridad para el destino solicitado. Se conservan admisión, workers y límites
de 42 paquetes y 384 MiB contabilizados. Esto no equivale a memoria total del proceso
ni de la GPU. La política de conducción se mantiene en su rama anterior.

La residencia sigue la cámara, sin iniciar Play. El registro, sectores residentes,
peticiones, cargas, descargas y fallos se muestran por separado. Se puede reintentar
un fallo. El salto directo coloca la cámara por encima de los bounds cercanos;
no representa una pose de vehículo ni una validación de transitabilidad.

Controles: WASD, Q/E abajo/arriba, Shift ×8, velocidad 1–500 m/s, F/enfocar,
coordenadas numéricas y selector de los 605 sectores. Y es arriba. Los resultados
GPU completados se confirman también después de subir visuales de capas.

## Evidencia automatizada

Directorio: `analysis/rockport-engine/h8/`. Logs con sufijo `validated` corresponden
a la última ejecución; logs anteriores conservan intentos y correcciones intermedias.

| Comprobación | Resultado / evidencia |
|---|---|
| Build workspace offline | Correcto, `build-validated.log` |
| Tests ordinarios | 268 correctos, `tests-validated.log` |
| Tests con instalación, `--ignored` | 52 correctos, `tests-assets-validated.log` |
| Clippy workspace/all-targets, `-D warnings` | Correcto, `clippy-validated.log` |
| Simulación standalone | Idéntica byte por byte a H0 |
| Render standalone, sector 141 | Tres PNG idénticos a H0: ticks 119, 359, 1439 |
| Hashes y recuentos | `validation-summary.txt` |
| Registro completo | 605 sectores, `coverage-validated/registry.json` |
| Elegibilidad de todos los sectores | Test recorre los 605 destinos y comprueba admisión en el plan |
| Movimiento y descarga/revisita | Fixture sintético y recorrido GPU descrito abajo |
| Gizmos | XYZ, perspectiva, distancia, anillos, ángulos y DPI sintético 1/1.25/1.5/2 |
| Transacciones | 24 actualizaciones por drag, seis casos XYZ/rotación; documento intacto hasta commit, un Undo y Redo |
| Lifecycle del editor | Cancelar preparación, Play, Pause, 100 Steps neutrales exactos, Resume y Stop correctos; documento intacto, `play-smoke/editor-smoke.txt` |
| Formato de los tres módulos editados | Correcto, `format-validated.log` |
| Whitespace del diff tracked | Sin errores; solo avisos de finales de línea, `diff-check-validated.log` |

La suite incluye las pruebas existentes de persistencia, capas y Undo/Redo. No se
cambiaron ecuaciones de vehículo, shaders, formatos originales ni algoritmos de audio.

### Recorrido GPU en Edit Mode

`--h8-capture` utiliza la aplicación y su renderer, un documento temporal y una
cámara programada. No controla ventanas ni genera eventos de ratón. Espera a que
el destino y sus uploads estén preparados antes de capturar. Comprueba que explorar
no modifica el documento. Desactiva recuperación automática para esta fixture.

| Destino | Llegada | Residentes al capturar | Cargas acumuladas | Descargas acumuladas |
|---|---|---:|---:|---:|
| 141 | Inicio | 29 | 29 | 0 |
| 1957 | Salto directo | 32 | 61 | 29 |
| 551 | Vuelo continuo de ocho segundos | 25 | 99 | 74 |
| 1763 | Salto directo | 22 | 121 | 99 |
| 141 | Regreso | 27 | 148 | 121 |

Ningún destino reportó paquetes fallidos ni diagnóstico de error. Mayor carga
contabilizada entre capturas: 395.552.048 bytes, inferior a 384 MiB. Los tiempos
no son un benchmark: hubo compilación concurrente. El vuelo rápido ejercita cambios
de residencia; no garantiza ausencia de popping a esa velocidad.

Capturas GPU:

- `coverage-validated/edit-0-sector-141.png`
- `coverage-validated/edit-1-sector-1957.png`
- `coverage-validated/edit-2-sector-551.png`
- `coverage-validated/edit-3-sector-1763.png`
- `coverage-validated/edit-4-sector-141.png`

El test de 605 destinos verifica registro/planificación, **no carga/renderiza los
605 individualmente**. Las capturas sí verifican carga real de regiones distantes.
No se afirma cobertura visual exhaustiva ni una ciudad sólida desde cualquier ángulo.

### Comparación de gizmos y límites visuales

- `gizmo-before-reference.png`: reproducción del algoritmo anterior de segmentos
  de cinco metros sobre la misma imagen actual del mundo. **No es una captura del
  ejecutable antiguo ni prueba de interacción anterior.**
- `gizmo-after-translation.png`, `gizmo-after-rotation.png`, `gizmo-after-hover.png`:
  geometría nueva pintada con egui y capturada mediante GPU.

Se verificó visualmente la legibilidad de flechas y anillos en estas imágenes.
Las vistas aéreas de 551 y 1763 muestran superficies abiertas, huecos y planos de
vegetación; esos artefactos siguen pendientes de clasificación entre contenido
original, límites del decoder/renderer y residencia. No se ha demostrado que todos
sean defectos preexistentes. Corregir el bloqueo de streaming no los certifica ni
justifica sustituir el renderer.

## Aceptación pendiente y rollback

Computer Use fue rechazado por la revisión automática para la aplicación y el
usuario respondió **No** a autorizarlo. Se respetó esa decisión: no se usaron vías
alternativas para controlar la ventana. Quedan pendientes arrastres reales,
hover/clic sin propagación mediante input físico, cambios reales de DPI/foco,
escucha y recorridos manuales extensos. Las pruebas de matemática/controlador no
sustituyen esa verificación. Tampoco se certifica todavía el gate de rendimiento
p50/p95 ni la completitud de geometría desde cámara libre.

Rollback de estas correcciones: recuperar `editor-before.rs` y `streaming-before.rs`
en una copia separada del workspace y retirar el nuevo módulo gizmo de esa copia;
compilar y ejecutar la base antes de reemplazar nada. No aplicar un reset global:
el workspace incluye trabajo anterior de la migración. Los esquemas de documentos
no cambiaron, por lo que este rollback no exige migrarlos. Mantener los snapshots
H0 y el snapshot de implementación anterior. No se creó commit de aceptación H8.
