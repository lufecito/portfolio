# 02 — Diseño visual

Este documento describe la dirección visual seleccionada para el portafolio y la relación entre el prototipo y el futuro sitio. El prototipo es una **maqueta estática** de la cabecera, el hero y el comienzo de «Sobre mí»; no es el sitio implementado ni una aceptación del diseño final.

> **Nota de estado (implementación local).** La dirección «Engineering Premium» se mantiene. La versión local suma, sin cambiar la cabecera ni el arte del hero: una franja de identidad inspirada en GitHub en «Sobre mí» (avatar circular con aro, saludo, handle `@lufecito`, foco actual y badges técnicos oscuros), un bloque editorial destacado de harness agénticos antes de la lista de especialidades, enlaces de sitio y correo agrupados con el rol en «Experiencia», y un botón de WhatsApp de alto contraste en «Contacto». El modo claro sigue sin diseñarse. La verificación se limitó a un navegador headless local sobre `file://`, sin tráfico externo ni envíos reales.

## 1. Dirección seleccionada

| Elemento | Decisión |
|----------|----------|
| Concepto | **Engineering Premium** |
| Marca | Monograma **LF** con punto cian como signo de identidad |
| Tema | Oscuro por defecto; modo claro planificado y aún no diseñado |
| Referencias | Vercel, Linear, Cloudflare y Apple como inspiración de tono visual y calidad, **no como plantillas para replicar** |
| Prototipo | Archivo SVG autocontenido: [luisfontecilla-concepto.svg](../luisfontecilla-concepto.svg) |

El prototipo mide **2040 × 1360 px** con `viewBox` de **1530 × 1020** (proporción 3:2). Incluye `lang="es-CL"`, `role="img"` y título y descripción accesibles. No contiene scripts, animaciones, fuentes incrustadas ni imágenes externas; los textos usan Inter y JetBrains Mono con pilas de respaldo del sistema.

## 2. Paleta

| Color | Hex | Uso previsto |
|-------|-----|--------------|
| Fondo principal | `#080D14` | Lienzo base del tema oscuro y de la barra superior |
| Superficie | `#111827` | Tarjetas, paneles y superficies elevadas |
| Cian primario | `#22D3EE` | Marca, punto cian, acentos, foco visual y CTA principal |
| Verde de acento | `#34D399` | Señales positivas, detalles de estado y apoyo en la escena de red |
| Texto principal | `#F8FAFC` | Títulos y texto de máxima jerarquía |
| Texto secundario | `#94A3B8` | Párrafos de apoyo, etiquetas y metadatos |

El prototipo emplea además azules y cianes intermedios y degradados derivados de esta familia cromática para la escena isométrica. La paleta definitiva, los contrastes y la variante clara se validarán en la revisión visual y de accesibilidad.

## 3. Tipografía y recursos

- **Propuesta de fuentes locales:** Space Grotesk para títulos, Inter para texto corrido y JetBrains Mono para etiquetas técnicas, números de sección y metadatos.
- **Estado real del prototipo:** utiliza Inter y JetBrains Mono con fuentes de respaldo del sistema. Space Grotesk queda propuesto para la implementación y debe validarse en la revisión visual.
- **Recursos previstos:** fuentes, SVG, imágenes e iconos locales, sin dependencias externas ni scripts de terceros.
- **Recurso editorial:** etiquetas en monoespaciada y mayúsculas como «01 / SOBRE MÍ» para numerar secciones y dar ritmo técnico.
- **Estado en la implementación local:** los títulos y las etiquetas de sección usan una pila encabezada por Aptos, con Noto Sans y alternativas locales del sistema; el texto corrido mantiene Inter y los metadatos técnicos JetBrains Mono. No se descargan fuentes y el prototipo conserva su propuesta histórica.

## 4. Lectura del prototipo actual

La maqueta reproduce la parte superior de la página. Los textos exactos que contiene son la referencia para la futura implementación:

| Bloque | Contenido visual |
|--------|------------------|
| Barra superior | Marca «LF», enlaces «Sobre mí», «Experiencia», «Especialidades» y «Contacto», y una píldora de estado «TI Senior en Optima Tech». Fondo oscuro translúcido con separación sutil. |
| Hero, columna izquierda | Nombre «Luis Fontecilla.» con punto cian, subtítulo «Ingeniero TI Senior», texto «Administro infraestructura, automatizo procesos y despliego soluciones para empresas.», botones «Ver trayectoria» y «Descargar CV», enlaces «GitHub» y «LinkedIn», y ubicación «Santiago, Chile». |
| Hero, escena isométrica | Composición de arquitectura de red: placas de servidor apiladas al centro, holograma de nube, y satélites con escudo, terminal, servidor múltiple y grafo de red. Incluye guías de plano, rutas de circuito y puntos de pulso en cian y verde. |
| Inicio de «Sobre mí» | Etiqueta «01 / SOBRE MÍ», título «Tecnología al servicio de las empresas» y párrafo: «Trabajo como TI Senior en Optima Tech. Gestiono entornos de distintos clientes, desde sus redes y servidores hasta sus plataformas en la nube.» |

La composición del prototipo termina cuando comienza «Sobre mí». El resto de las secciones descritas en la [estrategia de contenidos](./01-estrategia-y-contenidos.md) no está dibujado en el SVG.

**Naturaleza estática:** la barra, los enlaces, los botones, «Descargar CV» y los iconos sociales son elementos visuales sin comportamiento. El prototipo no demuestra navegación, descarga, formularios ni interacciones. Su función es revisar dirección visual, no certificar el futuro sitio.

## 5. Secuencia de bloques para V1

La futura página sigue la estructura de contenidos aprobada y el orden visual del prototipo. No se incluyen secciones de proyectos destacados.

| Orden | Bloque | Función | Notas de diseño |
|-------|--------|---------|-----------------|
| 1 | Navegación fija translúcida | Orientar y dar acceso a las secciones y páginas principales | Marca LF, enlaces y acceso a «Contacto»; fondo con desenfoque sutil y borde inferior tenue; mantiene contraste al desplazarse |
| 2 | Hero | Presentar nombre, rol y propuesta en pocos segundos | Nombre como título principal, rol, párrafo breve, ubicación y enlaces sociales; texto en primer plano y escena SVG como apoyo |
| 3 | CTA del hero | Convertir la visita en exploración o descarga | Botón primario «Ver trayectoria» y secundario «Descargar CV»; el secundario solo se activa cuando exista un CV publicado y autorizado |
| 4 | Escena de red | Aportar contexto técnico y personalidad visual | SVG isométrico con servidores, nube y satélites; se mantiene legible y no compite con el texto |
| 5 | «Sobre mí» | Ampliar la presentación personal | Etiqueta numerada, título y texto validado; sin datos biográficos sin respaldo |
| 6 | Trayectoria | Mostrar la línea de tiempo profesional | Cronología clara y escaneable; fechas, cargos y organizaciones pendientes de validación |
| 7 | Presente en Optima Tech | Explicar el rol actual y el contexto corporativo | Separación visual y textual entre afirmaciones de la empresa y alcance individual |
| 8 | Especialidades | Mostrar los ocho servicios con ancla propia | El bloque destacado de harness conserva su patrón; los demás servicios reutilizan esa composición en capítulos separados por reglas, con oferta breve, ejemplo, CTA a contacto y tres filas de capacidades desplegables con `<details>`/`<summary>`; sin porcentajes, barras de progreso ni métricas inventadas |
| 9 | Ecosistema tecnológico | Agrupar herramientas y tecnologías | Lista por ámbito donde cada fila es un disclosure nativo con explicación técnica propia; la mención no implica certificación ni nivel |
| 10 | Formación y certificaciones | Respaldar credenciales | Solo formación y certificaciones verificadas; sin insignias ni sellos sin evidencia |
| 11 | CTA de contacto | Facilitar el siguiente paso | Llamada a contactar y derivación comercial a Optima Tech según el canal definido |
| 12 | Contacto y CV | Cerrar con vías concretas | Canales validados, enlaces sociales y descarga de CV cuando exista el archivo |

El orden es una propuesta de wireframe para la revisión de diseño; no existen componentes implementados. El modo claro deberá reproducir la misma jerarquía y contraste que el modo oscuro.

## 6. Interacciones y movimiento

- **Navegación:** barra fija con fondo translúcido; los enlaces llevan a las secciones o páginas correspondientes. Debe conservar legibilidad sobre contenido desplazado.
- **Estados:** hover, foco y activo diferenciados en enlaces, botones, chips, disclosures y tarjetas, con foco visible para teclado.
- **Disclosures nativos:** las filas de capacidades de cada servicio y las tecnologías usan `<details>`/`<summary>`; toda la fila es clicable, el indicador en forma de chevrón cambia con `[open]` y el contenido abierto permanece en el flujo normal sin superponerse. Funcionan con clic, Enter, Espacio y toque, sin JavaScript.
- **Acciones reales:** la foto de «Sobre mí» abre el perfil de GitHub con nombre accesible descriptivo; los chips técnicos llevan a `#tecnologias`; el rol del hero lleva a `#experiencia`; cada servicio mantiene su CTA a `#contacto`. Las decoraciones y el texto plano no reciben interacción falsa.
- **CTA:** «Ver trayectoria» conduce a la trayectoria; «Descargar CV» solo debe existir como descarga real cuando el archivo esté disponible; «Contacto» conduce a la sección o página de contacto.
- **Escena de red:** el prototipo es estático. Si la implementación incorpora movimiento ambiental en los puntos de pulso o rutas, debe ser discreto, no bloquear la lectura y ejecutarse sin JavaScript inicial.
- **Movimiento reducido:** con `prefers-reduced-motion: reduce` se desactivan animaciones y transiciones no esenciales; la página sigue siendo completa y comprensible.
- **Sin JavaScript inicial:** las interacciones de V1 deben resolverse con HTML y CSS; en móvil, la navegación debe ser utilizable sin scripts.

## 7. Comportamiento responsive

Los puntos de quiebre definitivos se definirán en la revisión de diseño. El comportamiento esperado es:

| Contexto | Comportamiento |
|----------|----------------|
| Escritorio | Hero en dos columnas: texto a la izquierda y escena de red a la derecha; navegación horizontal completa; bloques posteriores con ancho de lectura controlado |
| Tableta | Se preserva la jerarquía; la escena puede reducirse o pasar debajo del texto si deja de ser legible; navegación compacta sin perder accesibilidad |
| Móvil | Una sola columna; texto y CTA primero; escena escalada, simplificada o reubicada debajo del hero sin provocar desplazamiento horizontal; navegación en varios renglones o menú CSS accesible sin JavaScript |

La escena SVG es un apoyo visual: en pantallas pequeñas no debe sacrificar el tamaño de lectura ni la facilidad de pulsación de los controles.

## 8. Accesibilidad

La implementación deberá considerar, como mínimo:

- **Estructura semántica:** HTML5 con landmarks, jerarquía de encabezados coherente y un único título principal por página.
- **Teclado:** todos los enlaces, botones, chips y `<summary>` deben ser operables sin ratón, con orden lógico, foco visible y objetivos táctiles de al menos 44 px.
- **Saltar al contenido:** enlace de salto al inicio del contenido principal.
- **SVG:** el prototipo ya declara título y descripción; en el sitio, la escena decorativa o informativa debe tener alternativa textual adecuada y no ser la única fuente de información esencial.
- **Contraste y color:** verificar contraste de texto y controles en tema oscuro y claro; no transmitir estado únicamente por color.
- **Movimiento:** respetar `prefers-reduced-motion`; evitar destellos y animaciones invasivas.
- **Contenido:** textos legibles, enlaces descriptivos, mensajes de error y estados claros; el CV descargable debe ser accesible.
- **Idioma:** `lang="es-CL"` en las páginas en español.

El cumplimiento de criterios concretos de accesibilidad se verificará durante la fase de validación; no se declara cumplimiento anticipado.

## 9. Reglas de honestidad visual

- **Sin porcentajes falsos:** no se muestran barras de dominio, porcentajes de habilidad ni escalas inventadas.
- **Sin proyectos destacados:** no hay tarjetas, listados, marcadores de posición ni espacios reservados para proyectos en V1 ni en el prototipo.
- **Sin métricas sin evidencia:** las cifras corporativas de Optima Tech se atribuyen a la empresa y no se presentan como logros personales.
- **Sin certificaciones supuestas:** la mención de CCNA u otras tecnologías en el perfil no se representa como certificación formal.
- **Sin enlaces ficticios:** los CTA del prototipo son visuales; en el sitio solo se enlazará lo que exista y esté autorizado.

## 10. Límites del prototipo y aprobación pendiente

El prototipo cubre **cabecera, hero e inicio de «Sobre mí»** como dirección visual. No constituye una maqueta completa de todas las páginas, no implementa el modo claro y no demuestra responsive, accesibilidad ni rendimiento del sitio real. La revisión visual y la aprobación explícita del titular son una compuerta previa al desarrollo, según la [hoja de ruta](./04-hoja-de-ruta.md).
