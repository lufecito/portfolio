# 03 — Arquitectura y despliegue

Este documento archiva la arquitectura técnica acordada para el portafolio y el plan de publicación. El sitio está publicado en `https://luisfontecilla.cl` mediante GitHub Actions y Cloudflare Pages; el resto del documento conserva las decisiones y el plan original, con el estado actualizado en la sección 8.

## 1. Decisiones del titular

Estas son las respuestas registradas del titular sobre la tecnología y la publicación:

> «1. Diseñémoslo en Rust 2. HTML/CSS, eficiencia pura 3. Repositorio en Github, todo lo que pase a main es producción 4. Cloudflare Pages 5. Github + Cloudflare Pages 6. Cloudflare, obvio 7. El dominio lo gestiono yo, un NIC.cl con luisfontecilla.cl»

| # | Decisión | Implicación para el plan |
|---|----------|--------------------------|
| 1 | Desarrollarlo en Rust | Generador estático propio y minimalista, ejecutado en tiempo de construcción |
| 2 | HTML/CSS, eficiencia pura | HTML5 semántico y CSS sin JavaScript inicial, sin dependencias de cliente |
| 3 | Repositorio en GitHub; `main` es producción | Integración y publicación condicionadas por la rama principal y sus verificaciones |
| 4 | Cloudflare Pages | Alojamiento estático del directo generado |
| 5 | GitHub + Cloudflare Pages | Compilación en GitHub Actions y carga del resultado a Pages |
| 6 | Cloudflare | DNS, TLS y red perimetral del dominio |
| 7 | Dominio gestionado por el titular en NIC Chile | Alta, renovación y servidores de nombres administrados por el titular; DNS delegado a Cloudflare para el sitio |

## 2. Arquitectura estática propuesta

| Componente | Decisión |
|------------|----------|
| Generador | Programa propio y minimalista en Rust, ejecutado en tiempo de construcción |
| Salida | Sitio estático en HTML5 semántico y CSS |
| JavaScript | **0 KB iniciales**; no se incluye JavaScript en V1 |
| Servidor en tiempo de ejecución | No existe; Cloudflare Pages sirve archivos estáticos |
| WASM | Descartado para V1 |
| Base de datos | No se utiliza |
| Recursos | SVG, fuentes, imágenes, iconos y documentos locales, servidos desde el propio dominio |
| Contenido | Archivos TOML para perfil, experiencia, formación, certificaciones y tecnologías |
| Presentación | Plantillas para layouts, componentes y páginas |
| SEO y rastreo | Metadatos por página, `sitemap.xml`, `robots.txt` y enlaces internos validados |
| Rutas | Mapa tentativo definido en la [estrategia de contenidos](./01-estrategia-y-contenidos.md) |

### Flujo de construcción

1. El generador lee los datos TOML de contenido y las plantillas.
2. Renderiza las páginas HTML5 de V1 y aplica el CSS y los recursos locales.
3. Genera `sitemap.xml`, `robots.txt` y la estructura de salida.
4. Copia los archivos públicos estáticos y los archivos de configuración de Cloudflare Pages (`_headers`, `_redirects`).
5. El resultado queda en `dist/`, que se valida y luego se publica en Cloudflare Pages por Direct Upload.

El generador no se ejecuta en producción: el sitio publicado es únicamente estático.

## 3. Estructura propuesta del repositorio

La siguiente es una **referencia textual de diseño**, no una estructura creada ni un compromiso de nombres internos más allá de lo indicado:

```text
.
├── .github/
│   └── workflows/
│       ├── ci.yml
│       └── deploy.yml
├── src/
│   ├── main.rs
│   ├── builder.rs
│   ├── content.rs
│   ├── renderer.rs
│   └── seo.rs
├── templates/
│   ├── layouts/
│   ├── components/
│   └── pages/
├── content/
├── public/
│   ├── css/
│   ├── fonts/
│   ├── images/
│   ├── icons/
│   ├── documents/
│   ├── _headers
│   └── _redirects
├── tests/
├── dist/
├── Cargo.toml
├── Cargo.lock
├── README.md
└── .gitignore
```

| Ruta | Propósito previsto |
|------|--------------------|
| `.github/workflows/ci.yml` | Verificaciones de integración continua en PR y pushes |
| `.github/workflows/deploy.yml` | Compilación y publicación en Cloudflare Pages tras aceptar cambios en `main` |
| `src/` | Código del generador Rust: arranque, construcción, carga de contenido, renderizado y SEO |
| `templates/` | Plantillas de layouts, componentes y páginas |
| `content/` | Datos TOML de perfil, experiencia, formación, certificaciones y tecnologías, sujetos a validación |
| `public/` | Recursos estáticos locales y archivos de configuración de Pages |
| `public/_headers` | Cabeceras HTTP de seguridad y caché para Cloudflare Pages |
| `public/_redirects` | Redirecciones estáticas que correspondan en Pages |
| `tests/` | Pruebas del generador y del resultado generado |
| `dist/` | Salida generada y artefacto que se publica; no se edita a mano |
| `Cargo.toml`, `Cargo.lock` | Manifiesto y bloqueo de dependencias Rust |
| `README.md`, `.gitignore` | Documentación del repositorio y exclusión de archivos generados o locales |

## 4. Integración y entrega continua

| Etapa | Disparador | Acciones | Resultado |
|-------|------------|----------|-----------|
| Integración | Pull request y push | `fmt`, `lint`, pruebas, construcción y validación del sitio generado | Un fallo impide avanzar |
| Despliegue a producción | Cambios en `main` que superan la integración | Construcción y carga de `dist/` a Cloudflare Pages mediante Direct Upload | Publicación del sitio de producción |
| Cancelación ante fallo | Error en integración, construcción o carga | No se publica una versión defectuosa | La versión anterior permanece |
| Reversión | Nuevo cambio en `main` que revierte o corrige | Repite integración y despliegue | Se restaura la versión anterior mediante la rama principal |

Reglas operativas:

- **`main` es producción.** Todo lo que llega allí pasa por las verificaciones y se publica.
- **Sin despliegue duplicado.** Cloudflare Pages no debe configurar compilación automática desde Git para este proyecto; la única vía de publicación es el flujo de GitHub Actions con Direct Upload de `dist/`.
- **Protección de rama.** Se propone proteger `main` con verificaciones obligatorias para impedir integraciones que no hayan pasado la CI.
- **Por qué GitHub Actions.** La imagen de compilación oficial de Cloudflare Pages no documenta Cargo en la referencia consultada. Por eso se propone compilar en GitHub Actions y subir `dist/`. Esto no afirma que Cloudflare Pages no pueda soportarlo: solo que no está documentado en esa referencia.
- **Secretos.** El token de API de Cloudflare y el identificador de cuenta, si corresponde, se guardan como secretos del repositorio o del entorno de GitHub Actions; nunca en el código, en el repositorio ni en los archivos estáticos.
- **Privilegios mínimos.** El token de Cloudflare debe limitarse al permiso necesario para publicar en Pages; el flujo de trabajo debe usar los permisos mínimos de repositorio.

## 5. Seguridad del sitio

| Control | Plan previsto |
|---------|---------------|
| Sin scripts externos | Todos los recursos son locales; no se cargan scripts, fuentes ni estilos de terceros |
| CSP | `Content-Security-Policy` estricta basada en recursos propios; se probará antes de aplicarla en modo bloqueante |
| Protección contra clickjacking | Restricción de incrustación en marcos mediante `frame-ancestors` o `X-Frame-Options` |
| Permissions Policy | `Permissions-Policy` para deshabilitar funciones del navegador que el sitio no necesita |
| HTTPS | Todo el sitio se sirve por HTTPS |
| Cabeceras | Configuración en `public/_headers`, según el mecanismo documentado de Cloudflare Pages |
| Redirecciones | Configuración en `public/_redirects` cuando el mecanismo de Pages sea el adecuado |
| Validación | Pruebas de regresión, validación de HTML, enlaces internos y cabeceras antes de publicar |

La política CSP concreta y el resto de valores se definirán e inspeccionarán al implementar, considerando que el sitio no carga recursos externos. No se declara cumplimiento de seguridad hasta la validación.

## 6. Dominio, DNS, TLS y redirecciones

| Aspecto | Decisión y estado |
|---------|-------------------|
| Titularidad y registro | El titular gestiona el dominio en NIC Chile, incluida la renovación |
| Servidores de nombres | NIC Chile sigue siendo la interfaz de gestión del dominio; los servidores de nombres se delegaron manualmente a Cloudflare |
| Dominio raíz | `https://luisfontecilla.cl` como dirección canónica |
| Subdominio `www` | `www.luisfontecilla.cl` redirige con **301** a `https://luisfontecilla.cl` |
| Certificado | TLS activo con certificado emitido para `luisfontecilla.cl` |
| DNS existente | No se observaron registros DNS públicos ni DNSSEC activo antes de la delegación |
| Permisos | Cualquier cambio de nameservers o de registros DNS requiere autorización y coordinación del titular |
| Estado | Zona activa en Cloudflare; nameservers `dante.ns.cloudflare.com` y `deborah.ns.cloudflare.com` delegados desde NIC Chile |

Secuencia ejecutada:

1. Verificar el estado previo: dominio registrado, sin registros DNS públicos ni DNSSEC activo.
2. Crear la zona `luisfontecilla.cl` en la cuenta personal de Cloudflare.
3. Crear el CNAME proxied del dominio raíz hacia `luisfontecilla.pages.dev` y el registro proxied de `www`; asociar el dominio raíz a Cloudflare Pages.
4. Crear una regla de Single Redirect para `www` hacia el dominio raíz con 301, conservando ruta y query string.
5. Delegar manualmente los nameservers a Cloudflare desde NIC Chile.
6. Verificar zona activa, HTTPS, contenido idéntico a `dist/` y redirección 301 de `www`; desactivar la ofuscación de correo de Cloudflare para no inyectar JavaScript.

## 7. Referencias consultadas

Las siguientes fuentes de Cloudflare fueron las referencias existentes de la planificación para este apartado. No se realizó nueva investigación técnica para este dossier y los detalles operativos deben revisarse contra la documentación vigente al implementar.

- **Imagen de compilación de Cloudflare Pages:** <https://developers.cloudflare.com/pages/configuration/build-image/>
- **Uso de Direct Upload con integración continua:** <https://developers.cloudflare.com/pages/how-to/use-direct-upload-with-continuous-integration/>
- **Dominios personalizados en Cloudflare Pages:** <https://developers.cloudflare.com/pages/configuration/custom-domains/>
- **Redirección de `www`:** <https://developers.cloudflare.com/pages/how-to/www-redirect/>
- **Universal SSL:** <https://developers.cloudflare.com/ssl/edge-certificates/universal-ssl/>
- **Cabeceras en Cloudflare Pages:** <https://developers.cloudflare.com/pages/configuration/headers/>

## 8. Estado de ejecución

- [x] Repositorio creado o configurado
- [x] Generador Rust implementado
- [x] Flujos de GitHub Actions creados
- [x] Proyecto de Cloudflare Pages creado
- [x] Secretos configurados
- [x] Dominio conectado o DNS delegado
- [x] TLS y redirección de `www` verificados
- [x] Publicación autorizada

El sitio está publicado en `https://luisfontecilla.cl`: el repositorio público `lufecito/portfolio` despliega `main` con GitHub Actions y Cloudflare Pages. La zona está activa y el certificado HTTPS, la redirección `www` 301 y la correspondencia con `dist/` fueron verificados el 23 de diciembre de 2026. `public/_headers` y `public/_redirects` no se utilizan; la redirección se administra en Cloudflare. El detalle del estado vigente está en el [README](../README.md).
