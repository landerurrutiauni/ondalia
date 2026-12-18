# Sistema visual de Ondalia

Ondalia se parece a una plataforma de streaming: una sala oscura en la que mandan las portadas y el vídeo, y una interfaz que se aparta. Tres reglas lo resumen:

1. **El contenido es el color.** La interfaz es negra, gris y blanca. Las portadas, los fondos y el vídeo ponen el resto.
2. **Un solo acento, violeta, y poco.** Marca lo que está activo o en curso: el progreso, el foco del teclado, el canal seleccionado, el botón principal de la bienvenida. Nunca decora.
3. **Una sola tipografía.** Figtree, de la más fina a la más gruesa según el peso del texto. Nada de mayúsculas en etiquetas ni de textos en dos colores.

El código de estos valores está en [`src/app.css`](../src/app.css).

## Color

| Token | Valor | Uso |
| --- | --- | --- |
| `--bg` | `#141414` | Fondo de la app. Lo pinta la ventana nativa: la página es transparente para que se vea el vídeo de debajo |
| `--surface` | `#181818` | Fichas y diálogos |
| `--surface-2` | `#232323` | Campos, filas de episodios, menús |
| `--surface-3` | `#2f2f2f` | Portadas que aún cargan, logos de canal |
| `--text` | `#ffffff` | Títulos y texto principal |
| `--text-2` | `#b3b3b3` | Texto secundario, metadatos |
| `--text-3` | `#7c7c7c` | Pistas y números de canal |
| `--accent` | `#9f45f5` | Progreso, selección |
| `--accent-hi` | `#c08cff` | Foco del teclado y acento en texto o bordes finos |
| `--live` | `#ff5c61` | Punto de «en directo» y errores |
| `--ok` | `#46d369` | Valoraciones y confirmaciones |

Encima del vídeo no se usa `backdrop-filter`: el vídeo es una ventana nativa aparte y el desenfoque no lo alcanza. Los controles se separan del vídeo con degradados negros arriba y abajo.

## Tipografía

[Figtree](https://github.com/erikdkennedy/figtree) variable, incluida en la app (no depende de internet).

| Uso | Tamaño | Peso |
| --- | --- | --- |
| Título del cartel principal | `clamp(2.2rem, 4.6vw, 4.6rem)`, interletraje −0,035em | 820 |
| Título de página y de ficha | 1,6–2,4rem | 750 |
| Título de fila | `clamp(1.05rem, 1.35vw, 1.45rem)` | 700 |
| Texto | 15px, interlineado 1,45 | 400–500 |
| Metadatos y pistas | 0,8–0,88rem | 500–600 |

## Componentes

- **Botones.** Rectángulos con esquinas de 4px. El principal es blanco con texto negro («Reproducir»); el secundario, gris translúcido (`rgba(109,109,110,.7)`); el de acento, violeta, solo en la bienvenida. Los redondos (`.round`) son para acciones sobre una portada, como añadir a Mi lista.
- **Cartel principal.** Ocupa hasta el 82% del alto de la ventana con un título de la sección elegido al azar. Tiene cuatro variantes según lo que dé la lista: fondo panorámico, portada desenfocada, logo de canal o, sin imágenes, el brillo violeta del logo. Se oscurece desde la izquierda para leer el texto y se funde abajo con el color de la página.
- **Filas.** Una por categoría, con flechas para desplazarla que aparecen al pasar el ratón. Cada fila se carga cuando entra en pantalla.
- **Portadas.** Verticales (2:3) para películas y series; apaisadas (16:9) con el logo centrado para canales. Al pasar el ratón crecen un 10% y muestran el título, el botón de reproducir y «+». Sin imagen, muestran el título; los canales, sus iniciales.
- **Fichas.** Diálogo centrado con la imagen arriba, los datos y, en series, el selector de temporada y la lista de episodios. Se cierran con `Esc` o pulsando fuera.
- **Avisos.** Mensajes breves abajo, en el centro, que se van solos.

## Pantallas

- **Bienvenida.** El anillo del logo en grande, una frase y un único botón de acento para añadir la primera lista. Arriba a la derecha, el idioma.
- **Inicio, Películas, Series.** Cartel principal y filas. Películas y Series tienen además un selector de categoría que cambia las filas por una cuadrícula.
- **TV en directo.** Tres columnas: categorías, lista de canales (virtualizada, aguanta miles) y vista previa con la guía de ahora y después.
- **Reproductor.** A toda ventana. Arriba, volver y el distintivo «En directo». Abajo, la barra de progreso a todo lo ancho y los botones. Los controles se esconden a los 3 segundos sin mover el ratón. Un clic pausa (con 260 ms de espera para distinguirlo del doble clic, que pone pantalla completa) y un icono grande en el centro confirma cada pausa o salto.
- **Mini reproductor.** El vídeo en el panel de TV en directo; doble clic lo pasa a grande.

## Movimiento

- Transiciones de 150–250 ms con `cubic-bezier(0.2, 0.8, 0.2, 1)`.
- Al abrir la app, el anillo del logo se dibuja y aparece «ondalia» (dura unos dos segundos).
- Con «reducir movimiento» activado en Windows, la presentación se salta y las transiciones son instantáneas.

## Teclado

Todo se puede hacer con el teclado y el foco siempre se ve (anillo violeta claro).

| Tecla | Dónde | Acción |
| --- | --- | --- |
| `/` | Fuera del reproductor | Buscar |
| `↑` `↓` `RePág` `AvPág` `Inicio` `Fin` | Lista de canales | Moverse |
| `Intro` | Lista de canales | Ver el canal (otra vez: en grande) |
| `Espacio` `K` | Reproductor | Pausa |
| `←` `→` | Reproductor (películas y series) | 10 segundos atrás o adelante |
| `↑` `↓` | Reproductor | Volumen |
| `M` | Reproductor | Silenciar |
| `F` | Reproductor | Pantalla completa |
| `C` | Reproductor (con subtítulos) | Quitar o volver a poner los subtítulos |
| `RePág` `AvPág` | Reproductor (directo) | Canal anterior o siguiente |
| `Esc` | Cualquier sitio | Cerrar o volver |

## Logo

Un anillo de eclipse violeta con un destello blanco arriba a la derecha, sobre un cuadrado oscuro. En la barra de navegación, el anillo hace de «o», la primera letra de «ondalia». Se genera con [`make_logo.py`](make_logo.py).
