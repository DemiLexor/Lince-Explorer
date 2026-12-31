# Rendimiento

Medido en el equipo de desarrollo (Ryzen, NVMe, NVIDIA GT 1030, Windows 11).

## Abrir carpetas y operaciones (30/12/2026)

Compilado en *release* (Ryzen, NVMe, NVIDIA GT 1030). Cómo se mide: se abre la carpeta, la ventana se lleva a
1200×800, se captura con `PrintWindow` cada 25 ms y «lista» es el último cambio antes de 500 ms
quietos. Mediana de 3 tras una de calentamiento. Memoria = la que cuenta el Administrador de
tareas. En el arranque en frío no se carga el índice de unidades (empieza a los 4 s).

| Abrir en frío: ventana / lista / memoria | Explorador |
|---|---|
| Carpeta vacía | 124 ms / **151 ms** / **21 MB** |
| 1.000 archivos | 120 ms / **154 ms** / **26 MB** |
| 10.000 archivos | 123 ms / **162 ms** / **26 MB** |
| 100.000 archivos | 123 ms / **179 ms** / **33 MB** |

| Abrir con el proceso en segundo plano | Explorador |
|---|---|
| Carpeta vacía | 90 ms / **103 ms** / **5 MB** |
| 1.000 archivos | 94 ms / **107 ms** / **7 MB** |
| 10.000 archivos | 90 ms / **105 ms** / **8 MB** |
| 100.000 archivos | 98 ms / **112 ms** / **18 MB** |

| Operaciones | Explorador | Motor de Windows |
|---|---|---|
| Copiar 10.000 archivos de 4 KB (100 carpetas), 8 vueltas alternadas | **2,42 s** (mediana) | 29–31 s |
| Mandar a la Papelera 20.000 archivos en 100 carpetas | **9–13 ms** | 3,2 s |

Cómo se consiguió:
- **Direct3D 11 propio** (`src/gfx`) en lugar de eframe/OpenGL: el dispositivo de la tarjeta (~150 ms
  en esta) se crea en otro hilo desde el principio; la primera imagen sale con WARP (Windows dibujando
  con el procesador, ~10 ms) y la tarjeta toma el relevo un segundo después, sin que se note. Se presenta sin esperar al refresco.
- **Iconos y tipos guardados** en disco (`iconos.bin`): la primera imagen ya sale completa.
- **Listado** con `GetFileInformationByHandleEx`: 100.000 archivos en ~28 ms (antes ~40).
- **Segundo plano**: la carpeta pedida se lista con la ventana aún escondida y se enseña ya
  pintada; sustituye a las pestañas sin fijar, en vez de acumularlas.
- **Copia de archivos pequeños** con 16 hilos en SSD (1 en discos mecánicos, 4 en red).

## Medido en este equipo (29/12/2026)

| Qué | Resultado |
|---|---|
| Buscar por nombre en todo D: (2,29 millones de entradas) con el índice | **24 ms** |
| Buscar "notas" bajo una carpeta de C: con el índice | 8 ms |
| Buscar recorriendo el disco (sin índice), una carpeta de código | 219 ms, 28 resultados |
| Abrir `D:\` (39 elementos) | 4–5 ms |
| Renovar los índices de C: y D: (3,75 millones de entradas, disco ya en caché) | menos de 35 s, en segundo plano |
| Primer indexado completo de C:, D: y F: a la vez, en frío | varios minutos (F: es un disco duro USB) |
| Memoria, sin índice cargado (30/12/2026, Direct3D 11) | **20–35 MB**; los índices de C:, D: y F: suman ~160 MB cuando se cargan (a los 4 s, o al buscar) |
| Memoria en reposo (30/12/2026): la que cuenta el Administrador de tareas | **17 MB** a los 15 s sin tocarla; **5 MB** escondida en segundo plano |
| Volver a abrir estando en segundo plano (doble clic en una carpeta, Win+E) | **26 ms** hasta verse, contando el segundo proceso que pasa la carpeta |
| Copiar 10.000 archivos pequeños (30/12/2026) | **2,4 s** (motor de Windows: 30,6 s, 12× más lento) |
| Mandar a la Papelera 20.000 archivos en 100 carpetas | **9–13 ms** (motor de Windows: 3,2 s) |
| Memoria con C:, D: y F: indexados (30/12/2026) | ~255 MB privados (antes ~410); ~100 MB con los índices en reposo |
| Despertar un índice en reposo y ponerlo al día con el diario | ~80 ms |
| «fecha:hoy» en todo el equipo (diario USN de las tres unidades) | 4.494 resultados en 2 s |
| Abrir con índices guardados y diario USN (30/12/2026) | sin volver a recorrer C: ni D:; los cambios hechos con la app cerrada aparecen al buscar |
| Paleta: buscar "desc" en el índice de C: (1,48 millones de entradas) | 7 ms; cargar el índice guardado, 117 ms |
| Índices guardados en disco | C: 39 MB, D: 56 MB |
| Índice de F: (disco duro USB, 1,57 millones de entradas) leyendo la MFT (30/12/2026) | 137 s, sin listar carpetas |
| Copiar 2 GB con la cola de operaciones (misma unidad SSD) | 416 MB/s |
| Listar un RAR o 7z reales | 1–20 ms (después, de caché) |
