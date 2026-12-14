// Lo consumirá el formulario de deseos (tarea posterior).
#![allow(dead_code)]

use deseos::ImageUpload;
use js_sys::{Function, Promise, Uint8Array};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Blob, CanvasRenderingContext2d, File, HtmlCanvasElement, ImageBitmap};

const MAX_SIDE: f64 = 1200.0;
const QUALITY: f64 = 0.8;
const READ_ERROR: &str = "No pudimos leer esa foto, prueba con otra.";

/// Reduce la foto a un lado mayor ≤ 1200 px y la codifica como WebP (o JPEG si el
/// navegador no soporta WebP).
pub async fn shrink_image(file: File) -> Result<ImageUpload, String> {
    shrink(file).await.map_err(|_| READ_ERROR.to_string())
}

async fn shrink(file: File) -> Result<ImageUpload, JsValue> {
    let window = web_sys::window().ok_or("sin ventana")?;
    let bitmap: ImageBitmap = JsFuture::from(window.create_image_bitmap_with_blob(&file)?)
        .await?
        .unchecked_into();
    let (w, h) = (f64::from(bitmap.width()), f64::from(bitmap.height()));
    let scale = (MAX_SIDE / w.max(h)).min(1.0);
    let (tw, th) = ((w * scale).round().max(1.0), (h * scale).round().max(1.0));

    let canvas: HtmlCanvasElement = window
        .document()
        .ok_or("sin documento")?
        .create_element("canvas")?
        .unchecked_into();
    canvas.set_width(tw as u32);
    canvas.set_height(th as u32);
    let ctx: CanvasRenderingContext2d = canvas
        .get_context("2d")?
        .ok_or("sin contexto 2d")?
        .unchecked_into();
    ctx.draw_image_with_image_bitmap_and_dw_and_dh(&bitmap, 0.0, 0.0, tw, th)?;
    bitmap.close();

    let mut blob = to_blob(&canvas, "image/webp").await?;
    if blob.type_() != "image/webp" {
        blob = to_blob(&canvas, "image/jpeg").await?;
    }
    let content_type = blob.type_();
    let buffer = JsFuture::from(blob.array_buffer()).await?;
    Ok(ImageUpload {
        bytes: Uint8Array::new(&buffer).to_vec(),
        content_type,
    })
}

async fn to_blob(canvas: &HtmlCanvasElement, mime: &str) -> Result<Blob, JsValue> {
    let promise = Promise::new(&mut |resolve: Function, reject: Function| {
        let on_blob = Closure::once_into_js(move |blob: JsValue| {
            let _ = resolve.call1(&JsValue::NULL, &blob);
        });
        if canvas
            .to_blob_with_type_and_encoder_options(
                on_blob.unchecked_ref(),
                mime,
                &JsValue::from_f64(QUALITY),
            )
            .is_err()
        {
            let _ = reject.call0(&JsValue::NULL);
        }
    });
    let value = JsFuture::from(promise).await?;
    if value.is_null() {
        return Err(JsValue::from_str("sin blob"));
    }
    Ok(value.unchecked_into())
}
