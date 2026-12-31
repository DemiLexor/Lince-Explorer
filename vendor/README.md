# Dependencias con parche

- `egui-winit/`: copia de egui-winit 0.38.1 (licencia MIT o Apache-2.0, © los autores de egui,
  https://github.com/emilk/egui) con un cambio de una línea para que AltGr escriba texto en
  Windows. Busca `PARCHE` en `src/lib.rs`. Se activa con `[patch.crates-io]` en el `Cargo.toml`
  del explorador. Al actualizar egui, comprobar si sigue haciendo falta.
