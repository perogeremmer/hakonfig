//! Logo harness/provider dari `app/assets/providers/`.
//!
//! Semua logo di-embed ke binary (rust-embed). Daftar id, ekstensi PNG, dan
//! varian `-dark` dihitung dari isi folder saat kompilasi, jadi menambah logo
//! cukup dengan menaruh berkas lalu build ulang. Id yang tidak punya file
//! memakai mark OpenAI-compatible (`custom.svg`), bukan monogram.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock, Mutex};

use gpui_kit::*;

#[derive(rust_embed::RustEmbed)]
#[folder = "assets/providers"]
#[include = "*.svg"]
#[include = "*.png"]
struct Files;

/// Asset source aplikasi: logo provider + aset ikon/font gpui-kit.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(name) = path.strip_prefix("providers/") {
            return Ok(Files::get(name).map(|file| file.data));
        }
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        if let Some(prefix) = path.strip_prefix("providers/") {
            return Ok(Files::iter()
                .filter(|name| name.starts_with(prefix))
                .map(|name| SharedString::from(name.to_string()))
                .collect());
        }
        gpui_kit::assets::Assets.list(path)
    }
}

type SvgCache = LazyLock<Mutex<HashMap<(String, u32), Arc<RenderImage>>>>;
type MarkCache = LazyLock<Mutex<HashMap<(bool, u32), Arc<RenderImage>>>>;

struct Index {
    known: HashSet<String>,
    png: HashSet<String>,
    dual: HashSet<String>,
}

static INDEX: LazyLock<Index> = LazyLock::new(|| {
    let mut known = HashSet::new();
    let mut png = HashSet::new();
    let mut dual = HashSet::new();
    for name in Files::iter() {
        let name = name.as_ref();
        let is_png = name.ends_with(".png");
        let Some(stem) = name
            .strip_suffix(".png")
            .or_else(|| name.strip_suffix(".svg"))
        else {
            continue;
        };
        if let Some(base) = stem.strip_suffix("-dark") {
            dual.insert(base.to_string());
            continue;
        }
        known.insert(stem.to_string());
        if is_png {
            png.insert(stem.to_string());
        }
    }
    Index { known, png, dual }
});

/// Raster SVG penuh warna. Elemen `svg()` GPUI hanya memakai alpha mask dan
/// mewarnai seluruh glyph dengan satu warna, jadi logo bergradien (OMP,
/// Mistral, Hugging Face) akan jadi kotak/siluet. Di sini SVG dirasterkan
/// lewat renderer yang sama dengan cache per (berkas, ukuran).
fn svg_image(cx: &gpui_kit::App, file: &str, size_px: u32) -> Option<Arc<RenderImage>> {
    static CACHE: SvgCache = LazyLock::new(|| Mutex::new(HashMap::new()));

    let key = (file.to_string(), size_px);
    if let Some(image) = CACHE.lock().ok()?.get(&key).cloned() {
        return Some(image);
    }

    let bytes = Files::get(file.strip_prefix("providers/")?)?;
    let renderer = cx.svg_renderer();
    let parsed = renderer.parse_svg(bytes.data.as_ref()).ok()?;
    let exact = size(DevicePixels(size_px as i32), DevicePixels(size_px as i32));
    let image = renderer
        .render_parsed(&parsed, SvgSize::ExactSize(exact))
        .ok()?;

    CACHE.lock().ok()?.insert(key, image.clone());
    Some(image)
}

/// Elemen logo berukuran `size` persegi. `dark` memilih varian `-dark` untuk
/// mark yang glyph-nya gelap (pi, hermes, ollama).
///
/// Menerima context view mana pun (`Context<App>`, `Context<AddView>`, …)
/// karena renderer SVG diambil dari `App`.
pub fn logo<C: std::ops::Deref<Target = gpui_kit::App>>(
    cx: &C,
    dark: bool,
    id: &str,
    size: f32,
) -> AnyElement {
    let asset = if INDEX.known.contains(id) {
        id
    } else {
        "custom"
    };
    let is_png = INDEX.png.contains(asset);
    let use_dark = dark && INDEX.dual.contains(asset);

    let extension = if is_png { "png" } else { "svg" };
    let file = if use_dark {
        format!("providers/{asset}-dark.{extension}")
    } else {
        format!("providers/{asset}.{extension}")
    };

    if is_png {
        return img(file).size(px(size)).into_any_element();
    }

    // 2x supaya tetap tajam saat jendela di-HiDPI; `.size()` mengecilkannya.
    let pixels = (size * 2.0).round().max(1.0) as u32;
    match svg_image(cx, &file, pixels) {
        Some(image) => img(image).size(px(size)).into_any_element(),
        None => div().size(px(size)).into_any_element(),
    }
}

/// Mark Hakonfig (identitas aplikasi), bukan monogram huruf.
///
/// Sumbernya `docs/brand/mark.svg`: H dari dua balok + palang, dengan
/// kenop maroon di kanan-bawah. SVG aslinya memakai `currentColor` dan CSS
/// var, yang tidak dikenal renderer GPUI — jadi di sini warna ditulis eksplisit
/// untuk dua tema, lalu dirasterkan seperti logo provider (supaya kenop tetap
/// maroon, bukan ikut jadi satu warna).
pub fn mark<C: std::ops::Deref<Target = gpui_kit::App>>(
    cx: &C,
    dark: bool,
    size: f32,
) -> AnyElement {
    static CACHE: MarkCache = LazyLock::new(|| Mutex::new(HashMap::new()));

    // 2x untuk HiDPI.
    let pixels = (size * 2.0).round().max(1.0) as u32;
    let key = (dark, pixels);
    if let Some(image) = CACHE.lock().ok().and_then(|c| c.get(&key).cloned()) {
        return img(image).size(px(size)).into_any_element();
    }

    let (stroke, knob) = if dark {
        ("#f6f1eb", "#dca3ac")
    } else {
        ("#26211b", "#9b3a4d")
    };
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="191 167 601 690">
  <g stroke="{stroke}" stroke-width="96" stroke-linecap="round" fill="none">
    <line x1="319.5" y1="295.5" x2="319.5" y2="751"/>
    <line x1="703.5" y1="272" x2="703.5" y2="727.5"/>
    <line x1="319.5" y1="511.5" x2="703.5" y2="511.5"/>
  </g>
  <circle cx="319.5" cy="295.5" r="88.5" fill="{stroke}"/>
  <circle cx="703.5" cy="727.5" r="89" fill="{knob}"/>
</svg>"##
    );

    let renderer = cx.svg_renderer();
    let Ok(parsed) = renderer.parse_svg(svg.as_bytes()) else {
        return div().size(px(size)).into_any_element();
    };
    let exact = gpui_kit::size(DevicePixels(pixels as i32), DevicePixels(pixels as i32));
    let Ok(image) = renderer.render_parsed(&parsed, SvgSize::ExactSize(exact)) else {
        return div().size(px(size)).into_any_element();
    };
    if let Ok(mut cache) = CACHE.lock() {
        cache.insert(key, image.clone());
    }
    img(image).size(px(size)).into_any_element()
}
