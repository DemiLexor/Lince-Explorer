//! Los metadatos editables de un archivo (los mismos que la pestaña «Detalles» de Propiedades en
//! Windows): título, asunto, autores, etiquetas, comentarios y calificación. Se leen y escriben
//! con el sistema de propiedades del shell, que sabe guardarlos en JPG, PNG, TIFF, Office, MP3…

use std::path::Path;

use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Storage::EnhancedStorage::{PKEY_Author, PKEY_Comment, PKEY_Keywords, PKEY_Rating, PKEY_Subject, PKEY_Title};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Com::StructuredStorage::{InitPropVariantFromStringVector, PROPVARIANT};
use windows::Win32::UI::Shell::PropertiesSystem::{GPS_BESTEFFORT, GPS_READWRITE, IPropertyStore, PDFF_DEFAULT, PSCoerceToCanonicalValue, PSFormatForDisplayAlloc, SHGetPropertyStoreFromParsingName};
use windows::core::PCWSTR;

use super::wide::wide;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Meta {
    pub title: String,
    pub subject: String,
    /// Separados por «; », como los enseña Windows.
    pub authors: String,
    pub keywords: String,
    pub comment: String,
    /// 0 (sin calificar) a 5 estrellas.
    pub stars: u8,
}

fn text(store: &IPropertyStore, key: &PROPERTYKEY) -> String {
    unsafe {
        let Ok(pv) = store.GetValue(key) else { return String::new() };
        let Ok(s) = PSFormatForDisplayAlloc(key, &pv, PDFF_DEFAULT) else { return String::new() };
        let t = s.to_string().unwrap_or_default();
        CoTaskMemFree(Some(s.0 as *const _));
        t.trim().to_string()
    }
}

pub fn read(path: &Path) -> Result<Meta, String> {
    let w = wide(path);
    unsafe {
        let store: IPropertyStore = SHGetPropertyStoreFromParsingName(PCWSTR(w.as_ptr()), None, GPS_BESTEFFORT).map_err(|e| e.message())?;
        // La calificación se guarda de 1 a 99 (1, 25, 50, 75, 99 = 1…5 estrellas).
        let rating: u32 = store.GetValue(&PKEY_Rating).ok().and_then(|v| u32::try_from(&v).ok()).unwrap_or(0);
        let stars = match rating {
            0 => 0,
            1..=12 => 1,
            13..=37 => 2,
            38..=62 => 3,
            63..=87 => 4,
            _ => 5,
        };
        Ok(Meta {
            title: text(&store, &PKEY_Title),
            subject: text(&store, &PKEY_Subject),
            authors: text(&store, &PKEY_Author),
            keywords: text(&store, &PKEY_Keywords),
            comment: text(&store, &PKEY_Comment),
            stars,
        })
    }
}

/// ¿Admite escribir metadatos? (Windows solo sabe en algunos formatos.)
pub fn writable(path: &Path) -> bool {
    let w = wide(path);
    unsafe { SHGetPropertyStoreFromParsingName::<_, _, IPropertyStore>(PCWSTR(w.as_ptr()), None, GPS_READWRITE).is_ok() }
}

/// Guarda lo que cambió respecto a `old`.
pub fn write(path: &Path, old: &Meta, new: &Meta) -> Result<(), String> {
    let w = wide(path);
    unsafe {
        let store: IPropertyStore = SHGetPropertyStoreFromParsingName(PCWSTR(w.as_ptr()), None, GPS_READWRITE).map_err(|_| "Windows no puede guardar metadatos en este tipo de archivo".to_string())?;
        let set = |key: &PROPERTYKEY, mut pv: PROPVARIANT| -> Result<(), String> {
            let _ = PSCoerceToCanonicalValue(key, &mut pv);
            store.SetValue(key, &pv).map_err(|e| e.message())
        };
        let list = |s: &str| -> Result<PROPVARIANT, String> {
            let items: Vec<Vec<u16>> = s.split([';', ',']).map(str::trim).filter(|x| !x.is_empty()).map(wide).collect();
            let ptrs: Vec<PCWSTR> = items.iter().map(|v| PCWSTR(v.as_ptr())).collect();
            InitPropVariantFromStringVector(Some(&ptrs)).map_err(|e| e.message())
        };
        if old.title != new.title {
            set(&PKEY_Title, PROPVARIANT::from(new.title.as_str()))?;
        }
        if old.subject != new.subject {
            set(&PKEY_Subject, PROPVARIANT::from(new.subject.as_str()))?;
        }
        if old.comment != new.comment {
            set(&PKEY_Comment, PROPVARIANT::from(new.comment.as_str()))?;
        }
        if old.authors != new.authors {
            set(&PKEY_Author, list(&new.authors)?)?;
        }
        if old.keywords != new.keywords {
            set(&PKEY_Keywords, list(&new.keywords)?)?;
        }
        if old.stars != new.stars {
            let r: u32 = [0, 1, 25, 50, 75, 99][new.stars.min(5) as usize];
            set(&PKEY_Rating, PROPVARIANT::from(r))?;
        }
        store.Commit().map_err(|e| format!("No se pudieron guardar: {}", e.message()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jpeg_metadata_round_trip() {
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED);
        }
        let dir = std::env::temp_dir().join(format!("lince-props-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("foto.jpg");
        image::RgbImage::from_pixel(32, 24, image::Rgb([200, 120, 40])).save(&f).unwrap();
        let old = read(&f).unwrap();
        assert!(writable(&f));
        let new = Meta { title: "Atardecer".into(), authors: "Ana; Luis".into(), keywords: "viaje, sierra".into(), comment: "Prueba ñ".into(), stars: 4, ..old.clone() };
        write(&f, &old, &new).unwrap();
        let back = read(&f).unwrap();
        assert_eq!(back.title, "Atardecer");
        assert_eq!(back.comment, "Prueba ñ");
        assert_eq!(back.stars, 4);
        assert!(back.authors.contains("Ana") && back.authors.contains("Luis"), "{}", back.authors);
        assert!(back.keywords.contains("sierra"), "{}", back.keywords);
        // Y quitar los metadatos deja la imagen sin ellos.
        let clean = crate::imgtools::apply(&f, &crate::imgtools::Op::StripMetadata).unwrap();
        assert!(read(&clean).unwrap().title.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
