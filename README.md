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

- **Flechas (`↑` `↓` `←` `→`)**: mover al personaje controlado
- **Shift**: correr
- **Clic izquierdo (mantenido) + arrastrar**: rotar cámara orbital
- **Rueda del mouse**: acercar / alejar zoom (permite ver el edificio completo por fuera)
- **`E`**: abrir la selección de cargas o bajar de la máquina
- **`TAB`**: seleccionar otra máquina cercana y consultar su ficha
- **Clic en una opción de peso**: seleccionar manualmente la carga mostrada
- **`ENTER`**: confirmar la carga y comenzar el ejercicio
- **`C`**: alternar entre el personaje masculino y femenino
- **`ESC`**: salir

## Verificación

```powershell
cargo check --locked
cargo test --locked
cargo run
```
