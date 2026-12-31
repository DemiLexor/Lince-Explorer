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

## Novidades da 0.1.0

A primeira versão pública:

- **Busca instantânea** em unidades inteiras com um índice de nomes próprio, sempre atualizado pelo diário de alterações do NTFS, além de filtros (`tipo:imagen`, `tamaño:>100mb`, `fecha:7d`, `contiene:"text"`, expressões regulares com `re:`) e buscas salvas.
- **Quatro modos de exibição**: ícones com miniaturas, lista, colunas e galeria, com abas, barra lateral, etiquetas coloridas e modo claro ou escuro.
- **Pré-visualização** no painel lateral e Quick Look com <kbd>Espaço</kbd>: imagens, vídeo e áudio com som, PDF, Word, Excel e PowerPoint, **código com cores de sintaxe**, **fontes** sem precisar instalá-las e **modelos 3D** (STL e OBJ) que giram conforme você move o mouse.
- **Arquivos compactados como pastas**: ZIP, 7z, RAR, tar e ISO. ZIP, 7z e tar podem ser editados por dentro; crie ZIP ou 7z com senha AES-256.
- **Painel duplo** para comparar duas pastas e **sincronizá-las em um passo** (num sentido, no outro, nos dois ou em espelho).
- **Fila de cópia** com pausa, velocidade e conflitos, e **desfazer** (<kbd>Ctrl</kbd>+<kbd>Z</kbd>) para quase tudo.
- **Localizador de duplicados**, **mapa de uso do disco** e **envio de arquivos de e para o celular** pela rede local com um QR code.
- **Todos os atalhos de teclado podem ser alterados**, e leitores de tela (Narrador, NVDA) conseguem ler a interface.

A lista completa está em [CHANGELOG.md](../../CHANGELOG.md).

## Capturas de tela

| | |
|---|---|
| ![Lista com pré-visualização](../../docs/capturas/principal.png) **Lista** com o painel de pré-visualização | ![Ícones com miniaturas](../../docs/capturas/iconos.png) **Ícones** com miniaturas |
| ![Galeria](../../docs/capturas/galeria.png) **Galeria**: uma pré-visualização grande e uma faixa de miniaturas | ![Colunas](../../docs/capturas/columnas.png) **Colunas**, como no Finder |
| ![Modo escuro com código](../../docs/capturas/oscuro-codigo.png) **Modo escuro** e código colorido | ![Quick Look](../../docs/capturas/vista-rapida-codigo.png) **Quick Look** com <kbd>Espaço</kbd> |
| ![Modelo 3D](../../docs/capturas/modelo-3d.png) **Modelos 3D** que giram com o mouse | ![Vídeo](../../docs/capturas/video.png) **Vídeo** que você percorre movendo o mouse |
| ![Comparar](../../docs/capturas/comparar.png) **Painel duplo** comparando duas pastas | ![Sincronizar](../../docs/capturas/sincronizar.png) **Sincronização** em um passo |
| ![Duplicados](../../docs/capturas/duplicados.png) **Duplicados** por nome, tamanho e conteúdo | ![Mapa do disco](../../docs/capturas/mapa.png) **Mapa de uso do disco** |
| ![Paleta de comandos](../../docs/capturas/paleta.png) **Paleta de comandos** (<kbd>Ctrl</kbd>+<kbd>P</kbd>) | ![Atalhos](../../docs/capturas/atajos.png) **Atalhos configuráveis** |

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

## O que ele faz

- **Navegação.** Abas que você pode fixar, renomear e reordenar, voltar e avançar com os botões laterais do mouse, painel duplo, ícones, lista, colunas
  e galeria, painel de pré-visualização, etiquetas coloridas, "Este Computador", a Lixeira e compartilhamentos de rede.
- **Busca.** Um índice de nomes das suas unidades (como o Everything), sempre atualizado pelo diário do NTFS, com filtros por tipo, tamanho,
  data, caminho, conteúdo e expressões regulares, e buscas salvas na barra lateral.
- **Arquivos.** Desfazer e refazer, renomeação em lote com pré-visualização, tamanho de pastas sob demanda, o menu de contexto completo do Windows, arrastar e soltar com
  qualquer outro app e uma fila de cópia com pausa e tratamento de conflitos.
- **Arquivos compactados.** ZIP, 7z, RAR, tar e ISO abrem como pastas; ZIP, 7z e tar podem ser editados por dentro.
- **Ferramentas.** Comparar e sincronizar duas pastas, encontrar duplicados, um mapa de uso do disco e enviar arquivos de e para o celular pelo Wi-Fi.
- **Windows.** Opcionalmente, "Abrir no Lince" no menu de contexto, <kbd>Win</kbd>+<kbd>E</kbd> e abrir todas as pastas com o Lince
  Explorer. Ele só mexe em `HKEY_CURRENT_USER` e tudo é desfeito nas Configurações.
- **Segundo plano.** Fechar a janela a mantém oculta usando pouquíssima memória, então ela abre de novo quase na hora.

<details>
<summary><b>Teclado</b></summary>

Todos os atalhos podem ser alterados em Configurações › Atalhos.

| Teclas | O que fazem |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> ou <kbd>F1</kbd> | Paleta de comandos (<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Espaço</kbd> a partir de qualquer app) |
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
