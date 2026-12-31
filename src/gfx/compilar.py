# Compila egui.hlsl a código de sombreado (DXBC) para no cargar el compilador al arrancar.
import ctypes, os
from ctypes import c_void_p, c_size_t, c_char_p, c_uint, POINTER, byref
here = os.path.dirname(os.path.abspath(__file__))
src = open(os.path.join(here, 'egui.hlsl'), 'rb').read()
d3d = ctypes.WinDLL('d3dcompiler_47')
class Blob:
    pass
def compile(entry, target, out):
    code = c_void_p(); err = c_void_p()
    hr = d3d.D3DCompile(src, c_size_t(len(src)), b'egui.hlsl', None, None, entry, target, c_uint(1 << 15 | 1 << 11), c_uint(0), byref(code), byref(err))
    def blob(p):
        vt = ctypes.cast(p, POINTER(POINTER(c_void_p))).contents
        ptr = ctypes.WINFUNCTYPE(c_void_p, c_void_p)(vt[3])(p)
        size = ctypes.WINFUNCTYPE(c_size_t, c_void_p)(vt[4])(p)
        return ctypes.string_at(ptr, size)
    if hr != 0:
        raise SystemExit(blob(err).decode(errors='replace'))
    open(os.path.join(here, out), 'wb').write(blob(code))
    print(out, len(blob(code)), 'bytes')
compile(b'vs', b'vs_4_0', 'egui_vs.cso')
compile(b'ps', b'ps_4_0', 'egui_ps.cso')
