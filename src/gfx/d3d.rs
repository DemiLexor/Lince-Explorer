//! Pinta lo que dibuja egui con Direct3D 11.
//!
//! Con OpenGL (eframe + glow) la ventana tardaba ~200 ms en tener contexto y el controlador se
//! quedaba con ~150 MB privados; Direct3D 11 crea el dispositivo en unos milisegundos y apenas
//! ocupa. Es lo mínimo que necesita egui: un sombreado, texturas, mallas con recorte.

use std::collections::HashMap;

use egui::{ClippedPrimitive, TextureId, TexturesDelta, epaint::Primitive};
use windows::Win32::Foundation::{HMODULE, HWND, RECT};
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP, D3D_FEATURE_LEVEL_10_0, D3D_FEATURE_LEVEL_10_1, D3D_FEATURE_LEVEL_11_0,
    D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST,
};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::core::{Interface, PCSTR};

const VS: &[u8] = include_bytes!("egui_vs.cso");
const PS: &[u8] = include_bytes!("egui_ps.cso");

struct Texture {
    tex: ID3D11Texture2D,
    srv: ID3D11ShaderResourceView,
    options: egui::TextureOptions,
    size: [usize; 2],
}

pub struct Painter {
    device: ID3D11Device,
    ctx: ID3D11DeviceContext,
    swap: Option<IDXGISwapChain1>,
    /// Con fondo translúcido: la cadena va por DirectComposition (con alfa) en vez de a la ventana.
    comp: Option<Comp>,
    hwnd: HWND,
    /// Lo que no se pinta deja ver el fondo de Windows (Mica, Acrylic) detrás.
    pub translucent: bool,
    rtv: Option<ID3D11RenderTargetView>,
    size: [u32; 2],
    vs: ID3D11VertexShader,
    ps: ID3D11PixelShader,
    layout: ID3D11InputLayout,
    blend: ID3D11BlendState,
    raster: ID3D11RasterizerState,
    consts: ID3D11Buffer,
    vb: Option<(ID3D11Buffer, usize)>,
    ib: Option<(ID3D11Buffer, usize)>,
    textures: HashMap<TextureId, Texture>,
    samplers: HashMap<egui::TextureOptions, ID3D11SamplerState>,
    pub warp: bool,
    /// Copia de las texturas (solo en el arranque con WARP, para pasarlas a la tarjeta).
    copies: Option<HashMap<TextureId, egui::epaint::ImageDelta>>,
}

/// El árbol de DirectComposition que pone la cadena de intercambio encima de la ventana.
struct Comp {
    _device: windows::Win32::Graphics::DirectComposition::IDCompositionDevice,
    _target: windows::Win32::Graphics::DirectComposition::IDCompositionTarget,
    _visual: windows::Win32::Graphics::DirectComposition::IDCompositionVisual,
}

/// Con fondo translúcido (lo pide la aplicación antes de crear la ventana o al cambiarlo).
pub static TRANSLUCENT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn out<T>(f: impl FnOnce(*mut Option<T>) -> windows::core::Result<()>) -> windows::core::Result<T> {
    let mut v = None;
    f(&mut v)?;
    v.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_POINTER))
}

/// Un dispositivo ya creado, para pasarlo del hilo que lo crea al de la ventana.
pub struct Device {
    device: ID3D11Device,
    ctx: ID3D11DeviceContext,
    pub warp: bool,
}
// SAFETY: se crea sin `SINGLETHREADED` y solo lo usa un hilo cada vez (se entrega y ya).
unsafe impl Send for Device {}

impl Device {
    /// El de la tarjeta (o WARP si no hay tarjeta: escritorio remoto, máquina virtual).
    pub fn hardware() -> windows::core::Result<Self> {
        Self::make(D3D_DRIVER_TYPE_HARDWARE).or_else(|_| Self::make(D3D_DRIVER_TYPE_WARP))
    }
    /// El de Windows que dibuja con el procesador: listo en ~10 ms.
    pub fn warp() -> windows::core::Result<Self> {
        Self::make(D3D_DRIVER_TYPE_WARP)
    }
    fn make(driver: windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE) -> windows::core::Result<Self> {
        let levels = [D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_10_1, D3D_FEATURE_LEVEL_10_0];
        let (mut device, mut ctx) = (None, None);
        unsafe {
            D3D11CreateDevice(
                None,
                driver,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                Some(&levels),
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut ctx),
            )?;
        }
        Ok(Self { device: device.unwrap(), ctx: ctx.unwrap(), warp: driver == D3D_DRIVER_TYPE_WARP })
    }
}

impl Device {
    /// Hace una vez lo que tarda la primera vez (la cadena de intercambio de la tarjeta: ~50 ms
    /// aquí) con una ventana escondida, en el hilo del dispositivo y no al cambiar de WARP.
    pub fn warm_up(&self) {
        use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WS_POPUP};
        use windows::core::w;
        unsafe {
            let Ok(hwnd) = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), None, WS_POPUP, 0, 0, 8, 8, None, None, None, None) else { return };
            if let Ok(p) = Painter::new_with(hwnd, [8, 8], Device { device: self.device.clone(), ctx: self.ctx.clone(), warp: self.warp }, false, false) {
                drop(p);
            }
            let _ = DestroyWindow(hwnd);
        }
    }
}

impl Painter {
    /// `keep`: guardar copia de las texturas para pasarlas a otro dispositivo después.
    pub fn new(hwnd: HWND, size: [u32; 2], dev: Device, keep: bool) -> windows::core::Result<Self> {
        Self::new_with(hwnd, size, dev, keep, TRANSLUCENT.load(std::sync::atomic::Ordering::Relaxed))
    }

    /// La cadena de intercambio: a la ventana (opaca) o por DirectComposition con alfa
    /// premultiplicado, para que Windows pinte su material (Mica, Acrylic) donde no hay nada.
    fn make_swap(device: &ID3D11Device, hwnd: HWND, size: [u32; 2], translucent: bool) -> windows::core::Result<(IDXGISwapChain1, Option<Comp>)> {
        use windows::Win32::Graphics::DirectComposition::*;
        unsafe {
            let dxgi: IDXGIDevice = device.cast()?;
            let adapter = dxgi.GetAdapter()?;
            let factory: IDXGIFactory2 = adapter.GetParent()?;
            let mut desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: size[0].max(1),
                Height: size[1].max(1),
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 2,
                Scaling: DXGI_SCALING_STRETCH,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                AlphaMode: DXGI_ALPHA_MODE_IGNORE,
                Flags: 0,
                ..Default::default()
            };
            if translucent {
                desc.AlphaMode = DXGI_ALPHA_MODE_PREMULTIPLIED;
                let swap = factory.CreateSwapChainForComposition(device, &desc, None)?;
                let cdev: IDCompositionDevice = DCompositionCreateDevice(&dxgi)?;
                let target = cdev.CreateTargetForHwnd(hwnd, true)?;
                let visual = cdev.CreateVisual()?;
                visual.SetContent(&swap)?;
                target.SetRoot(&visual)?;
                cdev.Commit()?;
                return Ok((swap, Some(Comp { _device: cdev, _target: target, _visual: visual })));
            }
            let swap = factory.CreateSwapChainForHwnd(device, hwnd, &desc, None, None)?;
            let _ = factory.MakeWindowAssociation(hwnd, DXGI_MWA_NO_ALT_ENTER);
            Ok((swap, None))
        }
    }

    pub fn new_with(hwnd: HWND, size: [u32; 2], dev: Device, keep: bool, translucent: bool) -> windows::core::Result<Self> {
        unsafe {
            let Device { device, ctx, warp } = dev;
            // Si la composición falla (equipos muy antiguos, escritorio remoto), opaca.
            let (swap, comp, translucent) = match Self::make_swap(&device, hwnd, size, translucent) {
                Ok((s, c)) => (s, c, translucent),
                Err(_) if translucent => {
                    let (s, c) = Self::make_swap(&device, hwnd, size, false)?;
                    (s, c, false)
                }
                Err(e) => return Err(e),
            };
            crate::trace::mark(if translucent { "d3d: cadena de intercambio (translúcida)" } else { "d3d: cadena de intercambio" });

            let vs = out(|p| device.CreateVertexShader(VS, None, Some(p)))?;
            let ps = out(|p| device.CreatePixelShader(PS, None, Some(p)))?;
            let elem = |name: &'static [u8], format, offset| D3D11_INPUT_ELEMENT_DESC {
                SemanticName: PCSTR(name.as_ptr()),
                SemanticIndex: 0,
                Format: format,
                InputSlot: 0,
                AlignedByteOffset: offset,
                InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
                InstanceDataStepRate: 0,
            };
            let elems = [
                elem(b"POSITION\0", DXGI_FORMAT_R32G32_FLOAT, 0),
                elem(b"TEXCOORD\0", DXGI_FORMAT_R32G32_FLOAT, 8),
                elem(b"COLOR\0", DXGI_FORMAT_R8G8B8A8_UNORM, 16),
            ];
            let layout = out(|p| device.CreateInputLayout(&elems, VS, Some(p)))?;

            // Alfa premultiplicado, como egui_glow.
            let mut bd = D3D11_BLEND_DESC::default();
            bd.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
                BlendEnable: true.into(),
                SrcBlend: D3D11_BLEND_ONE,
                DestBlend: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOp: D3D11_BLEND_OP_ADD,
                SrcBlendAlpha: D3D11_BLEND_INV_DEST_ALPHA,
                DestBlendAlpha: D3D11_BLEND_ONE,
                BlendOpAlpha: D3D11_BLEND_OP_ADD,
                RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
            };
            let blend = out(|p| device.CreateBlendState(&bd, Some(p)))?;
            let rd = D3D11_RASTERIZER_DESC {
                FillMode: D3D11_FILL_SOLID,
                CullMode: D3D11_CULL_NONE,
                ScissorEnable: true.into(),
                DepthClipEnable: false.into(),
                ..Default::default()
            };
            let raster = out(|p| device.CreateRasterizerState(&rd, Some(p)))?;
            let cd = D3D11_BUFFER_DESC {
                ByteWidth: 16,
                Usage: D3D11_USAGE_DYNAMIC,
                BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
                ..Default::default()
            };
            let consts = out(|p| device.CreateBuffer(&cd, None, Some(p)))?;

            let mut s = Self {
                device,
                ctx,
                swap: Some(swap),
                comp,
                hwnd,
                translucent,
                rtv: None,
                size: [size[0].max(1), size[1].max(1)],
                vs,
                ps,
                layout,
                blend,
                raster,
                consts,
                vb: None,
                ib: None,
                textures: HashMap::new(),
                samplers: HashMap::new(),
                warp,
                copies: keep.then(HashMap::new),
            };
            s.make_rtv()?;
            Ok(s)
        }
    }

    fn make_rtv(&mut self) -> windows::core::Result<()> {
        unsafe {
            let Some(swap) = &self.swap else { return Ok(()) };
            let back: ID3D11Texture2D = swap.GetBuffer(0)?;
            self.rtv = Some(out(|p| self.device.CreateRenderTargetView(&back, None, Some(p)))?);
        }
        Ok(())
    }

    pub fn resize(&mut self, size: [u32; 2]) {
        let size = [size[0].max(1), size[1].max(1)];
        if size == self.size {
            return;
        }
        self.size = size;
        self.rtv = None;
        unsafe {
            self.ctx.OMSetRenderTargets(None, None);
            self.ctx.Flush();
            if let Some(swap) = &self.swap
                && swap.ResizeBuffers(0, size[0], size[1], DXGI_FORMAT_UNKNOWN, DXGI_SWAP_CHAIN_FLAG(0)).is_ok()
            {
                let _ = self.make_rtv();
            }
        }
    }

    fn sampler(&mut self, o: egui::TextureOptions) -> Option<ID3D11SamplerState> {
        if let Some(s) = self.samplers.get(&o) {
            return Some(s.clone());
        }
        use egui::{TextureFilter as F, TextureWrapMode as W};
        let filter = match (o.minification, o.magnification) {
            (F::Linear, F::Linear) => D3D11_FILTER_MIN_MAG_MIP_LINEAR,
            (F::Nearest, F::Nearest) => D3D11_FILTER_MIN_MAG_MIP_POINT,
            (F::Linear, F::Nearest) => D3D11_FILTER_MIN_LINEAR_MAG_MIP_POINT,
            (F::Nearest, F::Linear) => D3D11_FILTER_MIN_POINT_MAG_LINEAR_MIP_POINT,
        };
        let addr = match o.wrap_mode {
            W::ClampToEdge => D3D11_TEXTURE_ADDRESS_CLAMP,
            W::Repeat => D3D11_TEXTURE_ADDRESS_WRAP,
            W::MirroredRepeat => D3D11_TEXTURE_ADDRESS_MIRROR,
        };
        let d = D3D11_SAMPLER_DESC {
            Filter: filter,
            AddressU: addr,
            AddressV: addr,
            AddressW: addr,
            MaxAnisotropy: 1,
            ComparisonFunc: D3D11_COMPARISON_NEVER,
            MaxLOD: f32::MAX,
            ..Default::default()
        };
        let s = out(|p| unsafe { self.device.CreateSamplerState(&d, Some(p)) }).ok()?;
        self.samplers.insert(o, s.clone());
        Some(s)
    }

    fn set_texture(&mut self, id: TextureId, delta: &egui::epaint::ImageDelta) {
        if let Some(c) = &mut self.copies {
            keep_copy(c, id, delta);
        }
        let egui::ImageData::Color(img) = &delta.image;
        let [w, h] = img.resolution();
        if w == 0 || h == 0 {
            return;
        }
        let data = img.pixels().as_ptr() as *const std::ffi::c_void;
        unsafe {
            if let Some(pos) = delta.pos {
                // Un trozo de una que ya existe (el atlas de letras al crecer).
                if let Some(t) = self.textures.get(&id) {
                    let b = D3D11_BOX {
                        left: pos[0] as u32,
                        top: pos[1] as u32,
                        front: 0,
                        right: (pos[0] + w) as u32,
                        bottom: (pos[1] + h) as u32,
                        back: 1,
                    };
                    if pos[0] + w <= t.size[0] && pos[1] + h <= t.size[1] {
                        self.ctx.UpdateSubresource(&t.tex, 0, Some(&b), data, (w * 4) as u32, 0);
                    }
                }
                return;
            }
            let d = D3D11_TEXTURE2D_DESC {
                Width: w as u32,
                Height: h as u32,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
                ..Default::default()
            };
            let init = D3D11_SUBRESOURCE_DATA { pSysMem: data, SysMemPitch: (w * 4) as u32, SysMemSlicePitch: 0 };
            let Ok(tex) = out(|p| self.device.CreateTexture2D(&d, Some(&init), Some(p))) else { return };
            let Ok(srv) = out(|p| self.device.CreateShaderResourceView(&tex, None, Some(p))) else { return };
            self.textures.insert(id, Texture { tex, srv, options: delta.options, size: [w, h] });
        }
    }

    /// Que un búfer dinámico tenga sitio para `bytes`; crece al doble cuando hace falta.
    fn ensure(device: &ID3D11Device, slot: &mut Option<(ID3D11Buffer, usize)>, bytes: usize, bind: D3D11_BIND_FLAG) -> Option<ID3D11Buffer> {
        if let Some((b, cap)) = slot
            && *cap >= bytes
        {
            return Some(b.clone());
        }
        let cap = bytes.next_power_of_two().max(64 * 1024);
        let d = D3D11_BUFFER_DESC {
            ByteWidth: cap as u32,
            Usage: D3D11_USAGE_DYNAMIC,
            BindFlags: bind.0 as u32,
            CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
            ..Default::default()
        };
        let b = out(|p| unsafe { device.CreateBuffer(&d, None, Some(p)) }).ok()?;
        *slot = Some((b.clone(), cap));
        Some(b)
    }

    fn upload<T: Copy>(&self, buf: &ID3D11Buffer, items: impl Iterator<Item = (usize, *const T, usize)>) -> bool {
        unsafe {
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            if self.ctx.Map(buf, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut m)).is_err() {
                return false;
            }
            let dst = m.pData as *mut T;
            for (at, src, n) in items {
                std::ptr::copy_nonoverlapping(src, dst.add(at), n);
            }
            self.ctx.Unmap(buf, 0);
        }
        true
    }

    /// Sube las texturas nuevas, pinta y presenta.
    pub fn paint(&mut self, clear: [f32; 4], ppp: f32, prims: &[ClippedPrimitive], deltas: &TexturesDelta) {
        for (id, ds) in &deltas.set {
            for d in ds {
                self.set_texture(*id, d);
            }
        }
        let Some(rtv) = self.rtv.clone() else { return };
        let [w, h] = self.size;
        let meshes: Vec<(&egui::Rect, &egui::epaint::Mesh)> = prims
            .iter()
            .filter_map(|p| match &p.primitive {
                Primitive::Mesh(m) if !m.indices.is_empty() => Some((&p.clip_rect, m)),
                _ => None,
            })
            .collect();
        let nv: usize = meshes.iter().map(|(_, m)| m.vertices.len()).sum();
        let ni: usize = meshes.iter().map(|(_, m)| m.indices.len()).sum();
        unsafe {
            let ctx = self.ctx.clone();
            ctx.OMSetRenderTargets(Some(&[Some(rtv.clone())]), None);
            ctx.ClearRenderTargetView(&rtv, &clear);
            ctx.RSSetViewports(Some(&[D3D11_VIEWPORT { TopLeftX: 0.0, TopLeftY: 0.0, Width: w as f32, Height: h as f32, MinDepth: 0.0, MaxDepth: 1.0 }]));
            if nv > 0 {
                let vb = Self::ensure(&self.device, &mut self.vb, nv * std::mem::size_of::<egui::epaint::Vertex>(), D3D11_BIND_VERTEX_BUFFER);
                let ib = Self::ensure(&self.device, &mut self.ib, ni * 4, D3D11_BIND_INDEX_BUFFER);
                if let (Some(vb), Some(ib)) = (vb, ib) {
                    let mut at = 0;
                    let ok_v = self.upload(
                        &vb,
                        meshes.iter().map(|(_, m)| {
                            let r = (at, m.vertices.as_ptr(), m.vertices.len());
                            at += m.vertices.len();
                            r
                        }),
                    );
                    let mut at = 0;
                    let ok_i = self.upload(
                        &ib,
                        meshes.iter().map(|(_, m)| {
                            let r = (at, m.indices.as_ptr(), m.indices.len());
                            at += m.indices.len();
                            r
                        }),
                    );
                    // Tamaño de la pantalla en puntos para el sombreado.
                    let mut m = D3D11_MAPPED_SUBRESOURCE::default();
                    if ctx.Map(&self.consts, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut m)).is_ok() {
                        *(m.pData as *mut [f32; 4]) = [w as f32 / ppp, h as f32 / ppp, 0.0, 0.0];
                        ctx.Unmap(&self.consts, 0);
                    }
                    if ok_v && ok_i {
                        let stride = std::mem::size_of::<egui::epaint::Vertex>() as u32;
                        ctx.IASetInputLayout(&self.layout);
                        ctx.IASetVertexBuffers(0, 1, Some(&Some(vb)), Some(&stride), Some(&0));
                        ctx.IASetIndexBuffer(&ib, DXGI_FORMAT_R32_UINT, 0);
                        ctx.IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
                        ctx.VSSetShader(&self.vs, None);
                        ctx.VSSetConstantBuffers(0, Some(&[Some(self.consts.clone())]));
                        ctx.PSSetShader(&self.ps, None);
                        ctx.OMSetBlendState(&self.blend, None, u32::MAX);
                        ctx.RSSetState(&self.raster);
                        let (mut v0, mut i0) = (0usize, 0usize);
                        let mut bound: Option<TextureId> = None;
                        for (clip, mesh) in &meshes {
                            let (nv, ni) = (mesh.vertices.len(), mesh.indices.len());
                            let r = RECT {
                                left: (clip.min.x * ppp).round().clamp(0.0, w as f32) as i32,
                                top: (clip.min.y * ppp).round().clamp(0.0, h as f32) as i32,
                                right: (clip.max.x * ppp).round().clamp(0.0, w as f32) as i32,
                                bottom: (clip.max.y * ppp).round().clamp(0.0, h as f32) as i32,
                            };
                            if r.right > r.left && r.bottom > r.top {
                                if bound != Some(mesh.texture_id) {
                                    let tex = self.textures.get(&mesh.texture_id).map(|t| (t.srv.clone(), t.options));
                                    if let Some((srv, opts)) = tex {
                                        let s = self.sampler(opts);
                                        ctx.PSSetShaderResources(0, Some(&[Some(srv)]));
                                        ctx.PSSetSamplers(0, Some(&[s]));
                                        bound = Some(mesh.texture_id);
                                    } else {
                                        bound = None;
                                    }
                                }
                                if bound.is_some() {
                                    ctx.RSSetScissorRects(Some(&[r]));
                                    ctx.DrawIndexed(ni as u32, i0 as u32, v0 as i32);
                                }
                            }
                            v0 += nv;
                            i0 += ni;
                        }
                    }
                }
            }
        }
        for id in &deltas.free {
            self.textures.remove(id);
            if let Some(c) = &mut self.copies {
                c.remove(id);
            }
        }
        // Sin esperar al refresco de la pantalla: el bucle ya no pinta más de un fotograma por
        // refresco (ver `Runner::frame_interval`), y así el hilo de la interfaz nunca se queda
        // parado aquí hasta 16 ms mientras llegan listados o mensajes.
        if let Some(swap) = &self.swap {
            let _ = unsafe { swap.Present(0, DXGI_PRESENT(0)) };
        }
    }

    /// Cambia entre opaca y translúcida rehaciendo la cadena de intercambio.
    pub fn set_translucent(&mut self, on: bool) {
        if on == self.translucent {
            return;
        }
        self.rtv = None;
        unsafe {
            self.ctx.OMSetRenderTargets(None, None);
            self.ctx.ClearState();
            self.ctx.Flush();
        }
        self.comp = None;
        self.swap = None;
        let made = Self::make_swap(&self.device, self.hwnd, self.size, on).map(|(s, c)| (s, c, on)).or_else(|_| Self::make_swap(&self.device, self.hwnd, self.size, false).map(|(s, c)| (s, c, false)));
        crate::trace::mark(&format!("d3d: translúcida {on} -> {:?}", made.as_ref().map(|m| m.2)));
        if let Ok((s, c, t)) = made {
            self.swap = Some(s);
            self.comp = c;
            self.translucent = t;
            let _ = self.make_rtv();
        }
    }

    /// Las texturas guardadas, para dárselas al dispositivo siguiente.
    pub fn take_copies(&mut self) -> Vec<(TextureId, egui::epaint::ImageDelta)> {
        self.copies.take().map(|c| c.into_iter().collect()).unwrap_or_default()
    }

    pub fn adopt(&mut self, textures: Vec<(TextureId, egui::epaint::ImageDelta)>) {
        for (id, d) in textures {
            self.set_texture(id, &d);
        }
    }

    /// Suelta lo que el controlador guarda para pintar (al esconder la ventana).
    pub fn trim(&mut self) {
        unsafe {
            self.ctx.ClearState();
            self.ctx.Flush();
            if let Ok(d) = self.device.cast::<IDXGIDevice3>() {
                d.Trim();
            }
        }
        self.vb = None;
        self.ib = None;
    }
}

/// Lleva al día la copia de una textura: entera, o un trozo pegado encima.
fn keep_copy(c: &mut HashMap<TextureId, egui::epaint::ImageDelta>, id: TextureId, d: &egui::epaint::ImageDelta) {
    let Some(pos) = d.pos else {
        c.insert(id, d.clone());
        return;
    };
    let Some(full) = c.get_mut(&id) else { return };
    let egui::ImageData::Color(dst) = &mut full.image;
    let egui::ImageData::Color(src) = &d.image;
    let dst = std::sync::Arc::make_mut(dst);
    let [dw, dh] = dst.resolution();
    let [sw, sh] = src.resolution();
    if pos[0] + sw > dw || pos[1] + sh > dh {
        return;
    }
    let px = dst.pixels_mut();
    for y in 0..sh {
        let at = (pos[1] + y) * dw + pos[0];
        px[at..at + sw].copy_from_slice(&src.pixels()[y * sw..(y + 1) * sw]);
    }
}
