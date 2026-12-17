# REAL GYM SIMULATOR 3D

Simulador 3D de gimnasio en **Rust + Bevy 0.14.2** con personajes estilizados
cartoon, fachada exterior e interior detallados y ejercicios biomecánicos
interactivos por máquina.

## Características principales

### Personajes 3D estilo cartoon
Basados en `assets/reference/Personajes.jpg`:
- **Masculino** (`x = -1.5`): piel cálida oscura, cabello con locs rizados,
  barba completa, camiseta sin mangas amarilla, pantalón corto menta y
  zapatillas teal con suela y cordones blancos.
- **Femenino** (`x = +1.5`): piel clara cálida, cabello platino con coleta
  alta y coletero rosa, top deportivo coral, leggings lavanda y zapatillas
  teal con cordones naranjas.

### Gimnasio y accesorios
Inspirados en las referencias `assets/reference/Gym.jpg`
y `assets/reference/Accesorios.jpg`:
- **Interior**: suelo coral-terracota, paredes azul petróleo con ventanales,
  espejos, mancuernas hexagonales con collares amarillos, pesas rusas,
  discos redondeados, esterillas de yoga, cuerdas de saltar, báscula y botellas.
- **Exterior (al alejar el zoom)**: torre central de ladrillo oscuro con arco
  y emblema circular `FITNESS GYM`, doble puerta acristalada con marquesina,
  alas laterales de ladrillo crema con ventanales, acera, calle, arbustos y
  horizonte urbano.

### Ejercicios reales por máquina
Cada estación ejecuta su propio movimiento biomecánico (press de banca acostado,
jalón al pecho, remo sentado, press de hombros, elevaciones laterales, curl
predicador, polea de tríceps, cinta de correr, bicicleta estática con pedaleo,
elíptica, escaladora, prensa de piernas, jaca/hack squat, Smith, extensión de
cuádriceps, curl femoral, aducción de cadera, sentadilla con barra, sentadilla
con mancuernas y press con mancuernas) sincronizando las piezas móviles de la
máquina.

### Catálogo interactivo de estaciones
Cada máquina tiene geometría procedural, piezas móviles, puntos de agarre
etiquetados, postura de entrada y salida, límites de movimiento, rango de carga
inicial y ficha contextual.

## Controles

- **Flechas (`↑` `↓` `←` `→`) o `WASD`**: mover al personaje controlado
- **Shift**: correr
- **Clic izquierdo (mantenido) + arrastrar**: rotar cámara orbital
- **Rueda del mouse**: acercar / alejar zoom (permite ver el edificio completo por fuera)
- **`E`**: abrir la selección de cargas o bajar de la máquina
- **`TAB`**: seleccionar otra máquina cercana y consultar su ficha
- **Clic en una opción de peso**: seleccionar manualmente la carga mostrada
- **`ENTER`**: confirmar la carga y comenzar el ejercicio
- **`SPACE` (mantener)**: aplicar fuerza al mecanismo; al soltar, la resistencia,
  el retorno y la amortiguación desaceleran el movimiento
- **`C`**: alternar entre el personaje masculino y femenino
- **`M`**: abrir el menú de ejercicios durante la partida
- **`N`**: avanzar la serie activa durante un ejercicio
- **`ENTER`** en el menú principal: comenzar
- **`ESC`**: abrir/cerrar pausa; desde el menú principal, salir

## Sistema de entrenamiento (rutinas)

Desde el menú principal puedes acceder a:

- **Biblioteca de rutinas**: crea, edita, inicia y elimina rutinas de entrenamiento. Cada rutina es una lista de ejercicios con series, repeticiones, descanso y carga configurables.
- **Creador de rutinas**: filtra por grupo muscular, agrega ejercicios del catálogo y ajusta sus parámetros.
- **Historial de sesiones**: consulta las sesiones finalizadas con duración, ejercicios, series y repeticiones totales.
- **HUD de entrenamiento activo**: durante la partida, muestra el ejercicio actual, serie, repeticiones realizadas, carga, descanso y si el personaje está en la máquina.

Los entrenamientos inician desde una rutina guardada y registran cada serie en el historial al finalizar.

## Progresión del jugador

La progresión se calcula enteramente desde el historial de sesiones registradas (no hay incrementos arbitrarios):

- **Perfil de usuario**: nombre, personaje (masculino/femenino), nivel, experiencia, fuerza virtual y resistencia virtual.
- **Experiencia y nivel**: se obtiene XP por sesiones completadas, series y repeticiones realizadas.
- **Fuerza virtual**: promedio ponderado de los pesos máximos levantados en ejercicios no cardio.
- **Resistencia virtual**: función de repeticiones totales y sesiones cardio.
- **Récords personales**: peso máximo y repeticiones máximas por ejercicio.
- **Estadísticas por grupo muscular**: series, repeticiones, volumen de carga y peso promedio por grupo.
- **Evolución de entrenamientos**: volumen, series, repeticiones y duración por sesión.
- **Guardado y carga**: toda la progresión se persiste en `saves/player_progression.json`.

## Audio

Sistema de audio con sonidos generados proceduralmente (no depende de archivos externos):

- Golpes de discos y pesas (impacto bajo/metálico)
- Sonido metálico de mancuernas al reposar
- Sonidos mecánicos de máquinas (engranajes y poleas)
- Pisadas del jugador en suelo de goma
- Respiración suave (inhalación/exhalación)
- Sonidos de esfuerzo al levantar peso
- Música ambiental en bucle con progresión de acordes relajantes

Los sonidos se escriben en `assets/audio/` al iniciar y se cargan mediante el `AssetServer` de Bevy.

## Iluminación y materiales PBR

### Iluminación
- Luz direccional cálida simulando ventanal lateral con sombras habilitadas
- Luz de relleno cálida central y relleno frío desde el lado opuesto
- Luces de acento por zona de entrenamiento
- **Iluminación dinámica**: variación suave de intensidad y color del sol para dar sensación de vida

### Materiales PBR
- Concreto, suelo de goma, paredes, techo, acabados, acero, acero cepillado, acero oscuro, cromo, cromo pulido, goma, tapicería, madera, plástico, espejo, pantalla, planta, maceta, cristal, cristal tintado, ladrillo, acera, asfalto, césped, follaje, skyline, discos de peso, discos de goma, mancuernas hexagonales, cable y polea.
- Texturas procedurales para concreto, goma, metal cepillado, pared, ladrillo, discos de peso y mancuernas hexagonales.

## Interfaz de usuario

El flujo de interfaz incluye menú principal, selección de personaje, menú de
ejercicios, selector de máquina, biblioteca de rutinas, creador de rutinas,
historial de sesiones y pausa. Durante la partida se muestra un HUD oscuro con
acentos verdes que contiene la máquina activa, carga, repeticiones, series,
temporizador, fuerza aplicada y barras de resistencia/fuerza. La selección manual
de peso existente continúa abriéndose con `E` y se confirma con `ENTER`.

## Fuerza y físicas de las máquinas

Cada estación conserva un estado físico configurable con masa efectiva,
fricción, retorno, gravedad aplicada, amortiguación, velocidad máxima y límites
articulares. La carga confirmada se convierte en resistencia efectiva; la fuerza
virtual del personaje se aplica progresivamente mientras se mantiene `SPACE`.
La aceleración, desaceleración y velocidad resultantes mueven las piezas de la
máquina, y una carga que supera la capacidad virtual se marca como
**SOBRECARGA** en la ficha. Estos parámetros son reglas de simulación del juego,
no una medición biomecánica humana real.

La prensa de pecho y la prensa de piernas incluyen pruebas unitarias de avance
por fuerza, velocidad variable, límites de recorrido y detección de sobrecarga.

## Animación, biomecánica de gameplay e IK

Los personajes usan un rig procedural de 22 huesos con clips de preparación y
ejercicio. Durante una estación activa, una IK procedural de dos huesos ajusta
hombro y codo para mantener cada mano en su punto de agarre; la entrada y salida
de la IK se suavizan para evitar saltos. La velocidad del clip cambia según la
fase física, mientras el torso incorpora respiración, contracción durante el
esfuerzo y relajación durante el retorno/descanso.

La postura y la IK son una simulación de gameplay configurable. No se presentan
como mediciones biomecánicas humanas reales.

## Estructura del proyecto

```
src/
  main.rs                  # Punto de entrada, ventana y configuración de Bevy
  game/
    mod.rs                 # Módulos, recursos UI, pantallas y plugins
    camera.rs              # Cámara orbital tercera persona
    character.rs           # Personajes riggeados (22 huesos), animaciones, IK
    player.rs              # Movimiento del jugador y configuración
    lighting.rs            # Iluminación, sombras y ciclo dinámico
    audio.rs               # Sistema de audio generado proceduralmente
    progression.rs         # Perfil, nivel, fuerza/resistencia virtual, récords, stats, evolución
    workout.rs             # Rutinas, ejercicios, ejecución, historial, persistencia JSON
    workout_ui.rs          # Pantallas de biblioteca, creador, historial y HUD activo
    gym/
      mod.rs               # Plugin del gimnasio y spawn de equipamiento
      materials.rs         # Materiales PBR y texturas procedurales
      primitives.rs        # Helpers de geometría (cajas, cilindros, dumbbells)
      collision.rs         # Colisiones y obstáculos del gimnasio
      equipment.rs         # Máquinas de entrenamiento y piezas animadas
      interaction.rs       # Interacción con máquinas, cargas y fases de ejercicio
      signage.rs           # Letreros y emblema del gimnasio
```

## Verificación

```powershell
cargo check --locked
cargo test --locked
cargo run
```

Todos los tests pasan (24/24) y el proyecto compila sin errores.

## Requisitos

- Rust toolchain (cargo, rustc)
- Bevy 0.14.2
- GPU con soporte para Vulkan o DirectX 12
