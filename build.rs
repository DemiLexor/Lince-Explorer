//! Icono del lince y datos de la versión dentro de lince.exe (los que enseña el Explorador de
//! Windows en Propiedades › Detalles).
fn main() {
    println!("cargo:rerun-if-changed=assets/lince.ico");
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/lince.ico")
            .set("ProductName", "Lince Explorer")
            .set("FileDescription", "Lince Explorer")
            .set("InternalName", "lince")
            .set("OriginalFilename", "lince.exe")
            .set("CompanyName", "CloudBird Technologies")
            .set("LegalCopyright", "© 2026 DemiLexor · CloudBird Technologies (MIT)");
        if let Err(e) = res.compile() {
            println!("cargo:warning=sin icono en el ejecutable: {e}");
        }
    }
}
