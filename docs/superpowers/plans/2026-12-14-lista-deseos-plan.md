# Lista de deseos Navidad 2026: plan de implementación

> **Para agentes:** SUB-SKILL REQUERIDA: usa superpowers:subagent-driven-development o superpowers:executing-plans para implementar este plan tarea por tarea. Los pasos usan casillas (`- [ ]`).

**Objetivo:** una página pública, sin cuentas, donde cada participante del amigo secreto elige su nombre, arma su lista de deseos (título + enlace, foto y/o descripción) y ve las listas de los demás.

**Arquitectura:** monolito modular hexagonal en Rust. Un workspace de Cargo con núcleos puros (`participantes`, `deseos`, `sesion`) cuyos puertos son traits, un adaptador de salida (`deseos-supabase`) y un adaptador de entrada (`app`, Leptos CSR) que compila todo a un único binario WebAssembly servido como sitio estático.

**Tecnología:** Rust estable (edición 2024), Leptos 0.8 (`csr`), Trunk 0.22, gloo-net 0.8, serde 1, thiserror 2, async-trait 0.1, url 2, uuid 1 (`v4`, `js`), web-sys 0.3, Supabase (Postgres + PostgREST + Storage), GitHub Pages + GitHub Actions.

**Spec:** `/mnt/project-files/lista-deseos-v2/docs/2026-12-13-lista-deseos-design.md` (léelo junto a este plan; el boceto aprobado es el tablero 3 de https://claude.ai/artifact/HZuXkfxrroFcMDdPrPaP8a).

## Restricciones globales

- **Nunca** guardar, mostrar ni documentar quién le regala a quién. Solo existen nombres.
- Sin inicio de sesión, PIN ni cuentas para participantes.
- Participantes fijos: 21 "juegan" + 5 "solo reciben" (lista exacta en la Tarea 1).
- Reglas de deseo: título obligatorio (tras recortar espacios) ≤ 120 caracteres; descripción ≤ 1000; enlace ≤ 600 y solo `http`/`https`. Se cuentan caracteres (`chars()`), no bytes.
- Paleta (solo estos 4 + blanco para tarjetas + transparencias de ellos): `--color-surface #EEF2F7` (60%), `--color-primary #1E3A5F` (30%), `--color-accent #F07B6E` (10%, texto encima `--color-text`), `--color-text #15212F`.
- Tipografía: Space Grotesk 600/700 títulos, Inter 400–700 resto. Escala 13/14/16/22/30 px. Espaciado 4/8/12/16/20/24/32. Radios 9/12/16.
- Objetivos táctiles ≥ 44 px, contraste de texto ≥ 4.5:1, foco visible, `lang="es"`, `alt` de foto = título del deseo.
- Primero el celular; a partir de 900 px, dos columnas (nombres a la izquierda, lista a la derecha).
- Todo texto de usuario se pinta como texto (nada de `inner_html`). Enlaces externos con `target="_blank" rel="noopener noreferrer"`.
- Sin `window.confirm`/`alert`: confirmaciones dentro de la página.
- Copia fija (exacta): "Amigo secreto · Navidad 2026", "Listas de deseos", "Intercambio el 24/12 · Mínimo S/ 50 o $15", "Mi lista", "Ver listas", "¿Quién eres?", "Eres", "Agregar deseo", "Aún no tienes deseos", "{nombre} todavía no agregó deseos", "Los peques (solo reciben)", "Ver en la tienda ↗", "Reintentar", "Volver", "Guardar", "Borrar", "Cancelar".
- Las credenciales públicas de Supabase entran en tiempo de compilación por variables de entorno `SUPABASE_URL` y `SUPABASE_ANON_KEY`; la ruta pública del sitio con `PUBLIC_URL` (por defecto `/<nombre-del-repo>/`).

## Foco de revisión

1. **Enlace pegado sin esquema** (`www.falabella.com.pe/...`): se espera que se acepte anteponiendo `https://`; `javascript:...` y `ftp://...` se rechazan. Prueba en Tarea 2.
2. **Falla al guardar después de subir la foto:** no debe quedar una foto huérfana ni un deseo a medias; se intenta borrar la foto subida y se devuelve el error. Prueba en Tarea 3.
3. **Nombre guardado que ya no existe** en este dispositivo (id viejo o manipulado en localStorage): se trata como "sin identidad" y se muestra "¿Quién eres?". Prueba en Tarea 4.
4. **Título con solo espacios o con emojis/acentos:** solo espacios se rechaza; 120 emojis se aceptan (se cuentan caracteres). Prueba en Tarea 2.
5. **Respuesta de Supabase con campos nulos** (`descripcion`, `enlace`, `imagen_url` en `null`): se mapean a `None` sin fallar. Prueba en Tarea 5.

---

## Estructura de archivos

```
lista-deseos/
├── Cargo.toml                       # workspace
├── rust-toolchain.toml              # stable + wasm32-unknown-unknown
├── crates/
│   ├── participantes/src/lib.rs     # Participant, Group, ParticipantId, DIRECTORY, find, by_group
│   ├── deseos/src/
│   │   ├── lib.rs
│   │   ├── domain.rs                # WishDraft, ValidWish, Wish, WishId, WishError
│   │   ├── ports.rs                 # WishRepository, ImageStorage, ImageUpload, PortError
│   │   ├── service.rs               # WishService, ImageChange
│   │   └── memory.rs                # InMemoryWishRepository, InMemoryImageStorage (feature "memory")
│   ├── sesion/src/lib.rs            # IdentityStore, MemoryIdentityStore, current_identity, choose_identity
│   ├── deseos-supabase/src/
│   │   ├── lib.rs
│   │   ├── config.rs                # SupabaseConfig
│   │   ├── endpoints.rs             # constructores de URL (puros)
│   │   ├── rows.rs                  # WishRow <-> dominio (puro)
│   │   └── http.rs                  # SupabaseWishRepository, SupabaseImageStorage (gloo-net)
│   └── app/
│       ├── Cargo.toml, Trunk.toml, index.html
│       ├── styles/tokens.css, styles/components.css, styles/layout.css
│       └── src/
│           ├── main.rs              # raíz de composición
│           ├── browser/local_identity.rs   # LocalStorageIdentityStore
│           ├── browser/image_resize.rs     # shrink_image(File) -> ImageUpload
│           ├── ds/{button,tabs,wish_card,field,sheet,notice,skeleton}.rs
│           └── screens/{header,choose_name,my_list,wish_form,all_lists,list_of}.rs
├── supabase/esquema.sql
├── .github/workflows/pages.yml
└── LEEME.md                         # pasos para Chris
```

---

### Tarea 1: Workspace y módulo `participantes`

**Archivos:**
- Crear: `Cargo.toml`, `rust-toolchain.toml`, `crates/participantes/Cargo.toml`, `crates/participantes/src/lib.rs`
- Prueba: `crates/participantes/src/lib.rs` (`#[cfg(test)] mod tests`)

**Interfaces:**
- Produce:
  - `pub struct ParticipantId(pub &'static str)` (`Clone, Copy, PartialEq, Eq, Hash, Debug`), con `fn as_str(&self) -> &'static str`.
  - `pub enum Group { Plays, ReceivesOnly }`
  - `pub struct Participant { pub id: ParticipantId, pub name: &'static str, pub group: Group }`
  - `pub static DIRECTORY: &[Participant]` (orden alfabético por nombre dentro de cada grupo)
  - `pub fn find(id: &str) -> Option<&'static Participant>`
  - `pub fn by_group(group: Group) -> impl Iterator<Item = &'static Participant>`

Lista exacta (id → nombre):
- Plays: `andy` Andy, `anghello` Anghello, `benji` Benji, `charito` Charito, `chris` Chris, `fergie` Fergie, `franz` Franz, `harry` Harry, `javier-javicho` Javier (Javicho), `juan-miguel` Juan Miguel, `leli` Leli, `maki` Maki, `natty` Natty, `pedro-pelitos` Pedro (Pelitos), `shirley` Shirley, `sr-fernando` Sr. Fernando, `sr-pedro` Sr. Pedro, `sr-rodolfo` Sr. Rodolfo, `sra-esther` Sra. Esther, `sra-gulnara` Sra. Gulnara, `sra-keiko` Sra. Keiko.
- ReceivesOnly: `almendra` Almendra, `gabriela` Gabriela, `italo` Italo, `macarena` Macarena, `raizza` Raizza.

- [ ] **Paso 1: Escribir las pruebas que fallan**

```rust
#[test] fn directory_has_21_players_and_5_receivers() {
    assert_eq!(by_group(Group::Plays).count(), 21);
    assert_eq!(by_group(Group::ReceivesOnly).count(), 5);
}
#[test] fn ids_are_unique() { /* HashSet de ids tiene 26 elementos */ }
#[test] fn find_by_id() {
    assert_eq!(find("javier-javicho").unwrap().name, "Javier (Javicho)");
    assert!(find("nadie").is_none());
}
#[test] fn groups_are_sorted_by_name() { /* cada grupo, nombres en orden ascendente */ }
```

- [ ] **Paso 2:** `cargo test -p participantes` → FALLA (no compila).
- [ ] **Paso 3:** crear el workspace (`members = ["crates/*"]`, `resolver = "3"`), `rust-toolchain.toml` (`channel = "stable"`, `targets = ["wasm32-unknown-unknown"]`) e implementar el crate sin dependencias.
- [ ] **Paso 4:** `cargo test -p participantes` → PASA (4 pruebas).
- [ ] **Paso 5:** `git init` (si hace falta), commit "participantes: directorio fijo de 26 personas".

---

### Tarea 2: Dominio de `deseos` (validación)

**Archivos:**
- Crear: `crates/deseos/Cargo.toml` (deps: `participantes`, `thiserror`, `url`, `async-trait`; feature `memory`), `crates/deseos/src/lib.rs`, `crates/deseos/src/domain.rs`
- Prueba: `domain.rs` `mod tests`

**Interfaces:**
- Consume: `participantes::ParticipantId`.
- Produce:
  - `pub struct WishDraft { pub title: String, pub description: String, pub link: String }` (texto crudo del formulario; vacío = sin valor)
  - `pub struct ValidWish { pub title: String, pub description: Option<String>, pub link: Option<String> }`
  - `pub struct WishId(pub String)` (`Clone, PartialEq, Eq, Hash, Debug`)
  - `pub struct Wish { pub id: WishId, pub participant: ParticipantId, pub title: String, pub description: Option<String>, pub link: Option<String>, pub image_url: Option<String>, pub created_at: String }`
  - `pub enum WishError { TitleRequired, TitleTooLong, DescriptionTooLong, LinkTooLong, LinkInvalid, UnknownParticipant }` con `#[error]` en español listo para mostrar (p. ej. `TitleRequired` → "Ponle un título a tu deseo").
  - `impl WishDraft { pub fn validate(&self) -> Result<ValidWish, WishError> }`

Reglas: recortar espacios en los tres campos; vacío tras recortar → `None` (o `TitleRequired` en título). Enlace: si no tiene `://` se antepone `https://`; luego `url::Url::parse` y el esquema debe ser `http` o `https`, si no → `LinkInvalid`. Longitudes por `chars().count()`, el enlace se mide después de normalizar.

- [ ] **Paso 1: Pruebas que fallan**

```rust
#[test] fn blank_title_is_rejected()        { draft("   ", "", "") → Err(TitleRequired) }
#[test] fn title_of_120_emojis_is_ok()      { draft(&"🎁".repeat(120), "", "") → Ok }
#[test] fn title_of_121_chars_is_too_long() { → Err(TitleTooLong) }
#[test] fn description_over_1000_rejected() { → Err(DescriptionTooLong) }
#[test] fn empty_optional_fields_are_none() { draft("Taza", "  ", "") → description None, link None }
#[test] fn link_without_scheme_gets_https() { "www.falabella.com.pe/x" → Some("https://www.falabella.com.pe/x") }
#[test] fn javascript_link_is_rejected()    { "javascript:alert(1)" → Err(LinkInvalid) }
#[test] fn ftp_link_is_rejected()           { "ftp://a.com" → Err(LinkInvalid) }
#[test] fn link_over_600_rejected()         { → Err(LinkTooLong) }
```

- [ ] **Paso 2:** `cargo test -p deseos` → FALLA.
- [ ] **Paso 3:** implementar `domain.rs`. Nota: `javascript:alert(1)` no contiene `://`, así que sin cuidado se convertiría en `https://javascript:alert(1)`; antes de anteponer, si el texto tiene la forma `esquema:` (letras seguidas de `:` antes de cualquier `/` o `.`), rechazar con `LinkInvalid`.
- [ ] **Paso 4:** `cargo test -p deseos` → PASA (9 pruebas).
- [ ] **Paso 5:** commit "deseos: reglas de validación".

---

### Tarea 3: Puertos y casos de uso de `deseos`

**Archivos:**
- Crear: `crates/deseos/src/ports.rs`, `crates/deseos/src/service.rs`, `crates/deseos/src/memory.rs`
- Prueba: `service.rs` `mod tests` (usa `memory`)

**Interfaces:**
- Consume: Tarea 2 (`ValidWish`, `Wish`, `WishId`, `WishDraft`, `WishError`), `participantes::{find, ParticipantId}`.
- Produce:
  - `pub struct PortError(pub String)` (mensaje técnico, para logs)
  - `pub struct ImageUpload { pub bytes: Vec<u8>, pub content_type: String }` (`"image/webp"` o `"image/jpeg"`)
  - `#[async_trait(?Send)] pub trait WishRepository { async fn list_for(&self, p: ParticipantId) -> Result<Vec<Wish>, PortError>; async fn counts(&self) -> Result<HashMap<ParticipantId, usize>, PortError>; async fn insert(&self, p: ParticipantId, w: &ValidWish, image_url: Option<String>) -> Result<Wish, PortError>; async fn update(&self, id: &WishId, w: &ValidWish, image_url: Option<String>) -> Result<Wish, PortError>; async fn delete(&self, id: &WishId) -> Result<(), PortError>; }` — `list_for` ordena del más nuevo al más viejo.
  - `#[async_trait(?Send)] pub trait ImageStorage { async fn upload(&self, img: ImageUpload) -> Result<String /* URL pública */, PortError>; async fn delete(&self, url: &str) -> Result<(), PortError>; }`
  - `pub enum ImageChange { Keep, Replace(ImageUpload), Remove }`
  - `pub enum ServiceError { Invalid(WishError), Unavailable(PortError) }` con mensaje para `Unavailable`: "No pudimos guardar. Revisa tu conexión e inténtalo otra vez."
  - `pub struct WishService { repo: Rc<dyn WishRepository>, images: Rc<dyn ImageStorage> }` con `new`, y:
    - `async fn list(&self, p: ParticipantId) -> Result<Vec<Wish>, ServiceError>`
    - `async fn counts(&self) -> Result<HashMap<ParticipantId, usize>, ServiceError>`
    - `async fn add(&self, p: &str, draft: &WishDraft, image: Option<ImageUpload>) -> Result<Wish, ServiceError>`
    - `async fn edit(&self, current: &Wish, draft: &WishDraft, change: ImageChange) -> Result<Wish, ServiceError>`
    - `async fn remove(&self, wish: &Wish) -> Result<(), ServiceError>`
  - `memory`: `InMemoryWishRepository` y `InMemoryImageStorage`, ambos con un interruptor `fail_next(bool)` para simular caídas y `InMemoryImageStorage::stored() -> Vec<String>`.

Orden de operaciones: validar primero (nada se sube si es inválido) y en `add` verificar `participantes::find(p)` (si no existe → `Invalid(UnknownParticipant)`). Subir foto → insertar; si insertar falla, borrar la foto subida (ignorar error) y devolver `Unavailable`. En `edit` con `Replace`/`Remove`, borrar la foto anterior **después** de actualizar con éxito, ignorando fallas. En `remove`, borrar fila y luego foto (ignorar falla de foto).

- [ ] **Paso 1: Pruebas que fallan**

```rust
#[test] add_invalid_draft_uploads_nothing()         // storage.stored() vacío, Err(Invalid(TitleRequired))
#[test] add_unknown_participant_is_rejected()        // add("nadie", ..) → Err(Invalid(UnknownParticipant))
#[test] add_with_image_stores_url_on_wish()          // wish.image_url == Some(url subida)
#[test] add_insert_failure_deletes_uploaded_image()  // repo.fail_next(true) → Err(Unavailable), storage.stored() vacío
#[test] edit_replace_deletes_old_image_after_update()
#[test] edit_keep_preserves_image_url()
#[test] remove_deletes_row_even_if_image_delete_fails()
#[test] list_is_newest_first_and_counts_per_person()
```
(Ejecutar los futures con `futures::executor::block_on`; agregar `futures` como dev-dependency.)

- [ ] **Paso 2:** `cargo test -p deseos --features memory` → FALLA.
- [ ] **Paso 3:** implementar `ports.rs`, `service.rs`, `memory.rs`.
- [ ] **Paso 4:** `cargo test -p deseos --features memory` → PASA (17 pruebas en total).
- [ ] **Paso 5:** commit "deseos: puertos, casos de uso y adaptadores en memoria".

---

### Tarea 4: Módulo `sesion`

**Archivos:**
- Crear: `crates/sesion/Cargo.toml` (dep: `participantes`), `crates/sesion/src/lib.rs`

**Interfaces:**
- Consume: `participantes::{find, Participant}`.
- Produce:
  - `pub trait IdentityStore { fn load(&self) -> Option<String>; fn save(&self, id: &str); fn clear(&self); }`
  - `pub struct MemoryIdentityStore` (con `RefCell<Option<String>>`)
  - `pub fn current_identity(store: &dyn IdentityStore) -> Option<&'static Participant>` — si lo guardado no existe en el directorio, llama `clear()` y devuelve `None`.
  - `pub fn choose_identity(store: &dyn IdentityStore, id: &str) -> Option<&'static Participant>` — guarda solo si existe.

- [ ] **Paso 1: Pruebas que fallan:** `no_identity_by_default`, `choose_then_current_returns_it` (`chris`), `unknown_saved_id_is_cleared` (guardar "ex-participante" → `current_identity` es `None` y `load()` es `None`), `choosing_unknown_id_saves_nothing`.
- [ ] **Paso 2:** `cargo test -p sesion` → FALLA.
- [ ] **Paso 3:** implementar.
- [ ] **Paso 4:** `cargo test -p sesion` → PASA (4 pruebas).
- [ ] **Paso 5:** commit "sesion: identidad por dispositivo".

---

### Tarea 5: Esquema de Supabase y adaptador `deseos-supabase`

**Archivos:**
- Crear: `supabase/esquema.sql`
- Crear: `crates/deseos-supabase/Cargo.toml` (deps: `deseos`, `participantes`, `serde`, `serde_json`, `gloo-net` con feature `http`, `uuid` con `v4` y `js`, `async-trait`), `src/lib.rs`, `src/config.rs`, `src/endpoints.rs`, `src/rows.rs`, `src/http.rs`

**Esquema (`supabase/esquema.sql`, idempotente):**
- Tabla `public.deseos`: `id uuid pk default gen_random_uuid()`, `participante_id text not null check (char_length <= 40)`, `titulo text not null check (char_length(titulo) between 1 and 120)`, `descripcion text check (<= 1000)`, `enlace text check (<= 600 and enlace ~ '^https?://')`, `imagen_url text check (<= 600)`, `creado_en timestamptz not null default now()`, `actualizado_en timestamptz not null default now()`.
- Índice en `(participante_id, creado_en desc)`.
- Trigger `before update` que pone `actualizado_en = now()`.
- RLS habilitado; políticas `select`, `insert`, `update`, `delete` para `anon` con `true` (decisión de confianza del spec). `grant` a `anon`.
- Bucket `imagenes` público, límite 5242880 bytes, tipos `image/jpeg`, `image/png`, `image/webp`. Políticas en `storage.objects` para `anon` con `bucket_id = 'imagenes'`: `insert`, `select`, `delete`.
- Sin ninguna columna ni tabla de emparejamientos.

**Interfaces:**
- Consume: Tarea 3 (traits, `ImageUpload`, `PortError`), Tarea 2 (`Wish`, `ValidWish`, `WishId`).
- Produce:
  - `pub struct SupabaseConfig { pub url: String, pub anon_key: String }` con `fn from_build_env() -> Option<Self>` (lee `option_env!("SUPABASE_URL")`, `option_env!("SUPABASE_ANON_KEY")`; quita `/` final).
  - `endpoints`: `list_for(cfg, p) -> String` (`{url}/rest/v1/deseos?participante_id=eq.{p}&order=creado_en.desc`), `counts(cfg)` (`…?select=participante_id`), `by_id(cfg, id)` (`…?id=eq.{id}`), `table(cfg)`, `object(cfg, path)` (`{url}/storage/v1/object/imagenes/{path}`), `public_object(cfg, path)` (`{url}/storage/v1/object/public/imagenes/{path}`), `path_from_public_url(cfg, url) -> Option<String>`. Codificar valores con porcentaje.
  - `rows`: `#[derive(Serialize, Deserialize)] pub struct WishRow { id, participante_id, titulo, descripcion: Option<String>, enlace: Option<String>, imagen_url: Option<String>, creado_en }`, `pub fn to_domain(row) -> Option<Wish>` (`None` si `participante_id` no está en el directorio; esas filas se descartan), `pub fn insert_body(p, w, image_url) -> serde_json::Value`, `pub fn update_body(w, image_url) -> serde_json::Value`.
  - `http`: `SupabaseWishRepository::new(cfg)` e `impl WishRepository`; `SupabaseImageStorage::new(cfg)` e `impl ImageStorage` (nombre de archivo `{uuid_v4}.webp|.jpg`). Encabezados en todas las llamadas: `apikey` y `Authorization: Bearer {anon_key}`; `Prefer: return=representation` en insert/update. Respuesta no 2xx → `PortError("HTTP {status}: {cuerpo}")`.

- [ ] **Paso 1: Pruebas que fallan** (`endpoints.rs` y `rows.rs`):

```rust
#[test] list_url_filters_and_orders()     // contiene "participante_id=eq.javier-javicho" y "order=creado_en.desc"
#[test] trailing_slash_in_config_is_removed()
#[test] public_url_roundtrips_to_path()   // path_from_public_url(public_object("a.webp")) == Some("a.webp")
#[test] foreign_url_has_no_path()         // URL de otro dominio → None
#[test] null_optional_fields_map_to_none()// JSON con descripcion/enlace/imagen_url null → Wish con None
#[test] unknown_participant_row_is_dropped()
#[test] insert_body_uses_column_names()   // claves: participante_id, titulo, descripcion, enlace, imagen_url
```

- [ ] **Paso 2:** `cargo test -p deseos-supabase` → FALLA.
- [ ] **Paso 3:** escribir `esquema.sql` e implementar el crate.
- [ ] **Paso 4:** `cargo test -p deseos-supabase` → PASA (7 pruebas) y `cargo check -p deseos-supabase --target wasm32-unknown-unknown` → sin errores.
- [ ] **Paso 5:** commit "supabase: esquema y adaptador".

---

### Tarea 6: Design system y base de la app

**Archivos:**
- Crear: `crates/app/Cargo.toml` (deps: `leptos` 0.8 con `csr`, `deseos`, `participantes`, `sesion`, `deseos-supabase`, `web-sys` con `Storage`, `File`, `Blob`, `HtmlCanvasElement`, `CanvasRenderingContext2d`, `ImageBitmap`, `wasm-bindgen-futures`, `console_error_panic_hook`), `Trunk.toml`, `index.html`
- Crear: `styles/tokens.css`, `styles/components.css`, `styles/layout.css`
- Crear: `src/main.rs`, `src/browser/local_identity.rs`, `src/browser/image_resize.rs`, `src/ds/*.rs`

**Interfaces:**
- Consume: Tareas 1 a 5.
- Produce:
  - `tokens.css`: las 4 variables de color de las restricciones globales, `--font-display`, `--font-body`, `--text-13..30`, `--space-1..8` (4…32), `--radius-sm|md|lg` (9/12/16).
  - Componentes Leptos (todos con estilos solo de tokens, `class` en `components.css`):
    - `Button(variant: ButtonVariant { Accent, Primary, Ghost }, busy: Signal<bool>, on_click, children)` — `disabled` y texto "Guardando…" cuando `busy`.
    - `SegmentedTabs(selected: Signal<Tab>, on_select)` con `Tab { MyList, AllLists }` y etiquetas "Mi lista" / "Ver listas".
    - `WishCard(wish: Wish, editable: bool, on_open)` — foto 72×72 si hay (`alt` = título), título, descripción, enlace "Ver en la tienda ↗". Si `editable`, toda la tarjeta es un `<button>` que abre el formulario.
    - `Field(label, value: RwSignal<String>, multiline: bool, max_chars: usize, error: Signal<Option<String>>)`
    - `Sheet(open: Signal<bool>, title, on_close, children)` — hoja inferior < 900 px, diálogo centrado ≥ 900 px; usa `<dialog>` con `showModal()`; Escape cierra.
    - `Notice(message, on_retry: Option<Callback<()>>)` — botón "Reintentar".
    - `SkeletonCards(count: usize)`.
  - `LocalStorageIdentityStore` (`impl sesion::IdentityStore`, clave `lista-deseos.yo`).
  - `async fn shrink_image(file: web_sys::File) -> Result<ImageUpload, String>`: `createImageBitmap`, escala para que el lado mayor sea ≤ 1200 px, dibuja en canvas, `toBlob` en `image/webp` calidad 0.8; si el navegador devuelve otro tipo, usa `image/jpeg` 0.8. Error → "No pudimos leer esa foto, prueba con otra."
  - `main.rs`: `SupabaseConfig::from_build_env()`; si falta, muestra un aviso "Falta configurar Supabase" en lugar de la app. Construye `WishService` con los adaptadores de Supabase y lo pone en el contexto de Leptos junto con `Rc<dyn IdentityStore>`.
  - `index.html`: `lang="es"`, `<meta name="viewport" content="width=device-width,initial-scale=1">`, título "Listas de deseos · Navidad 2026", fuentes de Google (Inter, Space Grotesk), enlaces `data-trunk` a los 3 CSS.

- [ ] **Paso 1:** `cargo test --workspace --features deseos/memory` → todo lo anterior sigue pasando.
- [ ] **Paso 2:** implementar lo de arriba, con una pantalla temporal que muestre un botón de cada variante, las pestañas y una `WishCard` de ejemplo.
- [ ] **Paso 3:** `cd crates/app && trunk build` → termina sin errores ni advertencias de Clippy (`cargo clippy -p app --target wasm32-unknown-unknown -- -D warnings`).
- [ ] **Paso 4:** `trunk serve` y revisar a 375 px y 1280 px: colores solo de la paleta, botones de 44 px de alto, foco visible con Tab.
- [ ] **Paso 5:** commit "app: design system y adaptadores del navegador".

---

### Tarea 7: Pantallas y recorridos

**Archivos:**
- Crear: `crates/app/src/screens/header.rs`, `choose_name.rs`, `my_list.rs`, `wish_form.rs`, `all_lists.rs`, `list_of.rs`
- Modificar: `crates/app/src/main.rs` (quitar la pantalla temporal)

**Interfaces:**
- Consume: Tarea 6 (componentes, contexto), Tarea 3 (`WishService`), Tarea 4 (`current_identity`, `choose_identity`).
- Produce: `enum View { ChooseName, MyList, AllLists, ListOf(ParticipantId) }` en un `RwSignal<View>` en `main.rs`. Vista inicial: `MyList` si `current_identity` devuelve alguien, si no `ChooseName`.

Comportamiento (copia exacta de las restricciones globales):
- `Header`: textos fijos + `SegmentedTabs` (oculto en `ChooseName`).
- `ChooseName`: título "¿Quién eres?", botones grandes de los 21 en cuadrícula (2 columnas en celular, 4 en escritorio), luego subtítulo "Los peques (solo reciben)" con los 5. Tocar → `choose_identity` → `MyList`.
- `MyList`: "Eres" + botón con el nombre y chevron (vuelve a `ChooseName`) + botón acento "Agregar deseo". Lista con `SkeletonCards(3)` mientras carga; vacía → "Aún no tienes deseos" + botón. Error → `Notice` con "Reintentar".
- `WishForm` (en `Sheet`): campos Título*, Enlace, Descripción, Foto (`<input type="file" accept="image/*">`, con vista previa y "Quitar foto"). "Guardar" llama `add`/`edit`; mientras guarda, el botón muestra "Guardando…" y está deshabilitado (evita doble toque). Si hay error, el formulario se queda abierto **con lo escrito** y muestra el mensaje bajo el campo (errores `Invalid`) o un `Notice` (errores `Unavailable`). En edición hay "Borrar", que cambia a una confirmación dentro de la hoja ("¿Borrar este deseo?" + "Borrar" / "Cancelar").
- `AllLists`: los mismos dos grupos, cada nombre con su número de deseos (`counts`), tocar → `ListOf`. En ≥ 900 px se muestra como columna izquierda fija y la lista elegida a la derecha.
- `ListOf(p)`: botón "Volver", nombre, tarjetas en solo lectura; si `p` es la persona elegida, se redirige a `MyList`. Vacía → "{nombre} todavía no agregó deseos".
- Al volver a la pestaña (`visibilitychange` a visible) se recarga la lista visible y los conteos.

- [ ] **Paso 1:** `cargo test --workspace --features deseos/memory` → PASA (base intacta).
- [ ] **Paso 2:** implementar las pantallas.
- [ ] **Paso 3:** `trunk build --release` → sin errores; Clippy con `-D warnings` limpio.
- [ ] **Paso 4: Verificación manual** con `trunk serve` contra un proyecto de Supabase de prueba, en 375 px y 1280 px, marcando cada uno:
  - primera visita muestra "¿Quién eres?" con 21 + 5 nombres;
  - elegir "Chris", recargar → sigue en "Mi lista" de Chris;
  - borrar a mano `lista-deseos.yo` y poner `"nadie"` → al recargar aparece "¿Quién eres?";
  - agregar un deseo solo con título; otro con enlace `www.google.com` (se guarda como `https://www.google.com`); otro con una foto de celular de más de 5 MB (se sube achicada);
  - doble toque rápido en "Guardar" crea un solo deseo;
  - con la red desactivada en DevTools, "Guardar" muestra el aviso y conserva lo escrito;
  - editar y reemplazar la foto → la foto vieja desaparece del bucket;
  - borrar con confirmación;
  - "Ver listas" muestra los conteos correctos; abrir la lista de otra persona es solo lectura;
  - escribir `<img src=x onerror=alert(1)>` como título → se ve como texto;
  - navegar todo con teclado (Tab/Enter/Escape).
- [ ] **Paso 5:** commit "app: pantallas y recorridos".

---

### Tarea 8: Publicación en GitHub Pages y guía para Chris

**Archivos:**
- Crear: `.github/workflows/pages.yml`, `LEEME.md`

**Interfaces:**
- Consume: Tarea 5 (`supabase/esquema.sql`), Tarea 6 (variables de compilación).
- Produce: un sitio en `https://<usuario>.github.io/<repo>/`.

`pages.yml`: en cada push a `main` y manual (`workflow_dispatch`): instalar Rust estable + `wasm32-unknown-unknown`, instalar Trunk 0.22 (binario precompilado), `trunk build --release --public-url "${PUBLIC_URL:-/${{ github.event.repository.name }}/}"` con `SUPABASE_URL` y `SUPABASE_ANON_KEY` desde *repository variables* (`vars.`), copiar `index.html` a `404.html`, publicar con `actions/upload-pages-artifact` + `actions/deploy-pages`. Antes del build, correr `cargo test --workspace --features deseos/memory`.

`LEEME.md` (en español, para alguien no técnico): 1) crear proyecto en Supabase y pegar `supabase/esquema.sql` en SQL Editor → Run; 2) copiar "Project URL" y "anon public key"; 3) en GitHub: Settings → Pages → Source: GitHub Actions; Settings → Secrets and variables → Actions → Variables: `SUPABASE_URL`, `SUPABASE_ANON_KEY`; 4) ejecutar el workflow; 5) compartir el enlace. No menciona emparejamientos.

- [ ] **Paso 1:** `cargo test --workspace --features deseos/memory` y `trunk build --release --public-url /lista-deseos/` en local → PASA.
- [ ] **Paso 2:** escribir `pages.yml` y `LEEME.md`.
- [ ] **Paso 3:** validar el workflow con `actionlint` (o `yamllint` si no está) → sin errores.
- [ ] **Paso 4:** tras el primer deploy, abrir la URL en un celular real: carga, fuentes, fotos y enlaces funcionan bajo la ruta `/<repo>/`.
- [ ] **Paso 5:** commit "publicación en GitHub Pages y guía".
