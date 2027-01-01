<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.it.md">Italiano</a> ·
  <b>Português (Brasil)</b> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.uk.md">Українська</a> ·
  <a href="README.pl.md">Polski</a> ·
  <a href="README.nl.md">Nederlands</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.ar.md">العربية</a> ·
  <a href="README.fa.md">فارسی</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.uz.md">Oʻzbekcha</a>
</p>

<img alt="Lince Explorer: um explorador de arquivos de código aberto para Windows, escrito em Rust" src="../../docs/marca/banner.png" width="100%">

<p align="center">
  <b>Um explorador de arquivos para Windows que nunca espera pelo disco.</b><br>
  Busca instantânea, abas, painel duplo, arquivos compactados que abrem como pastas e pré-visualização com <kbd>Espaço</kbd>.<br>
  Parece o Finder do macOS. Escrito do zero em Rust. Código aberto.
</p>

<p align="center"><sub>Desenvolvido por <b>CloudBird Technologies</b> · Criado por <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0,11 s</h3>para abrir uma pasta com 100.000 arquivos<br><sub>0,18 s a partir de uma inicialização a frio</sub></td>
    <td align="center" width="25%"><h3>12×</h3>mais rápido para copiar 10.000 arquivos pequenos<br><sub>2,4 s; o mecanismo do próprio Windows: 30 s</sub></td>
    <td align="center" width="25%"><h3>0,01 s</h3>para mandar 20.000 arquivos para a Lixeira<br><sub>o mecanismo do próprio Windows: 3,2 s</sub></td>
    <td align="center" width="25%"><h3>24 ms</h3>para buscar 2,3 milhões de arquivos pelo nome<br><sub>com um índice próprio das suas unidades</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="Versão mais recente" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 e 11, x64 e ARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="Escrito em Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="Licença MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="Baixar para Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="Baixar para Windows on ARM (ARM64)" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Compilar a partir do código-fonte" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Um instalador para Windows 10 e 11, sem precisar de direitos de administrador. Prefere não instalar nada? Baixe o <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">zip portátil</a>.</sub>
</p>

> [!NOTE]
> **Por enquanto, a interface está em espanhol.** A tradução do próprio app está planejada; esta página está disponível em 23 idiomas.
> Na primeira vez, o Windows SmartScreen pode dizer "O Windows protegeu o computador", porque o app ainda não tem assinatura de código: clique em
> **Mais informações** e depois em **Executar assim mesmo**.

## Novidades da 0.1.13

- **Lince Mini**: aperte <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Espaço</kbd> em qualquer app, encontre um arquivo e arraste direto para o Premiere, o Blender ou o seu editor de código.
- **Ações que combinam com o que você seleciona**: imagens (converter, redimensionar, comprimir, metadados, comparar), arquivos compactados (ver o conteúdo, extrair aqui, verificar) e projetos de código (terminal, editor, status e alterações do Git).
- **Identidade das pastas**: dê a uma pasta sua própria cor, selo, ícone e fundo.

A lista completa está em [CHANGELOG.md](../../CHANGELOG.md).

## Recursos

### A cara e o jeito do Windows 11

As abas ficam bem no topo, a barra de ferramentas ocupa toda a largura da janela e a barra lateral reúne seus favoritos, as unidades (com uma barra que mostra o quanto estão cheias), a rede e as etiquetas coloridas. Modo claro, modo escuro ou o que o Windows estiver usando.

**Barra de endereços.** Clique no nome da pasta (ou pressione <kbd>Ctrl</kbd>+<kbd>L</kbd>) e digite um caminho. Suas pastas recentes aparecem numa lista e, enquanto você digita, ela sugere as subpastas correspondentes: <kbd>↑</kbd>/<kbd>↓</kbd> para escolher, <kbd>Tab</kbd> para completar, <kbd>Enter</kbd> para ir. Ela também aceita `%VARIABLES%`, caminhos de rede e comandos como `cmd` ou `code .`.

![Barra de endereços com pastas recentes e sugestões](../capturas/barra-direcciones.png)

**Barra de comandos.** Nova pasta ou documento de texto, recortar, copiar, colar, renomear, compartilhar e excluir, além dos menus **Classificar** e **Exibir**. O que você seleciona acrescenta ações próprias, como no Windows: *Definir como plano de fundo da área de trabalho* e *Girar para a esquerda/direita* para imagens, *Extrair tudo* para arquivos compactados.

![Barra de comandos com o menu Classificar](../capturas/barra-comandos.png)

### Quatro jeitos de ver uma pasta

**Lista** com colunas ordenáveis e redimensionáveis e o painel de detalhes à direita.

![Modo lista com o painel de detalhes](../capturas/principal.png)

**Ícones** com miniaturas de verdade: fotos, vídeos, PDF, documentos do Office e modelos 3D. Cada arquivo mantém seu ícone ou miniatura de sempre, com um pequeno selo no canto que mostra o tipo num relance (mais de 1.100 extensões, no estilo do Material Icon Theme).

![Ícones com miniaturas e selos de tipo de arquivo](../capturas/iconos.png)

**Tamanhos de ícone como no Windows**: extra grandes, grandes, médios e pequenos, pelo menu Exibir, ou qualquer tamanho intermediário com <kbd>Ctrl</kbd> + roda do mouse ou com o controle deslizante da barra de status.

![Ícones extra grandes e o menu Exibir](../capturas/tamanos-iconos.png)

**Colunas**, como no Finder do macOS: cada pasta abre na coluna seguinte, e a última mostra a pré-visualização do arquivo.

![Modo colunas com a pré-visualização de um JSON](../capturas/columnas.png)

**Galeria**: uma pré-visualização grande em cima e uma faixa de miniaturas embaixo, para passar as fotos com <kbd>←</kbd> e <kbd>→</kbd>.

![Modo galeria](../capturas/galeria.png)

### Pré-visualização de quase tudo, sem abrir outro app

O painel de detalhes mostra o arquivo, e <kbd>Espaço</kbd> o abre em tamanho grande (Quick Look). Não é preciso instalar nenhum outro programa.

**Modelos 3D** (glTF/GLB, FBX, 3MF, STL e OBJ) giram conforme você passa o mouse sobre eles. Arquivos 3MF do Bambu Studio, PrusaSlicer ou Cura mostram a imagem que trazem.

![Um modelo 3D no painel de detalhes](../capturas/modelo-3d.png)

**PDF** com todas as páginas, além de Word, Excel e PowerPoint.

![Um PDF no painel de detalhes](../capturas/pdf.png)

**Vídeo e áudio** tocam com som; no modo ícones, passar o mouse sobre um vídeo percorre o conteúdo, como no YouTube.

![Um vídeo no painel de detalhes](../capturas/video.png)

**Código com cores de sintaxe** (cerca de 30 linguagens) e texto, no painel ou com <kbd>Espaço</kbd>.

![Quick Look de um arquivo JavaScript](../capturas/vista-rapida-codigo.png)

**Fontes** sem precisar instalá-las, com nome e autor.

![Pré-visualização de uma fonte](../capturas/fuente.png)

### Arquivos compactados abrem como pastas

ZIP, RAR, 7z, tar (.tar.gz, .tar.xz, .tar.bz2) e ISO abrem com um clique duplo e você navega por eles como em qualquer pasta, com miniaturas e pré-visualizações lá dentro. ZIP, 7z e tar podem ser alterados por dentro: colar, renomear, excluir ou adicionar uma pasta. Arquivos com senha pedem a senha uma única vez.

![Dentro de um ZIP, com miniaturas](../capturas/zip.png)

O RAR é lido por um leitor escrito em Rust; não precisa do WinRAR.

![Dentro de um RAR, com a pré-visualização de um código](../capturas/rar.png)

**Compactar** em ZIP ou 7z, com senha AES-256 opcional.

![Compactar três fotos](../capturas/comprimir.png)

### Busca

**Busca instantânea** em unidades inteiras: o Lince mantém seu próprio índice de nomes de arquivo (como o Everything) e o atualiza a partir do diário de alterações do NTFS. Busque nesta pasta, nas subpastas dela ou em todo lugar.

![Resultados da busca](../capturas/buscar.png)

**Busca avançada** com o botão de filtro na caixa de busca (ou <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd>): tipo, tamanho, data, caminho, texto dentro dos arquivos e expressões regulares, como chips em que você clica ou como palavras que você digita (`tipo:imagen tamaño:>60kb`). Salve uma busca e ela fica na barra lateral.

![Busca avançada com filtros](../capturas/busqueda-avanzada.png)

### Ferramentas

Tudo fica a um clique no menu **Ferramentas** (a chave inglesa), cada uma com uma linha que explica o que faz.

![O menu Ferramentas](../capturas/herramientas.png)

**Painel duplo e comparação.** Duas pastas lado a lado (<kbd>Ctrl</kbd>+<kbd>D</kbd>), para copiar ou mover entre elas. *Comparar* marca o que existe só de um lado ou é diferente.

![Comparando duas pastas](../capturas/comparar.png)

**Sincronizar** em um passo: da esquerda para a direita, da direita para a esquerda, nos dois sentidos ou em espelho. Ele mostra o que será copiado antes de fazer.

![Sincronizar duas pastas](../capturas/sincronizar.png)

**Localizador de duplicados**: arquivos com o mesmo nome, tamanho e conteúdo, agrupados pelo espaço que você recuperaria. Mantenha a cópia mais antiga ou a mais recente e mande o resto para a Lixeira.

![Duplicados](../capturas/duplicados.png)

**Mapa de uso do disco**: retângulos do tamanho do espaço que ocupam, coloridos por tipo, com legenda. Clique numa pasta para entrar nela.

![Mapa de uso do disco](../capturas/mapa.png)

**Tamanho das pastas** sob demanda na lista (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>).

![Tamanho das pastas na lista](../capturas/tamanos-carpetas.png)

**Celular pelo Wi-Fi.** Escaneie o QR code com o celular e envie fotos e vídeos para o PC, ou escolha arquivos no PC para baixá-los no celular. Nada passa pela internet e não é preciso nenhum app no celular.

![Receber arquivos do celular](../capturas/telefono.png)

**Etiquetas coloridas** para qualquer arquivo ou pasta, listadas na barra lateral para ver todos os arquivos com uma etiqueta.

![Etiquetas coloridas](../capturas/etiquetas.png)

**Renomeação em lote** (<kbd>F2</kbd> com vários arquivos selecionados): localizar e substituir, adicionar antes ou depois, numerar, com uma pré-visualização de cada nome novo.

![Renomeação em lote](../capturas/renombrar.png)

### Organizar e proteger

**Organizar** (barra de comandos, ao lado de Classificar e Exibir): cria uma pasta para cada tipo de arquivo e move para ela os arquivos soltos, por extensão (`pdf`, `html`, `jpg`…) ou por categoria (Imagens, Documentos, Vídeos, Código, Modelos 3D…). Você vê cada pasta antes de qualquer coisa ser movida, arquivos que ainda estão baixando ou abertos ficam onde estão e <kbd>Ctrl</kbd>+<kbd>Z</kbd> desfaz tudo.

![Organizar uma pasta por tipo de arquivo](../capturas/organizar.png)

**Estante** (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>E</kbd>, ou arraste arquivos até ela): uma bandeja para arquivos de pastas diferentes. Depois copie ou mova todos para a pasta em que você está, ou arraste-os juntos para qualquer app.

![A estante com arquivos de várias pastas](../capturas/estante.png)

**Regras automáticas**: "tudo o que cair em Downloads, se for PDF, vai para Documentos\PDF\\{año}". Cada arquivo é movido quando termina de baixar, com o Lince aberto ou em segundo plano; uma regra também pode copiar em vez de mover, procurar parte do nome e ser aplicada ao que já está lá. Toda movimentação pode ser desfeita.

![Regras automáticas](../capturas/reglas.png)

**Cofre criptografado** (Novo › Cofre criptografado): uma pasta protegida por senha que abre como qualquer outra, com pré-visualizações, arrastar e soltar e renomeação lá dentro. Fechado, seu conteúdo e até os nomes dos arquivos ficam criptografados (AES-256). Ele se fecha sozinho quando o Lince vai para segundo plano, e os arquivos abertos a partir dele são apagados da pasta temporária. É um arquivo 7z padrão, então o 7-Zip também consegue abri-lo com a senha.

![Dentro de um cofre aberto](../capturas/boveda.png)

**Versões anteriores** de um arquivo (clique direito › Versões anteriores): as cópias que o Windows já guarda, do Histórico de Arquivos e dos snapshots de volume. Abra uma, salve-a ao lado do arquivo ou restaure-a (a atual vai para a Lixeira). Se o Windows não estiver guardando cópias, o Lince explica como ativar o Histórico de Arquivos.

![Versões anteriores de um arquivo](../capturas/versiones.png)

### Lince Mini

Aperte <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Espaço</kbd> enquanto edita um vídeo, modela no Blender ou escreve código: uma janelinha do Lince aparece ao lado do mouse, por cima de tudo. Digite para encontrar um arquivo (ou navegue pela estante, pelas suas pastas recentes e pelos locais) e arraste direto para o app que você estava usando. Sem trocar de janela, sem abrir o explorador inteiro, sem perder o foco. <kbd>Ctrl</kbd>+clique escolhe vários para arrastar juntos, <kbd>Enter</kbd> abre, <kbd>Ctrl</kbd>+<kbd>Enter</kbd> mostra o arquivo no Lince completo, e <kbd>Esc</kbd> ou clicar em qualquer outro lugar deixa tudo como estava.

![Lince Mini](../capturas/mini.png)

### Ações que combinam com o que você seleciona

O clique direito (ou o botão que aparece na barra de comandos) coloca no topo o que faz sentido para a seleção, sem submenus e sem opções que não se aplicam:

- **Imagens**: converter para PNG, JPG, WebP, BMP, TIFF ou GIF; redimensionar por porcentagem ou até um tamanho máximo; comprimir como JPG; editar título, autores, tags, comentários e classificação; remover dados da câmera, do GPS e outros metadados sem recomprimir; comparar duas lado a lado. Sempre é criado um arquivo novo ao lado do original, e <kbd>Ctrl</kbd>+<kbd>Z</kbd> o remove.
- **Arquivos compactados**: ver o que tem dentro, extrair aqui (sem pasta extra), extrair para uma pasta e verificar se nada está danificado.
- **Projetos de código** (Rust, Node.js, Python, .NET, Go, Unity… ou qualquer repositório Git): abrir um terminal, abrir a pasta no VS Code, Cursor, VSCodium ou Zed, ver o status do Git (branch, arquivos alterados, último commit) e as alterações, coloridas.

![Ações de imagem na barra de comandos](../capturas/acciones-imagen.png)

![Redimensionar três fotos de uma vez](../capturas/redimensionar.png)

![Ações de arquivo compactado](../capturas/acciones-zip.png)

![Alterações do Git de um projeto](../capturas/git.png)

### Suas pastas, do seu jeito

**Personalizar pasta** (clique direito em uma pasta): uma cor, um selo (imagens, música, código, Git, Blender, um cadeado…), sua própria imagem como ícone, e uma cor ou imagem de fundo ao abri-la. O próprio Lince guarda isso, então funciona em qualquer unidade, não mexe na pasta nem no `desktop.ini` dela, e acompanha a pasta quando você a renomeia.

![Pastas com suas próprias cores e selos](../capturas/identidad.png)

![Personalizar pasta](../capturas/personalizar.png)

![Uma pasta com seu próprio fundo](../capturas/fondo.png)

### Todos os comandos e atalhos

**Paleta de comandos** (<kbd>Ctrl</kbd>+<kbd>P</kbd>): digite o que você quer fazer.

![Paleta de comandos](../capturas/paleta.png)

**Configurações**: aparência, botões da janela à direita ou à esquerda, ícones de arquivo, modo de exibição padrão, busca, celular e integração com o Windows.

![Configurações](../capturas/ajustes.png)

**Todos os atalhos de teclado podem ser alterados**, e um comando pode ter vários.

![Atalhos de teclado](../capturas/atajos.png)

### Modo escuro

![Modo escuro](../capturas/oscuro.png)

### E mais

- **Desfazer e refazer** (<kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd>) para copiar, mover, renomear, excluir, novas pastas e arquivos compactados.
- **Fila de cópia** com pausa, velocidade e tratamento de conflitos.
- **Abas** que você pode fixar, renomear e reordenar, e voltar e avançar com os botões laterais do mouse.
- **Rede**: os computadores da sua rede e as pastas compartilhadas, ou conecte-se a `\\server` (<kbd>Ctrl</kbd>+<kbd>K</kbd>).
- **O menu de contexto completo do Windows** (7-Zip, Git, antivírus, "Enviar para"…) e arrastar e soltar com qualquer outro app.
- **Integração com o Windows** (opcional): "Abrir no Lince" no menu de contexto, <kbd>Win</kbd>+<kbd>E</kbd> e abrir todas as pastas com o Lince Explorer. Ele só mexe em `HKEY_CURRENT_USER` e tudo é desfeito nas Configurações.
- **Sempre pronto**: fechar a janela a mantém oculta usando pouquíssima memória, então ela abre de novo quase na hora.
- **Leitores de tela** (Narrador, NVDA) conseguem ler a interface.

## Quão rápido

Medido em um PC (Ryzen, SSD NVMe, NVIDIA GT 1030, Windows 11), contra o mecanismo do próprio Windows.

| Tarefa | Lince Explorer | Mecanismo do Windows |
|---|--:|--:|
| Abrir uma pasta com 100.000 arquivos, app em segundo plano | **112 ms** | |
| Abrir uma pasta com 100.000 arquivos, inicialização a frio | **179 ms** | |
| Copiar 10.000 arquivos de 4 KB em 100 pastas | **2,4 s** | 30 s |
| Mandar 20.000 arquivos em 100 pastas para a Lixeira | **9–13 ms** | 3,2 s |
| Buscar pelo nome em uma unidade com 2,3 milhões de entradas | **24 ms** | |
| Memória com uma pasta de 100.000 arquivos aberta | **33 MB** | |
| Memória oculto em segundo plano | **5–18 MB** | |

<details>
<summary><b>Todas as medições e como foram feitas</b></summary>

#### Abrir uma pasta

Tempo desde a abertura do app até a lista da pasta parar de mudar: a janela é capturada com
`PrintWindow` a cada 25 ms e "pronto" é a última mudança antes de 500 ms sem mudanças. Mediana de três execuções após um aquecimento.
Janela / pronto / memória (o valor do Gerenciador de Tarefas). O índice das unidades não é carregado numa inicialização a frio.

| Inicialização a frio | Lince Explorer |
|---|---|
| Pasta vazia | 124 ms / **151 ms** / **21 MB** |
| 1.000 arquivos | 120 ms / **154 ms** / **26 MB** |
| 10.000 arquivos | 123 ms / **162 ms** / **26 MB** |
| 100.000 arquivos | 123 ms / **179 ms** / **33 MB** |

| App já rodando em segundo plano | Lince Explorer |
|---|---|
| Pasta vazia | 90 ms / **103 ms** / **5 MB** |
| 1.000 arquivos | 94 ms / **107 ms** / **7 MB** |
| 10.000 arquivos | 90 ms / **105 ms** / **8 MB** |
| 100.000 arquivos | 98 ms / **112 ms** / **18 MB** |

#### Copiar e excluir

- 10.000 arquivos de 4 KB em 100 pastas, 8 rodadas alternadas, mediana: Lince Explorer 2,42 s, mecanismo de cópia do Windows
  (o que o Explorador de Arquivos usa) 29–31 s. Arquivos pequenos são copiados 16 de cada vez em SSDs, 1 de cada vez em HDs e 4 de cada vez em unidades de rede.
- 20.000 arquivos em 100 pastas para a Lixeira: 9–13 ms, mecanismo do Windows 3,2 s. Os arquivos são movidos para a pasta
  `$Recycle.Bin` da unidade no mesmo formato que o Windows usa, então a Lixeira da área de trabalho os vê e restaura.

#### Busca

- Pelo nome em toda a unidade D: (2,29 milhões de entradas) com o índice: 24 ms. Dentro de uma pasta de C:: 8 ms.
- `fecha:hoy` (hoje) no PC inteiro, a partir do diário de alterações do NTFS de três unidades: 4.494 resultados em 2 s.
- Criar o índice direto da Master File Table do NTFS: 1,57 milhão de entradas em um HD USB em 137 s.

#### Por que é tão rápido

- Janela Direct3D 11 própria: o primeiro quadro é desenhado pelo WARP (o renderizador por CPU do Windows, ~10 ms) enquanto a placa de vídeo inicia
  em outra thread, e a placa assume um segundo depois sem nada mudar na tela.
- Ícones e tipos de arquivo ficam em cache no disco, então o primeiro quadro já sai completo.
- As pastas são listadas com `GetFileInformationByHandleEx` (100.000 arquivos em ~28 ms), e nenhum trabalho de disco roda na thread da janela.
- Em segundo plano, a pasta que você abre é listada enquanto a janela ainda está oculta e aparece já desenhada.

</details>

## Teclado

<details>
<summary><b>Mostrar todos os atalhos</b></summary>

Todos os atalhos podem ser alterados em Configurações › Atalhos.

| Teclas | O que fazem |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> ou <kbd>F1</kbd> | Paleta de comandos |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Espaço</kbd> | Lince Mini, a partir de qualquer app |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>F</kbd> | Buscar / busca avançada |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Ir para uma pasta |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | Nova aba / fechar aba |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | Ícones, lista, colunas, galeria |
| <kbd>Espaço</kbd> | Quick Look |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | Painel duplo / trocar de lado |
| <kbd>Shift</kbd>+<kbd>F2</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Y</kbd> | Comparar / sincronizar os dois lados |
| <kbd>Shift</kbd>+<kbd>F5</kbd> / <kbd>Shift</kbd>+<kbd>F6</kbd> | Copiar / mover para o outro lado |
| <kbd>F2</kbd> | Renomear (vários selecionados: renomeação em lote) |
| <kbd>Del</kbd> / <kbd>Shift</kbd>+<kbd>Del</kbd> | Lixeira / excluir permanentemente |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | Desfazer / refazer |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>U</kbd> | Tamanho das pastas / mapa de uso do disco |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | Mostrar itens ocultos |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Configurações |

</details>

## Instalação

**Instalador:** baixe o [Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe) (ou o
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe) para Windows on ARM) e execute. Ele instala só para o seu
usuário, então não pede direitos de administrador (você pode escolher "todos os usuários"), adiciona o Lince Explorer ao menu
Iniciar e deixa você escolher a integração com o Windows: "Open in Lince" no menu de contexto, Win+E e abrir pastas por padrão.
Desinstale em **Configurações → Aplicativos**, como qualquer outro app.

**Portátil:** baixe o [zip portátil](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip)
([ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip)), descompacte onde quiser e abra o `lince.exe`.

Requer Windows 10 ou 11. As configurações ficam em `%APPDATA%\Lince` e o índice de busca e os caches em `%LOCALAPPDATA%\Lince`.

O Lince Explorer é só para Windows: ele é construído sobre Direct3D 11, o shell do Windows, o diário e a Master File Table do NTFS, Media Foundation
e a Lixeira.

<a id="build-from-source"></a>

### Compilar a partir do código-fonte

Você precisa do [Rust](https://rustup.rs) 1.100 ou mais recente e das ferramentas de build C++ do Visual Studio (a toolchain MSVC do Rust as usa na linkagem).

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

Para gerar o instalador, instale o [Inno Setup](https://jrsoftware.org/isinfo.php) 6.7 ou mais recente e rode
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss` (o resultado vai para `dist\`).

Ao enviar uma tag como `v0.2.0`, o [GitHub Actions](../../.github/workflows/release.yml) roda os testes, compila x64 e ARM64 e anexa
os instaladores e os zips portáteis à release.

<details>
<summary><b>Estrutura do projeto</b></summary>

| Pasta | O que tem nela |
|---|---|
| `src/gfx` | A janela: winit, egui-winit e um renderizador Direct3D 11 |
| `src/app` | Tudo o que você vê: abas, modos de exibição, pré-visualização, paleta, configurações, painel duplo, sincronização, duplicados |
| `src/search` | O índice das unidades, o diário do NTFS e a busca percorrendo o disco |
| `src/archive` | ZIP, 7z, RAR, tar e ISO: listar, ler, extrair, editar |
| `src/win` | Tudo o que conversa com o Windows: listagem, ícones, menu do shell, Lixeira, vídeo, PDF, fontes, 3D |
| `src/core` | Lógica pura com testes: ordenação natural, consultas, formatos, diferenças de linhas |
| `vendor/egui-winit` | egui-winit com uma correção de uma linha para o AltGr digitar texto |

Mais detalhes (em espanhol): [funcionalidades](../../docs/FUNCIONES.md), [arquitetura](../../docs/ARQUITECTURA.md), [desempenho](../../docs/RENDIMIENTO.md).

</details>

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos: veja o [CONTRIBUTING.md](../../CONTRIBUTING.md). Relate problemas de segurança de forma privada,
como descrito no [SECURITY.md](../../SECURITY.md).

## Agradecimentos

- [egui](https://github.com/emilk/egui), [winit](https://github.com/rust-windowing/winit), [windows-rs](https://github.com/microsoft/windows-rs),
  [zip](https://crates.io/crates/zip), [sevenz-rust2](https://crates.io/crates/sevenz-rust2), [rayon](https://crates.io/crates/rayon)
  e o restante dos crates em `Cargo.toml`.
- Os arquivos RAR são lidos com o [rarchive](https://crates.io/crates/rarchive) (MIT), um leitor de RAR escrito em Rust.
- Os ícones de tipo de arquivo vêm do [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme) (MIT).

## Licença

[MIT](../../LICENSE) © DemiLexor · CloudBird Technologies. O nome, o logotipo e o ícone do Lince Explorer estão em `docs/marca/` e `assets/`.
