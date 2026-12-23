# 04 — Hoja de ruta

Esta hoja de ruta ordena el paso de la planificación a la publicación en fases con compuertas explícitas. El estado vigente se registra en el [README](../README.md) y en la [arquitectura y despliegue](./03-arquitectura-y-despliegue.md); las notas históricas de este documento conservan las compuertas originales.

> **Nota de estado — personalización local en curso.** Sobre la primera versión local se incorporó copy personalizado, el avatar público de GitHub, el botón de WhatsApp, el sitio y el correo de Optima Tech, un servicio destacado de harness agénticos antes de las seis especialidades, y la cronología de cuatro roles aportada por el titular desde su exportación de LinkedIn. El tema visual se implementó en blanco y azul oscuro. El titular autorizó esos datos solo para el sitio local; no hubo envíos, interacción con URLs de contacto reales, configuración remota ni publicación. Las comprobaciones de navegador fueron locales y headless, por lo que no sustituyen una validación en dispositivos reales.
>
> **Nota de estado — primera versión local en desarrollo.** El titular aprobó el diseño y autorizó iniciar el desarrollo. La Fase 2 ya cuenta con una primera versión local en este directorio (generador Rust, contenido TOML, plantillas, estilos, recursos y pruebas), sin CI/CD, sin proyecto de Cloudflare Pages, sin cambios de DNS y sin publicación. Cuando el desarrollo esté listo, el despliegue a Cloudflare Pages se hará con la cuenta **personal** del titular: el titular iniciará sesión personalmente en Cloudflare con el correo de su cuenta personal, que indicará directamente en ese momento; el correo y las credenciales no se guardan en el repositorio.

> **Nota de estado — publicación en curso (23 de diciembre de 2026).** El titular autorizó ejecutar la publicación. El repositorio público `lufecito/portfolio` y los workflows de GitHub Actions ya están creados. Cloudflare Pages, los secretos y el DNS siguen pendientes de la autenticación personal en `fontecilla.ilich@gmail.com` y de la delegación manual en NIC Chile.

## 1. Resumen de fases

| Fase | Objetivo | Entregable principal | Compuerta de salida | Estado |
|------|----------|----------------------|---------------------|--------|
| 0. Planificación | Reunir decisiones, contenidos y dirección visual | Dossier y prototipo | Aprobaciones de contenido y diseño | Documentación base reunida; aprobaciones pendientes |
| 1. Contenido y revisión visual | Completar y validar textos, datos, permisos y diseño | Contenido validado y diseño aprobado | Aprobación explícita de contenido y revisión visual | Pendiente |
| 2. Desarrollo V1 | Implementar el sitio estático | Generador, plantillas, estilos, contenido TOML y CI | Autorización explícita para desarrollar | En curso: primera versión implementada y publicada en GitHub; CI/CD creado; falta configuración de Cloudflare |
| 3. Validación | Comprobar calidad, seguridad, accesibilidad y rendimiento | Informe de verificación con evidencia | Resultados conformes y correcciones aplicadas | No iniciado |
| 4. Publicación | Poner el sitio en producción | Sitio en Cloudflare Pages con dominio y TLS operativos | Permiso explícito de publicación | En curso: autorización dada; Cloudflare y DNS pendientes |
| 5. V1.1 | Ampliar alcance tras el lanzamiento | Bilingüe, blog, casos anonimizados y analítica | Aprobación separada | No planificada en detalle |
| 6. V2 opcional | Explorar capacidades interactivas | Diagramas, demos, documentación pública y asistente | Evaluación y aprobación separadas | Opcional, sin compromiso |

## 2. Fase 0 — Planificación

**Alcance:** definir identidad, propósito, audiencia, áreas de especialidad, mapa de páginas, dirección visual, arquitectura estática, flujo de despliegue y fases futuras.

**Estado:**

- [x] Dossier de planificación redactado y organizado en esta carpeta
- [x] Prototipo visual estático copiado sin modificaciones
- [x] Decisiones de stack y publicación registradas
- [x] Exclusión de proyectos destacados en V1 registrada
- [ ] Contenido validado por el titular
- [ ] Diseño revisado y aprobado

La fase 0 no autoriza por sí sola a iniciar la fase 2.

## 3. Fase 1 — Contenido y revisión visual

### Contenido pendiente

El CV, las evidencias y los datos del titular deben obtenerse y validarse antes de escribir la versión publicable:

- [ ] CV final y decisión sobre su formato y publicación en `/cv`
- [x] Trayectoria profesional: cuatro roles, organizaciones, fechas y responsabilidades aportados por el titular desde su exportación de LinkedIn
- [ ] Estudios y certificaciones formales, con evidencia
- [x] Datos de LinkedIn para la trayectoria: aportados por el titular; otros datos del perfil siguen pendientes
- [ ] Métricas personales, solo si el titular decide incluirlas, con evidencia y permiso
- [ ] Fotografía y permisos de uso de imagen y datos personales
- [ ] Canal de contacto general y canal comercial a través de Optima Tech
- [ ] Revisión de vigencia y redacción de las afirmaciones corporativas de Optima Tech
- [ ] Revisión editorial final en español

### Revisión visual

- [ ] Revisión del prototipo de cabecera, hero e inicio de «Sobre mí»
- [x] Validación local de la paleta blanca y azul oscuro y del contraste
- [x] Tema claro único implementado (blanco y azul oscuro, sin variante oscura)
- [ ] Validación de tipografías locales propuestas, incluida Space Grotesk si se mantiene
- [ ] Revisión de la escena SVG y de su comportamiento responsive
- [ ] Revisión de la secuencia de bloques, CTA y estados
- [ ] Verificación de ausencia de porcentajes falsos, proyectos destacados y métricas sin respaldo

### Compuerta 1

La revisión visual se realiza **primero**. Solo después de que el titular apruebe explícitamente contenido y diseño se pasa al desarrollo. Un comentario o ajuste no equivale a autorización de implementación.

## 4. Fase 2 — Desarrollo V1

**Requisito de entrada:** aprobación explícita de contenido y diseño y autorización expresa para desarrollar.

**Alcance de V1:**

- Generador estático minimalista en Rust; HTML5 semántico y CSS; sin JavaScript inicial, servidor de ejecución, WASM ni base de datos.
- Contenido en TOML para perfil, experiencia, formación, certificaciones y tecnologías.
- Páginas y bloques definidos en la [estrategia de contenidos](./01-estrategia-y-contenidos.md): inicio, sobre mí, experiencia, Optima Tech, especialidades, ecosistema tecnológico, formación y certificaciones, contacto y CV.
- Recursos locales: SVG, fuentes, imágenes, iconos y documentos.
- SEO técnico con `sitemap.xml`, `robots.txt`, metadatos y validación de enlaces internos.
- Cabeceras de seguridad y redirecciones según la [arquitectura](./03-arquitectura-y-despliegue.md).
- Pruebas automatizadas y flujos de integración y despliegue.

**Fuera de V1:** blog, versión en inglés, integración con GitHub, analítica, casos de éxito, proyectos destacados, diagramas interactivos, demos, documentación pública de proyectos y asistente. Estas capacidades pertenecen a fases posteriores.

### Estado de la primera versión local

El titular aprobó el diseño y autorizó iniciar el desarrollo. La primera entrega local incluye:

- [x] Generador estático en Rust con contenido en `content/site.toml`, plantillas HTML y validación antes de escribir.
- [x] Página de inicio única con navegación por anclas: Sobre mí, Experiencia (rol actual en Optima Tech y cronología de cuatro roles aportada por el titular), Especialidades, Tecnologías y Contacto.
- [x] Hero fiel al prototipo con la escena de red original extraída a `public/images/hero-network.svg`, favicon vectorial y CSS local sin JavaScript ni recursos externos.
- [x] SEO técnico: `lang="es-CL"`, título, descripción, `canonical`, Open Graph básico, `sitemap.xml` y `robots.txt`.
- [x] Pruebas de integración del generador y del resultado generado, más pruebas unitarias.
- [x] Salida lista para abrir en `dist/`, con rutas relativas.
- [ ] Flujos de GitHub Actions (`ci.yml`, `deploy.yml`).
- [ ] Cabeceras de seguridad y redirecciones (`public/_headers`, `public/_redirects`).
- [ ] Contenido pendiente de validación (CV, canal de contacto general, formación y certificaciones) y permiso explícito de publicación.
- [ ] Autenticación personal del titular en Cloudflare Pages con su cuenta personal cuando el desarrollo esté listo; sin credenciales en el repositorio.

**Criterios de cierre:**

- [ ] El generador construye el sitio de forma reproducible
- [ ] Todas las páginas y enlaces internos resuelven
- [ ] No se carga JavaScript inicial ni recursos externos
- [ ] Las pruebas del generador y del resultado pasan
- [ ] Las cabeceras de seguridad están definidas y comprobadas
- [ ] El contenido publicado corresponde al aprobado y tiene respaldo en evidencias

## 5. Fase 3 — Validación

**Requisito de entrada:** implementación V1 terminada y disponible para pruebas.

| Área | Comprobaciones mínimas |
|------|------------------------|
| Construcción y pruebas | Suite de pruebas, construcción limpia, validación de HTML y de enlaces internos |
| Contenido y permisos | Textos aprobados, CV disponible si está enlazado, cifras con evidencia y permisos registrados |
| Accesibilidad | Teclado, foco visible, jerarquía de encabezados, contraste, texto alternativo del SVG, movimiento reducido y revisión con tecnologías de apoyo |
| Rendimiento | Medición de las metas de la sección 8 y del cumplimiento del presupuesto de recursos |
| Seguridad | Revisión de cabeceras, CSP, ausencia de scripts externos, HTTPS y redirección |
| Responsive | Revisión en móvil, tableta y escritorio, sin desbordamiento horizontal |
| Navegación y SEO | Rutas canónicas, `sitemap.xml`, `robots.txt`, títulos y descripciones |

**Compuerta 3:** los resultados de validación se documentan con evidencia. Cualquier fallo requerido debe corregirse antes de pedir permiso de publicación.

## 6. Fase 4 — Publicación

**Requisito de entrada:** validación conforme y **permiso explícito de publicación**.

Checklist previo:

- [ ] Autorización del titular para crear o configurar el repositorio y los flujos de CI/CD
- [ ] Proyecto de Cloudflare Pages y secreto con privilegios mínimos disponibles
- [ ] Revisión de la zona DNS actual y respaldo de registros, incluidos los de correo
- [ ] Autorización del titular para delegar los nameservers a Cloudflare
- [ ] Compilación y carga de `dist/` mediante el flujo de GitHub Actions acordado
- [ ] Dominios personalizados `luisfontecilla.cl` y `www.luisfontecilla.cl` asociados a Pages
- [ ] Universal SSL activo y HTTPS funcionando en ambos nombres
- [ ] Redirección 301 de `www.luisfontecilla.cl` a `https://luisfontecilla.cl`
- [ ] Correo y demás servicios preservados funcionando después de la delegación
- [ ] Verificación posterior: contenido, cabeceras, TLS, redirecciones, CV y páginas principales

**Reversión:** si una publicación introduce un problema, se corrige mediante un nuevo cambio en `main`; un cambio revertido en `main` vuelve a pasar por integración y despliegue. No se publica directamente desde otra rama.

## 7. Fase 5 — V1.1

Alcance previsto después de V1, sujeto a aprobación separada, contenidos y validación:

| Capacidad | Alcance |
|-----------|---------|
| Versión en español e inglés | Traducción y rutas de idioma por definir |
| Blog | Categorías de infraestructura, DevOps, ciberseguridad, automatización e inteligencia artificial |
| Integración con GitHub | Alcance y condiciones por definir; sin exponer datos no públicos |
| Casos anonimizados | Casos de éxito con los criterios de problema, rol personal, arquitectura, solución, impacto medido, evidencia y permiso; anonimización cuando corresponda |
| Credenciales verificadas | Publicación de certificaciones solo tras comprobar evidencia |
| Analítica respetuosa de la privacidad | Medición agregada y mínima; revisión de privacidad y consentimiento si corresponde |

Ninguna de estas capacidades forma parte de V1 ni autoriza a mencionar proyectos o clientes.

## 8. Fase 6 — V2 opcional

Exploración futura, sin compromiso de implementación ni de plazos:

- Diagramas de arquitectura interactivos.
- Demos técnicas.
- Documentación pública de proyectos.
- Asistente basado **únicamente en datos públicos aprobados**.

Cada capacidad requiere evaluación propia, aprobación expresa y verificación de que no expone datos privados, de clientes ni contenido sin permiso. El asistente no debe usar información interna, confidencial ni no aprobada.

## 9. Metas de rendimiento

Las siguientes son **metas de diseño, no resultados medidos**. Cualquier medición real deberá reportar entorno, método y fecha.

| Métrica | Meta | Estado |
|---------|------|--------|
| Lighthouse, Rendimiento | 100 | Objetivo no medido |
| Lighthouse, Accesibilidad | 100 | Objetivo no medido |
| Lighthouse, Buenas prácticas | 100 | Objetivo no medido |
| Lighthouse, SEO | 100 | Objetivo no medido |
| JavaScript inicial | 0 KB | Objetivo de arquitectura |
| HTML comprimido | Menos de 30 KB por página | Objetivo no medido |
| CSS comprimido | Menos de 30 KB | Objetivo no medido |
| LCP | Menos de 1,5 s | Objetivo no medido |
| CLS | Menos de 0,1 | Objetivo no medido |

La meta de JavaScript inicial es coherente con la decisión de no incluir JavaScript en V1. Las animaciones ambientales y otros comportamientos deberán resolverse sin comprometerla.

## 10. Aprobaciones y límites de ejecución

| Materia | Estado | Responsable de autorizar |
|---------|--------|--------------------------|
| Contenido y datos personales | Pendiente | Titular |
| Diseño visual y tema claro | Implementación local en blanco y azul oscuro; aprobación final y validación en dispositivos reales pendientes | Titular |
| Implementación V1 | Autorizada; primera versión publicada en GitHub | Titular |
| Creación de repositorio, cuentas, proyectos o secretos | Repositorio y workflows autorizados y creados; secretos de Cloudflare pendientes | Titular |
| Delegación de DNS y cambios en NIC Chile o Cloudflare | Administración con la cuenta personal autorizada; autenticación y cambio manual en NIC Chile pendientes | Titular |
| Publicación | Autorizada; pendiente de completar Cloudflare y DNS | Titular |
| V1.1 y V2 | No autorizadas | Titular, con evaluación separada |

La configuración remota comenzó: el repositorio GitHub y los workflows están creados. No se ha autenticado Cloudflare, no se ha creado el proyecto de Pages, no se han cargado secretos, no se ha modificado DNS y no se ha publicado el sitio. La delegación en NIC Chile será manual del titular.

Para revisar el detalle de cada decisión, consultar el [README](../README.md), la [estrategia y contenidos](./01-estrategia-y-contenidos.md), el [diseño visual](./02-diseno-visual.md) y la [arquitectura y despliegue](./03-arquitectura-y-despliegue.md).
