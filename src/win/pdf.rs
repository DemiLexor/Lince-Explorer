//! Páginas de un PDF como imágenes, con el lector de PDF que trae Windows (`Windows.Data.Pdf`):
//! sin librerías externas. Bloqueante: llamar desde un hilo de trabajo.

use std::path::Path;

use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapDecoder, BitmapPixelFormat, BitmapTransform, ColorManagementMode, ExifOrientationMode};
use windows::Storage::StorageFile;
use windows::Storage::Streams::InMemoryRandomAccessStream;
use windows::core::HSTRING;

use super::preview::Frame;

/// Abre el PDF y devuelve cuántas páginas tiene.
fn open(path: &Path) -> windows::core::Result<PdfDocument> {
    let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path.as_os_str()))?.join()?;
    PdfDocument::LoadFromFileAsync(&file)?.join()
}

fn render_page(doc: &PdfDocument, i: u32, width: u32) -> windows::core::Result<Frame> {
    let page = doc.GetPage(i)?;
    let opts = PdfPageRenderOptions::new()?;
    // Ni más ancho que la página a 2× ni más que lo pedido.
    let natural = (page.Size()?.Width * 2.0) as u32;
    opts.SetDestinationWidth(width.min(natural.max(200)))?;
    let stream = InMemoryRandomAccessStream::new()?;
    page.RenderWithOptionsToStreamAsync(&stream, &opts)?.join()?;
    stream.Seek(0)?;
    let dec = BitmapDecoder::CreateAsync(&stream)?.join()?;
    let (w, h) = (dec.PixelWidth()? as usize, dec.PixelHeight()? as usize);
    let px = dec
        .GetPixelDataTransformedAsync(BitmapPixelFormat::Rgba8, BitmapAlphaMode::Straight, &BitmapTransform::new()?, ExifOrientationMode::IgnoreExifOrientation, ColorManagementMode::DoNotColorManage)?
        .join()?
        .DetachPixelData()?;
    let mut rgba = px.to_vec();
    // Las páginas sin fondo vienen transparentes: sobre blanco, como en papel.
    for p in rgba.chunks_exact_mut(4) {
        let a = p[3] as u32;
        if a < 255 {
            for c in &mut p[..3] {
                *c = ((*c as u32 * a + 255 * (255 - a)) / 255) as u8;
            }
            p[3] = 255;
        }
    }
    Ok(Frame { size: [w, h], rgba })
}

/// Dibuja las primeras `max_pages` páginas a `width` píxeles de ancho, una a una (para enseñarlas
/// según llegan). Devuelve el total de páginas.
pub fn pages(path: &Path, width: u32, max_pages: usize, alive: &dyn Fn() -> bool, on_page: &mut dyn FnMut(usize, usize, Frame)) -> Option<usize> {
    let doc = open(path).ok()?;
    let total = doc.PageCount().ok()? as usize;
    for i in 0..total.min(max_pages) {
        if !alive() {
            break;
        }
        if let Ok(f) = render_page(&doc, i as u32, width) {
            on_page(i, total, f);
        }
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    /// Con un PDF real: `EXPLO_PDF=<archivo.pdf> cargo test -- --ignored pdf_real`.
    #[test]
    #[ignore]
    fn pdf_real() {
        let p = std::path::PathBuf::from(std::env::var("EXPLO_PDF").expect("EXPLO_PDF"));
        let t = std::time::Instant::now();
        let mut got = Vec::new();
        let total = super::pages(&p, 600, 3, &|| true, &mut |i, _, f| got.push((i, f.size))).unwrap();
        println!("{total} páginas; {got:?} en {:?}", t.elapsed());
        assert!(total > 0 && !got.is_empty());
        assert!(got[0].1[0] > 100);
    }
}
