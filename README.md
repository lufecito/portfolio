# Portafolio profesional de Luis Fontecilla

Sitio personal y profesional de **Luis Fontecilla**, profesional de TI en **Santiago, Chile**, con domicilio previsto en **luisfontecilla.cl**. La primera versión está implementada y publicada en GitHub: un generador estático en Rust convierte contenido TOML y plantillas HTML en una página HTML/CSS sin JavaScript dentro de `dist/`. El tema visual es blanco y azul oscuro; «Experiencia» incluye una cronología de cinco roles aportada por el titular.

> **Etapa del proyecto: primera versión publicada en GitHub; despliegue pendiente.** El código y el sitio generado están versionados en `https://github.com/lufecito/portfolio`, con `main` como rama de producción. Los flujos `.github/workflows/ci.yml` y `.github/workflows/deploy.yml` están creados. Falta autenticar la cuenta personal de Cloudflare, crear el proyecto de Pages, configurar los secretos del repositorio, conectar el dominio y delegar los DNS desde NIC Chile. El proyecto no guarda credenciales ni secretos.

## Inicio rápido

Requisitos: Rust estable con Cargo (por ejemplo, mediante `rustup`). No se necesita Node, npm, Python ni ningún servidor en tiempo de ejecución.

1. **Generar el sitio:** `cargo run --release --locked` escribe la salida en `dist/` y termina con `site: generated ./dist`.
2. **Abrirlo:** abre `dist/index.html` directamente en el navegador (`file://` funciona porque todos los recursos son rutas relativas). Si prefieres servirlo por HTTP local: `python3 -m http.server 8000 --directory dist` y visita `http://localhost:8000`.
3. **Verificar:** `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` y `cargo test --locked`.

El generador también acepta `--root <DIR>` (por defecto el directorio actual) y `--output <DIR>` (por defecto `<root>/dist`). `site --help` muestra el uso.

## Estructura del repositorio

| Ruta | Propósito |
|------|-----------|
| `content/site.toml` | Contenido público editable: perfil, enlaces, experiencia, especialidades, tecnologías y contacto. |
| `templates/layouts/base.html` | Documento HTML base: metadatos, estilos, cabecera, contenido principal y pie. |
| `templates/pages/index.html` | Bloques de la página de inicio. |
| `templates/components/` | Cabecera, pie y componentes repetibles (tarjetas, tecnologías, ítems de lista). |
| `templates/components/legal.html` | Disclosures nativos de «Términos y condiciones» y «Política de privacidad» dentro del pie. |
| `templates/components/experience.html` | Cronología profesional en orden inverso dentro de «Experiencia». |
| `public/css/site.css` | Hoja de estilos completa del sitio, en blanco y azul oscuro. |
| `public/images/hero-network.svg` | Escena de red extraída del prototipo original (geometría y definiciones que usa), recoloreada en azul oscuro sobre blanco. |
| `public/images/luis-fontecilla.webp` | Retrato cuadrado de 256 × 256 px obtenido del avatar público de GitHub del titular, optimizado y sin metadatos. |
| `public/icons/favicon.svg` | Monograma LF. como favicon vectorial. |
| `src/` | Generador Rust: `main.rs` (CLI), `builder.rs` (construcción), `content.rs` (TOML y validación), `renderer.rs` (plantillas y escapado), `seo.rs` (sitemap y robots). |
| `tests/site.rs` | Pruebas de integración del generador y del sitio generado. |
| `dist/` | Salida generada. No se edita a mano: se regenera y se mantiene versionada para que las pruebas comprueben que coincide con una construcción limpia. |
| `docs/` | Dossier de planificación (se conserva completo). |
| `luisfontecilla-concepto.svg` | Prototipo visual original, sin cambios (conserva la paleta oscura histórica). |

## Qué incluye esta primera versión

- **Una sola página** con navegación por anclas: héroe, `Sobre mí`, `Experiencia`, `Especialidades`, `Tecnologías` y `Conversemos`, más pie con enlaces.
- **Hero fiel a «Engineering Premium»**: lienzo blanco, tinta azul oscuro `#0B1F33`, acento azul `#1C4E80`, indicador de estado azul oscuro, monograma LF., tipografía protagonista en dos líneas «Luis / Fontecilla.», CTAs, enlaces sociales, ubicación y la escena isométrica original extraída del prototipo y recoloreada en azul oscuro sobre blanco. El prototipo `luisfontecilla-concepto.svg` se conserva intacto con su paleta oscura histórica.
- **Contenido aprobado**: rol declarado «Ingeniero en Optima Tech», ocho servicios y trece tecnologías (incluidas «Microservicios», «Ansible» y «Rust»). No hay proyectos destacados, blog, CV ni certificaciones inventadas.
- **Identidad en «Sobre mí»**: avatar local tomado del perfil público de GitHub que enlaza al perfil con nombre accesible descriptivo, saludo «Hola, soy Luis Fontecilla» junto al retrato en el bloque de autor, sin título de sección, enlace al handle `@lufecito` y una fila de nueve chips técnicos enlazados a `#tecnologias` (incluidos Ansible y Rust). La sección conserva un nombre accesible propio («Sobre mí») y la biografía enlaza la experiencia con la trayectoria desde 2018 y el diagnóstico de fallas en terreno.
- **Trayectoria en «Experiencia»**: cronología en orden inverso con Grupo de Soporte Informático Optima Tech SpA (Network & Infrastructure Engineer, junio de 2026 – actualidad), Telefónica Chile S.A. (Especialista Técnico Senior), Zener Austral Ltda. (Técnico Servicios Privados), Fontecilla Telecom E.I.R.L. (Fundador, noviembre de 2019 – noviembre de 2020) y Mi Fibra / Makronet (Técnico de redes), con fechas, ubicaciones y solo las responsabilidades aportadas por el titular. Enlaza al detalle del rol actual y al perfil de LinkedIn; no publica el archivo de exportación ni correos personales.
- **Especialidades como capítulos de servicio**: el bloque destacado de harness agénticos a medida para empresas conserva su copy aprobado y su prominencia; lo siguen DevOps, Infraestructura y Networking, Páginas web, Aplicaciones con backend, Cloud & Administration, Systems Engineering y Cybersecurity. Cada artículo tiene id de ancla, oferta técnica breve, ejemplo ilustrativo, CTA a `#contacto` y tres filas de capacidades con `<details>`/`<summary>` nativos que revelan explicaciones técnicas al pulsar o con teclado, sin JavaScript. «Microservicios» es un summary visible dentro de Aplicaciones con backend.
- **Tecnologías y enlaces accionables**: cada tecnología del ecosistema es un `<details>` nativo con copy propio; el rol del hero y los chips técnicos enlazan a secciones internas; las filas de capacidades y las tecnologías comparten el mismo fragmento de disclosure accesible.
- **CTA reales**: «Ver trayectoria» lleva a `#experiencia`; «Conversemos» lleva a `#contacto`. Los enlaces externos son únicamente GitHub, LinkedIn, Optima Tech y el botón de WhatsApp (`https://wa.me/56958824271`); los enlaces de correo se limitan a `mailto:lfontecilla@optimatech.cl` en «Experiencia».
- **Sin etiquetas pequeñas**: «Experiencia», «Especialidades», «Tecnologías» y el bloque de contacto («Hablemos») muestran solo su encabezado principal; «Sobre mí» abre directo con el retrato y el saludo. Ninguna sección lleva una etiqueta pequeña encima, y «Sobre mí» y «Tecnologías» conservan su nombre en la navegación y sus anclas. Los canales de contacto muestran solo su título accionable, sin rótulos previos.
- **Legales en el pie**: dos disclosures nativos independientes, «Términos y condiciones» y «Política de privacidad», con indicador visual propio, operables por teclado y puntero, sin JavaScript. Los textos describen el portafolio, distinguen el rol en Optima Tech del sitio, explican el alcance de los servicios, el contenido y las marcas, los sitios externos y el tratamiento de datos técnicos del alojamiento y de la información enviada voluntariamente. No prometen cumplimiento normativo ni fechas; los enlaces sobre derechos apuntan a `#contacto` y `#rol-actual`.
- **SEO técnico**: `lang="es-CL"`, título, descripción, `canonical`, Open Graph básico, favicon, `sitemap.xml` y `robots.txt` con el dominio canónico `https://luisfontecilla.cl`.
- **Accesibilidad y movimiento**: HTML semántico, un solo `h1`, jerarquía de encabezados lógica, enlace «Saltar al contenido», foco visible, iconos decorativos ocultos a tecnologías de apoyo, `prefers-reduced-motion` respetado y navegación móvil sin JavaScript.
- **Sin JavaScript ni recursos externos**: 0 KB de JS, sin fuentes descargadas, sin imágenes remotas; las pilas tipográficas usan fuentes locales si están instaladas y alternativas del sistema.

## Editar contenido y volver a generar

1. Cambia los textos en `content/site.toml`. El generador rechaza claves desconocidas, campos vacíos y URLs que no sean `https://` absolutas. `profile.about_heading` es un campo heredado opcional: se acepta si existe en un TOML anterior y se valida que no esté vacío, pero ya no se renderiza; el contenido actual puede omitirlo. Los campos `label` y `status` de `[experience]`, `label` de `[specializations]`, `[technologies]` y `[contact]`, `profile.about_label` y los títulos `linkedin_title` y `optima_title` de `[contact]` siguen siendo obligatorios en el esquema actual y se conservan por compatibilidad, pero las plantillas ya no los renderizan. En `[[specializations.items]]` los campos opcionales `id`, `example`, `cta`, `featured` y `parts` amplían cada servicio; en `[[technologies.items]]` el campo opcional `detail` agrega su explicación desplegable. Un TOML anterior sin esos campos sigue generando el sitio sin controles vacíos: los servicios conservan título y descripción, y las tecnologías reciben un detalle de respaldo.
2. Si hace falta, ajusta las plantillas en `templates/`. Los valores `{{ clave }}` se escapan automáticamente; `{{{ clave }}}` solo se usa para fragmentos HTML ya renderizados por el generador.
3. Ejecuta `cargo run --release --locked` y confirma que `dist/` cambió como esperabas.
4. Ejecuta `cargo test --locked`: una de las pruebas falla si `dist/` no coincide con una construcción limpia.

El generador lee, renderiza y valida todo en memoria antes de escribir; solo escribe los archivos previstos dentro de la salida y nunca borra directorios ni archivos ajenos.

## Pruebas y verificación

- `cargo test --locked --test site` ejecuta las pruebas de integración: archivos publicados, metadatos, jerarquía de encabezados, anclas internas, enlaces externos aprobados, recursos locales, ausencia de scripts, contenido aprobado y prohibido, etiquetas de sección únicas, disclosures legales del pie, capítulos de servicio y disclosures con copy distinto, foto y chips accionables, SVG del héroe, favicon, sitemap, robots y comportamiento del generador (determinismo, escapado de campos opcionales, compatibilidad con TOML anterior sin controles vacíos, validación y preservación de archivos ajenos).
- `cargo test --locked` ejecuta además las pruebas unitarias del renderizador, del contenido, de SEO y de la CLI.
- Validación XML de los SVG: `xmllint --noout dist/images/hero-network.svg dist/icons/favicon.svg`.
- La salida se puede abrir en un navegador local con un perfil temporal aislado para revisar escritorio y móvil sin red.

## Límites conocidos de esta fase

- **Contenido pendiente:** CV, formación y certificaciones formales, y métricas personales. Hasta que existan y estén autorizados no se enlazan ni se muestran.
- **Datos de contacto publicados:** el botón de WhatsApp, el correo de Optima Tech y el avatar de GitHub fueron autorizados por el titular para el sitio; el sitio no envía mensajes, correos ni consultas. El perfil de LinkedIn sigue sin poder relevarse directamente (HTTP 999); la cronología de «Experiencia» proviene de una exportación aportada por el titular.
- **Verificación local:** las comprobaciones de navegador se hicieron con un Chromium headless sin perfil real, sin tráfico externo y sobre `file://`; no se probaron envíos reales de WhatsApp ni de correo.
- **Fuera de alcance:** proyectos destacados, casos de éxito, blog, versión en inglés, modo oscuro alternativo, modo bilingüe, analítica y asistente.
- **Despliegue pendiente:** los flujos de CI y despliegue ya están versionados en `.github/workflows/`; faltan la autenticación personal en Cloudflare, los secretos `CLOUDFLARE_API_TOKEN` y `CLOUDFLARE_ACCOUNT_ID`, el proyecto de Pages, la conexión del dominio y la validación de DNS/TLS. `public/_headers` y `public/_redirects` todavía no se han definido.
- **Textos legales antes de desplegar:** «Términos y condiciones» y «Política de privacidad» son textos informativos breves basados solo en el comportamiento verificado del sitio local; no nombran un proveedor de alojamiento real ni afirman cumplimiento de una norma o legislación concreta. Antes de publicar, el titular debe confirmar qué registros de acceso técnico conserva el alojamiento elegido y por cuánto tiempo, revisar el canal de contacto y las operaciones de privacidad descritas (incluidos WhatsApp, LinkedIn, Optima Tech y el correo corporativo), y validar la redacción final. El texto público no contiene marcadores de posición legales; cualquier ajuste debe hacerse en `templates/components/legal.html` y regenerarse.
- **Tipografías:** no se descargan Space Grotesk, Aptos, Inter ni JetBrains Mono. Los títulos y las etiquetas de sección usan una pila encabezada por Aptos, con Noto Sans y alternativas locales del sistema; el texto corrido usa Inter, los metadatos técnicos JetBrains Mono y la marca y el botón de WhatsApp conservan Space Grotesk. Las fuentes se usan si están instaladas localmente; si no, se aplican las alternativas.
- El prototipo decía «Ingeniero TI Senior»; la versión implementada usa «Redes, Linux y cloud · Santiago, Chile» como subtítulo y «Ingeniero en Optima Tech» como rol, conforme al contenido declarado y aprobado.

## Prototipo visual

![Prototipo visual de la portada: navegación, presentación de Luis Fontecilla, escena isométrica de red y comienzo de la sección Sobre mí](./luisfontecilla-concepto.svg)

[Abrir el prototipo en el navegador](./luisfontecilla-concepto.svg)

- **Formato:** SVG autocontenido de **2040 × 1360 px** (proporción 3:2; `viewBox` 1530 × 1020).
- **Contenido:** barra superior, hero con presentación y llamadas a la acción, escena isométrica de arquitectura de red y comienzo de la sección «Sobre mí».
- **Naturaleza:** maqueta estática, sin scripts, animaciones ni recursos externos. Los enlaces y botones son visuales y no tienen comportamiento. No es una aceptación del diseño final. El prototipo conserva la paleta oscura histórica; el sitio implementado usa un tema claro blanco y azul oscuro con la misma composición.
- **Fuente:** el archivo es una copia idéntica byte a byte del original de trabajo, conservado sin cambios.
- La escena del héroe implementada (`public/images/hero-network.svg`) se extrajo de este prototipo sin redibujarla: conserva el grupo `hero-network-scene`, el halo, la trama de puntos, los `id` y todas las rutas y geometrías; solo cambió la paleta a tinta azul oscuro y rellenos claros sobre blanco, con un `viewBox` propio que contiene toda su geometría.

## Documentos del dossier

| Documento | Qué resuelve |
|-----------|--------------|
| [01 — Estrategia y contenidos](./docs/01-estrategia-y-contenidos.md) | Posicionamiento, público y CTA, fuentes, perfil, áreas de especialidad, tecnologías, mapa de páginas V1, criterios de casos de éxito y borradores en primera persona. |
| [02 — Diseño visual](./docs/02-diseno-visual.md) | Dossier histórico de la dirección «Engineering Premium», paleta oscura del prototipo, tipografías, lectura del prototipo, secuencia de bloques, interacciones, responsive y accesibilidad. El tema implementado es blanco y azul oscuro. |
| [03 — Arquitectura y despliegue](./docs/03-arquitectura-y-despliegue.md) | Generador estático en Rust, HTML/CSS sin JavaScript inicial, estructura propuesta del repositorio, CI/CD con GitHub Actions, Cloudflare Pages, dominio, DNS, TLS y cabeceras de seguridad. |
| [04 — Hoja de ruta](./docs/04-hoja-de-ruta.md) | Fases con compuertas de aprobación, alcance de V1, V1.1 y V2 opcional, metas de rendimiento, estado de las autorizaciones y nota de estado de la primera versión local. |

## Decisiones vigentes

| Área | Decisión registrada |
|------|---------------------|
| Identidad | Luis Fontecilla, Santiago, Chile; dominio previsto `luisfontecilla.cl`, gestionado por el titular en NIC Chile. |
| Ecosistema | Reputación personal y comunidad, oportunidades profesionales y CV, contacto comercial vía Optima Tech, conocimiento open source y técnico. |
| Proyectos destacados | **Excluidos de V1 y del prototipo.** No hay sección, tarjetas, listados, marcadores ni candidatos. Los casos de éxito se definirán más adelante con criterios y permisos. |
| Dirección visual | «Engineering Premium» en blanco y azul oscuro; tema claro único implementado localmente, con la composición original y el prototipo oscuro conservado como archivo histórico. |
| Arquitectura | Generador estático propio y minimalista en Rust, HTML5 semántico y CSS; sin JavaScript inicial, sin servidor en tiempo de ejecución, sin WASM y sin base de datos. |
| Dependencias | `serde` (con `derive`) y `toml`: el parser TOML oficial de Rust; el generador no usa paquetes de frontend. |
| Repositorio y publicación | GitHub público `lufecito/portfolio`; `main` es producción; CI/CD con GitHub Actions; compilación y publicación en Cloudflare Pages mediante Direct Upload de `dist/`. Repositorio y workflows creados; despliegue pendiente de autenticación y configuración de Cloudflare. |
| Autenticación en Cloudflare | Pendiente: la cuenta personal del titular debe autenticarse. Sin credenciales en el repositorio. |
| Dominio y TLS | DNS delegado a Cloudflare para usar el dominio raíz; TLS con Universal SSL; `www` redirige con 301 a `https://luisfontecilla.cl`. Pendiente de configurar. |
| Hoja de ruta | V1 primero; V1.1 y V2 opcional con aprobaciones separadas. GitHub ya publicado; Cloudflare y DNS pendientes. |

## Aprobaciones pendientes

El historial de planificación se conserva en el dossier. Respecto de este estado:

- **Autorizado e iniciado:** implementación local de la primera versión (generador, contenido, plantillas, estilos, recursos y pruebas).
- **Contenido:** CV final, estudios, certificaciones formales y métricas con evidencia. La trayectoria laboral ya proviene de la exportación aportada por el titular; otros datos de LinkedIn siguen pendientes.
- **Identidad y contacto:** el titular autorizó usar su avatar público de GitHub, su número de WhatsApp y su correo de Optima Tech dentro del sitio; cualquier otro uso externo queda pendiente.
- **Contacto comercial:** el sitio deriva a Optima Tech; no se habilitaron formularios, envíos automáticos ni canales adicionales.
- **Diseño:** tema blanco y azul oscuro implementado localmente; tipografías definitivas descargables y validación en dispositivos reales pendientes.
- **Infraestructura:** repositorio y workflows de GitHub Actions creados. Siguen pendientes: secretos de CI/CD, proyecto de Cloudflare Pages, cabeceras/redirecciones, delegación de DNS y publicación. La delegación debe preservar los registros existentes, incluidos los de correo.
- **Publicación:** permiso explícito de lanzamiento ya dado; la publicación efectiva en Cloudflare Pages queda pendiente hasta completar la autenticación personal y la delegación manual en NIC Chile. Después, aprobaciones separadas para V1.1 y V2.

Las decisiones y aprobaciones se detallan en la [hoja de ruta](./docs/04-hoja-de-ruta.md).
