# Lista de deseos · Amigo secreto Navidad 2026

Una página web para que cada participante arme su lista de deseos y vea las de los demás. No hay cuentas ni contraseñas: cada persona elige su nombre y listo.

Esta guía es para dejar la página publicada. No necesitas saber programar; solo seguir los pasos en orden.

## 1. Crear la base de datos en Supabase

1. Entra a [supabase.com](https://supabase.com) y crea una cuenta (es gratis).
2. Crea un proyecto nuevo (ponle el nombre que quieras y guarda la contraseña que te pida).
3. Cuando el proyecto esté listo, abre **SQL Editor** en el menú de la izquierda.
4. Abre el archivo `supabase/esquema.sql` de este repositorio, copia todo su contenido, pégalo en el SQL Editor y presiona **Run**. Debe decir que terminó con éxito.

## 2. Copiar los datos de conexión

En Supabase, ve a **Project Settings → API** y copia dos cosas:

- **Project URL** (algo como `https://abcd1234.supabase.co`)
- **anon public key** (un texto largo que empieza con `eyJ...`)

Son datos públicos, está bien que vayan en la página.

## 3. Configurar GitHub

En este repositorio de GitHub:

1. Ve a **Settings → Pages** y en **Source** elige **GitHub Actions**.
2. Ve a **Settings → Secrets and variables → Actions** y abre la pestaña **Variables**.
3. Crea dos variables (botón **New repository variable**):
   - `SUPABASE_URL`: pega el Project URL.
   - `SUPABASE_ANON_KEY`: pega la anon public key.

## 4. Publicar

1. Ve a la pestaña **Actions**, elige **Publicar en GitHub Pages** y presiona **Run workflow**.
2. Espera unos minutos hasta que aparezca una marca verde.
3. Si aparece una cruz roja, abre esa ejecución para ver qué falló y avísale a quien te ayuda con la página.

La página también se vuelve a publicar sola cada vez que se actualiza la rama `main`.

## 5. Compartir el enlace

La página queda en:

```
https://<tu-usuario>.github.io/<nombre-del-repositorio>/
```

Compártelo por WhatsApp. Conviene abrirlo tú primero en tu celular para comprobar que carga y que se ven las fotos y los enlaces.

## Probar en tu computadora (para desarrolladores)

Modo demostración, con datos en memoria y sin Supabase:

```
cd crates/app
trunk serve --features demo
```

Pruebas automáticas:

```
cargo test --workspace --features deseos/memory
```
