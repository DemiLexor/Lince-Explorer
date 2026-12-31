// Pinta las mallas de egui. Posiciones en puntos, colores y texturas en sRGB premultiplicado:
// se mezcla en espacio gamma, como egui_glow, para que se vea igual.
// Compilado a egui_vs.cso / egui_ps.cso con `python compilar.py` (usa d3dcompiler_47 de Windows).
cbuffer Pantalla : register(b0) { float2 puntos; float2 relleno; };
struct Entrada { float2 pos : POSITION; float2 uv : TEXCOORD; float4 color : COLOR; };
struct Salida { float4 pos : SV_POSITION; float2 uv : TEXCOORD; float4 color : COLOR; };
Salida vs(Entrada e) {
    Salida s;
    s.pos = float4(2.0 * e.pos.x / puntos.x - 1.0, 1.0 - 2.0 * e.pos.y / puntos.y, 0.0, 1.0);
    s.uv = e.uv;
    s.color = e.color;
    return s;
}
Texture2D textura : register(t0);
SamplerState muestreo : register(s0);
float4 ps(Salida s) : SV_TARGET { return s.color * textura.Sample(muestreo, s.uv); }
