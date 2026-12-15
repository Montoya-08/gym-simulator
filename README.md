# REAL GYM SIMULATOR 3D

Simulador 3D de gimnasio en **Rust + Bevy 0.14.2** con personajes estilizados
cartoon, fachada exterior e interior detallados y ejercicios biomecánicos
interactivos por máquina.

## Características principales

- **Personajes 3D estilo cartoon** basados en `assets/reference/Personajes.jpg`:
  - **Masculino** (`x = -1.5`): piel cálida oscura, cabello con locs rizados,
    barba completa, camiseta sin mangas amarilla, pantalón corto menta y
    zapatillas teal con suela y cordones blancos.
  - **Femenino** (`x = +1.5`): piel clara cálida, cabello platino con coleta
    alta y coletero rosa, top deportivo coral, leggings lavanda y zapatillas
    teal con cordones naranjas.
- **Gimnasio y accesorios** inspirados en las referencias `assets/reference/Gym.jpg`
  y `assets/reference/Accesorios.jpg`:
  - **Interior**: suelo coral-terracota, paredes azul petróleo con ventanales,
    espejos, mancuernas hexagonales con collares amarillos, pesas rusas,
    discos redondeados, esterillas de yoga, cuerdas de saltar, báscula y botellas.
  - **Exterior (al alejar el zoom)**: torre central de ladrillo oscuro con arco
    y emblema circular `FITNESS GYM`, doble puerta acristalada con marquesina,
    alas laterales de ladrillo crema con ventanales, acera, calle, arbustos y
    horizonte urbano.
- **Ejercicios reales por máquina**: cada estación ejecuta su propio
  movimiento biomecánico (press de banca acostado, jalón al pecho, remo sentado,
  press de hombros, elevaciones laterales, curl predicador, polea de tríceps,
  cinta de correr, bicicleta estática con pedaleo, elíptica, escaladora, prensa
  de piernas, jaca/hack squat, Smith, extensión de cuádriceps, curl femoral,
  aducción de cadera, sentadilla con barra, sentadilla con mancuernas y press
  con mancuernas) sincronizando las piezas móviles de la máquina.
- **Catálogo interactivo de estaciones**: cada máquina tiene geometría
  procedural, piezas móviles, puntos de agarre etiquetados, postura de entrada y
  salida, límites de movimiento, rango de carga inicial y ficha contextual.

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

## Interfaz de usuario

El flujo de interfaz incluye menú principal, selección de personaje, menú de
ejercicios, selector de máquina y pausa. Durante la partida se muestra un HUD
oscuro con acentos verdes que contiene la máquina activa, carga, repeticiones,
series, temporizador, fuerza aplicada y barras de resistencia/fuerza. La
selección manual de peso existente continúa abriéndose con `E` y se confirma
con `ENTER`.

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

## Verificación

```powershell
cargo check --locked
cargo test --locked
cargo run
```
