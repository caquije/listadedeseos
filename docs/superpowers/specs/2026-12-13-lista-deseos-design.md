# Lista de deseos — Amigo Secreto Navidad 2026 · Diseño

Fecha: 2026-12-13 · Pedido por: Chris

## 1. Para qué es

Un grupo familiar hace un amigo secreto el **24/12/2026** (mínimo S/ 50 o $15). Cada participante necesita saber qué le gustaría recibir a la persona que le tocó, **sin preguntarle y sin arruinar la sorpresa**. La página es un único enlace público: cada quien elige su nombre, arma su lista de deseos y puede ver las listas de los demás.

Éxito = antes del 24/12 todos los participantes abrieron el enlace desde el celular, encontraron su nombre sin ayuda y dejaron al menos un deseo, y quienes regalan pueden ver esas listas.

## 2. Objetivos, no-objetivos y anti-objetivos

**Objetivos**
- Elegir tu nombre de una lista (sin cuenta, sin contraseña) y recordar la elección en ese dispositivo.
- Agregar, editar y borrar deseos en tu lista. Cada deseo: **título (obligatorio)** + enlace, foto y/o descripción (opcionales).
- Ver la lista de cualquier otro participante.
- Diseño responsive (primero el celular), cuidando la experiencia de uso.
- Código con monolito modular + arquitectura hexagonal + design system ligero.

**No-objetivos**
- Inicio de sesión, PIN o cuentas (Chris decidió confiar en el grupo).
- Marcar regalos como "ya lo compré" / reservas.
- Notificaciones, correos, comentarios, chat.
- Administrar participantes desde la página (la lista está fija en el código).
- Actualización en tiempo real (basta con recargar al volver a la pestaña).

**Anti-objetivos (fallaría aunque funcione)**
- **Mostrar o guardar quién le regala a quién**, en cualquier forma. La imagen del sorteo solo se usó para sacar los nombres; los emparejamientos no entran al código, a la base de datos ni a la documentación.
- Que un participante necesite crear una cuenta (de Claude, Supabase o cualquier otra).
- Que la página se vea mal o sea difícil de usar en el celular.

## 3. Participantes

Lista fija, en este orden alfabético en pantalla:

- **Juegan (21):** Andy, Anghello, Benji, Charito, Chris, Fergie, Franz, Harry, Javier (Javicho), Juan Miguel, Leli, Maki, Natty, Pedro (Pelitos), Shirley, Sr. Fernando, Sr. Pedro, Sr. Rodolfo, Sra. Esther, Sra. Gulnara, Sra. Keiko.
- **Solo reciben regalos (5):** Almendra, Gabriela, Italo, Macarena, Raizza. Tienen su lista igual que los demás; en "Ver listas" aparecen en una sección aparte "Los peques (solo reciben)".

Cada participante tiene un `id` estable (slug, p. ej. `javier-javicho`) y un nombre visible. Los deseos se guardan por `id`, no por nombre.

## 4. Experiencia de uso

### Recorridos
1. **Primera visita:** pantalla "¿Quién eres?" con los nombres como botones grandes (y la sección de los peques). Al tocar un nombre → se guarda en el dispositivo (localStorage) → "Mi lista".
2. **Agregar deseo:** botón de acento "Agregar deseo" → formulario (hoja inferior en celular, diálogo en escritorio) con Título*, Enlace, Descripción, Foto (cámara o galería) → Guardar → aparece arriba de la lista.
3. **Editar/borrar:** tocar un deseo propio abre el mismo formulario con los datos; borrar pide confirmación dentro de la página (no `window.confirm`).
4. **Ver listas:** pestaña "Ver listas" → lista de nombres con cuántos deseos tiene cada uno → tocar un nombre muestra su lista (solo lectura, con enlaces y fotos). Botón "Volver".
5. **Cambiar de persona:** tocar el nombre ("Eres Chris ▾") vuelve a "¿Quién eres?".

Aunque no hay protección, en la UI solo se puede editar la lista de la persona elegida como "yo"; las listas de otros se muestran en solo lectura.

### Pantalla (boceto aprobado, paleta "Noche azul y coral")
Referencia: https://claude.ai/artifact/HZuXkfxrroFcMDdPrPaP8a (tablero 3)

```
┌──────────────────────────────┐
│ AMIGO SECRETO · NAVIDAD 2026 │  ← primario
│ Listas de deseos             │
│ Intercambio el 24/12 · …     │
│ [ Mi lista ][ Ver listas ]   │
├──────────────────────────────┤
│ Eres                          │  ← superficie
│ Chris ▾        [+ Agregar]   │  ← acento
│ ┌──────────────────────────┐ │
│ │[foto] Título             │ │
│ │       Descripción        │ │
│ │       Ver en la tienda ↗ │ │
│ └──────────────────────────┘ │
└──────────────────────────────┘
```

Escritorio (≥ 900 px): columna izquierda fija con la lista de nombres y columna derecha con la lista seleccionada; el encabezado se mantiene.

### Estados
- Vacío (mi lista): mensaje "Aún no tienes deseos" + botón agregar.
- Vacío (lista de otro): "Natty todavía no agregó deseos".
- Cargando: esqueletos de tarjetas, no spinners de pantalla completa.
- Error de red: aviso en línea con "Reintentar"; el formulario no pierde lo escrito.
- Subida de foto: barra/indicador en el botón Guardar, deshabilitado mientras sube.

### Accesibilidad
Contraste de texto ≥ 4.5:1; botones reales `<button>`/`<a>`; objetivos táctiles ≥ 44 px; foco visible; `alt` en fotos = título del deseo; formulario con `<label>`; idioma `es`.

## 5. Design system ligero

**Paleta (regla 60/30/10)**

| Token | Uso | Valor |
|---|---|---|
| `--color-surface` | Fondo (60%) | `#EEF2F7` |
| `--color-primary` | Encabezado, enlaces, pestañas (30%) | `#1E3A5F` |
| `--color-accent` | Acción principal, destacados (10%) | `#F07B6E` (texto encima: `--color-text`) |
| `--color-text` | Texto | `#15212F` |

Derivados permitidos solo como transparencias de estos 4 (p. ej. bordes `color-mix` o `rgba`) y blanco para tarjetas.

**Tipografía:** Space Grotesk 600/700 para títulos, Inter 400–700 para el resto (Google Fonts). Escala: 13 / 14 / 16 / 22 / 30 px.

**Espaciado:** escala de 4 px (4, 8, 12, 16, 20, 24, 32). Radios: 9, 12, 16 px.

**Componentes:** Botón (primario/acento/fantasma), Pestañas segmentadas, Tarjeta de deseo, Campo de formulario, Hoja/diálogo, Aviso, Esqueleto, Selector de nombre. Tokens en un archivo CSS de variables; cada componente con su CSS propio usando solo tokens.

## 6. Cómo se construye (decidido)

### Enfoques considerados
- **A. App en el navegador + Supabase + GitHub Pages — elegido** (en Rust/WebAssembly desde el 2026-12-14). Gratis sin tarjeta, mínimo mantenimiento; Chris crea el proyecto en Supabase y entrega URL + clave pública.
- B. Cloudflare Workers + D1 + R2: backend propio más "puro", pero R2 pide tarjeta y hay más piezas a 11 días del evento.
- Descartado: servidor Node en Render/Railway gratis (se apaga y puede perder datos).

### Lenguaje: Rust (pedido de Chris, 2026-12-14)
La app se escribe en **Rust** y se compila a WebAssembly para correr en el navegador (Leptos 0.8 en modo CSR, empaquetado con Trunk). Supabase y GitHub Pages se mantienen. Alternativa considerada: servidor Rust propio (Axum + SQLite), descartada por necesitar hosting con disco persistente (tarjeta o servidor pagado).

### Arquitectura: monolito modular hexagonal
Un workspace de Cargo que produce **un solo** binario WebAssembly (monolito), dividido en crates por módulo de negocio. Los puertos son *traits*; los núcleos no dependen de la web.

- `participantes` — dominio: lista fija de 26 personas, grupos (juegan / solo reciben), búsqueda por id. Sin dependencias web.
- `deseos` — dominio (`WishDraft` → `ValidWish`, reglas: título obligatorio ≤ 120 caracteres; descripción ≤ 1000; enlace solo `http(s)` ≤ 600) y aplicación (`WishService`: listar, contar por persona, agregar, editar, borrar). Puertos `WishRepository` e `ImageStorage`.
- `sesion` — "quién soy" en este dispositivo. Puerto `IdentityStore`.
- `deseos-supabase` — adaptador de salida: implementa `WishRepository` e `ImageStorage` con la API REST de Supabase.
- `app` — adaptador de entrada (UI con Leptos), design system, adaptadores del navegador (localStorage, reducción de fotos) y raíz de composición (`main.rs`).

Los núcleos se prueban con `cargo test` usando adaptadores en memoria.

### Datos (Supabase)
Tabla `deseos`: `id uuid`, `participante_id text`, `titulo`, `descripcion`, `enlace`, `imagen_url`, `creado_en`, `actualizado_en`. RLS habilitado con políticas abiertas para `anon` (decisión de confianza), con los mismos límites de longitud como `check`. Bucket público `imagenes` (≤ 5 MB, jpeg/png/webp). Se escribe un script SQL nuevo (tabla, `check`, RLS, bucket y políticas de storage para subir y borrar como `anon`, y trigger para `actualizado_en`). El intento anterior (`sitio-deseos/`) **nunca se publicó ni tiene datos**, así que no hay migración ni enlace viejo que mantener; su SQL solo sirve de referencia.

### Fotos
Se reducen en el navegador antes de subir (lado mayor 1200 px, WebP/JPEG calidad ~0.8). Al borrar un deseo o reemplazar su foto, se intenta borrar el archivo anterior (si falla, no bloquea).

### Seguridad básica
Todo texto de usuario se pinta con `textContent` (nunca `innerHTML`); enlaces con `rel="noopener noreferrer"` y `target="_blank"`, solo `http(s)`. La clave pública de Supabase va en el código (es pública por diseño).

### Publicación
GitHub Pages desde un repositorio de Chris, con GitHub Actions que construye con Trunk. Requiere que Chris cree/conecte el repo. *Decisión de Claude:* la ruta pública de Trunk (`--public-url`) se toma de una variable de entorno en el build (por defecto `/<nombre-del-repo>/`), para que funcione con cualquier nombre de repo o dominio propio sin tocar código.

### Pruebas
`cargo test` para dominio, casos de uso, sesión y el mapeo del adaptador de Supabase. Revisión manual en celular (Chrome/Safari) y escritorio antes de compartir el enlace.

## 7. Lo que necesita Chris
1. Crear proyecto en Supabase, correr el SQL y pasar URL + clave `anon`.
2. Crear o conectar un repositorio de GitHub para publicar.

## 8. Decisiones que quedan al constructor
Nombres de archivos y carpetas internas, animaciones sutiles, textos de ayuda menores, iconos (SVG en línea, sin emojis).
