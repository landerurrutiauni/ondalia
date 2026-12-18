# Sistema visual

La idea de partida es el **mando a distancia**: lo que se recuerda de una tele
es el número de canal que aparece en la esquina al cambiar. La interfaz se
mantiene tranquila, en índigo, y el ámbar se reserva para lo que importa.

## Color

| Nombre | Oscuro | Claro | Uso |
| --- | --- | --- | --- |
| `bg` | `#151326` | `#ECECF4` | Fondo de la lista |
| `panel` | `#1B1931` | `#F6F6FB` | Barras, paneles y diálogos |
| `surface` | `#24213D` | `#FFFFFF` | Controles |
| `selected` | `#332F5A` | `#DDD9F3` | Fila o categoría elegida |
| `accent` | `#F2B544` | `#ECA623` | Acción principal, número de canal elegido, favoritos, progreso |
| `live` | `#FF5C61` | `#D12B36` | Etiqueta «En directo» |
| `screen` | `#0F0D1E` | `#1A1730` | La «pantalla» del panel de detalles (oscura en ambos temas) |

Reglas:

- **Un solo botón ámbar por pantalla**: «Reproducir» en la principal y la
  acción que confirma en cada diálogo. «Añadir fuente» es secundario.
- El ámbar también marca dónde estás: el subrayado de la pestaña, la barra de
  la categoría y el número del canal elegido.
- Todo el texto cumple un contraste de 4,5:1 o más en ambos temas; lo
  comprueba el test `text_contrast_meets_wcag_aa` de `src/theme.rs`.

## Tipografía

- **Bahnschrift** (la DIN de Windows): títulos y números de canal. Es la letra
  de las señales y los marcadores: encaja con un número que se lee de lejos.
- **Segoe UI** para el texto y **Segoe UI Semibold** para el énfasis.
- Escala: 12 · 14 · 16 · 21 · 28 px. Las etiquetas van en minúsculas normales,
  nunca en mayúsculas.

## Componentes

Todos están en `src/widgets.rs` y comparten una altura de control de 34 px y
un radio de 8 px:

- Botones `Primary` (ámbar), `Secondary` y `Danger`; botones de solo icono con
  descripción emergente.
- Pestañas con icono, nombre, recuento y subrayado.
- Control segmentado (tipo de fuente, formato, tema).
- Buscador con icono, atajo `Ctrl F` visible y botón para borrar.
- Opciones de radio y casillas propias, con el estado elegido en ámbar.

Los iconos (`src/icons.rs`) se dibujan en una rejilla de 20×20 con el mismo
trazo, en lugar de mezclar emojis de distintas fuentes. El icono del programa
(`src/icon.rs`) es el mismo dibujo en la ventana, en la marca de la barra
superior y en el `.exe`.

## Pantallas

- **Directo**: lista con número de canal, logo, nombre y categoría. Al pasar el
  ratón aparecen «Reproducir» y la estrella de favorito.
- **Películas y series**: cuadrícula de pósters 2:3. Sin póster, se muestra el
  título sobre un resplandor con el color del elemento.
- **Detalles**: una «pantalla» con el resplandor del canal, el logo y el número
  en ámbar, como el indicador de un televisor.
- **Estados vacíos y errores**: dicen qué ha pasado y ofrecen el siguiente
  paso (reintentar, editar la fuente, borrar la búsqueda, ver todos).

## Teclado

`Ctrl+F` busca, `↑`/`↓` recorren la lista (en la cuadrícula saltan una fila y
`←`/`→` un póster), `Intro` reproduce y `Esc` borra la búsqueda. Con `Tab` se
recorren los controles; el foco se ve con un anillo ámbar.

## Primera vez

![Pantalla de bienvenida](captura-bienvenida.png)
