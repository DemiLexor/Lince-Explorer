# Changelog

## 0.1.19 (2027-01-02)

- **Deleting from the Recycle Bin shows its progress**: deleting items for good or emptying the bin now works item by
  item, with a progress bar in the Recycle Bin bar (what is being deleted, how many are left, space left, files per
  second and the time remaining) and a *Cancel* button. Items disappear from the list as they are deleted. Read-only
  files are deleted too.
- **Folder icons**: the badge on a customised folder now takes the folder's colour (a white disc with the symbol in the
  same tone), like in macOS.
- **Customised folders keep their colour and icon when moved**: moving them with Lince (also to another drive) or
  renaming them keeps their style, and so does moving them with File Explorer or any other app on the same drive
  (Lince finds them again by their NTFS file ID).
- Selecting a ZIP or another archive no longer asks Windows (or the installed archiver) for its thumbnail and
  properties, which could take a while with big archives and make the window flicker; Lince lists what is inside on
  its own.

## 0.1.18 (2027-01-02)

- **Fast index** (optional, Settings › Search): works like Everything. On NTFS drives the search index follows changes
  by reading the NTFS change journal live, instead of watching every folder of the drive, and is rebuilt by reading the
  Master File Table (seconds instead of minutes) whenever it has to start over. Windows asks for permission once, when
  you turn it on: Lince places a helper in Program Files (where only an administrator can change it) and a scheduled
  task that runs it when needed, so it never asks again. Turning it off, or uninstalling Lince, removes both.
- *Index from the MFT* no longer asks for permission when the fast index is on.

## 0.1.17 (2027-01-01)

- **Choose the style of the interface** in the new Settings › Appearance tab:
  - **Windows 11** (WinUI 3), now the default: Mica behind the window, selection with the accent bar on the left, thin
    borders and small corners, like File Explorer.
  - **Material 3**: tonal surfaces generated from the accent colour, pill-shaped selection and buttons, bigger corners.
  - **macOS**: the Finder look, with **Liquid Glass** (translucent bars and glass controls over a blurred desktop).
- **More to customise**: accent colour (the Windows one, a palette or any colour), transparency (none, Mica or
  Acrylic/Liquid Glass) and its intensity, corner roundness, the size of the whole interface (90–150 %) and alternating
  rows in the list. Changes apply instantly.
- Real Windows 11 materials: the window is drawn with DirectComposition, so Mica and Acrylic show through wherever Lince
  doesn't paint. On Windows 10 (or over Remote Desktop) it stays opaque.

## 0.1.16 (2027-01-01)

- **Drag and drop to folders**: drag files onto a folder in the list (any view), in the sidebar (favourites and drives),
  the path bar, a tab or the other side of the split view. The folder lights up and a label next to the pointer says what
  will happen: on the same drive the files are moved, to another drive they are copied, like in Windows; hold
  <kbd>Ctrl</kbd> to always copy or <kbd>Shift</kbd> to always move. Dropping on *Recycle Bin* deletes them, and
  <kbd>Esc</kbd> cancels. Leaving the window turns it into a normal Windows drag, to drop into any other app. Files
  dragged in from other apps can also be dropped straight onto a folder.
- **Rename with a click**: click the name of the file or folder that is already selected and, after a moment, the name
  becomes editable, like in the Finder and in Windows Explorer. A double click still opens it.

## 0.1.15 (2027-01-01)

- Searching and opening folders now show clearly that Lince is working: a spinner in the middle of the list with what is
  being searched and where, the seconds elapsed and, in the status bar, how many results were found so far. If it takes
  more than a few seconds, it explains that a USB or network drive may be waking up and that <kbd>Esc</kbd> cancels.
- Keeping the search index of a drive up to date no longer blocks searches on that drive: folders are read from the disk
  first and the index is only locked briefly to apply the changes, so a sleeping USB disk can't hold a search back.

## 0.1.14 (2026-12-31)

- Fixed: the window could freeze ("Not responding") while searching on a slow or sleeping drive, such as an external USB
  disk. The status bar waited for the search index of that drive while it was being updated or saved; it now never waits.
- The contextual actions (right click and the command bar button) and Lince Mini no longer read the disk while drawing:
  checking whether something is a folder, a project or a Git repository now happens in the background, so a slow disk
  or a folder with thousands of files can't stall the window.

## 0.1.13 (2026-12-31)

- **Lince Mini**: <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> from any app shows a small Lince window next to the mouse,
  on top of everything. Search or browse (shelf, recent folders, places), then drag files straight into the app you were
  using; <kbd>Ctrl</kbd>+click picks several. <kbd>Enter</kbd> opens, <kbd>Ctrl</kbd>+<kbd>Enter</kbd> shows the file in the
  full window, and <kbd>Esc</kbd> or clicking elsewhere puts the window back as it was (hidden, normal or maximized).
  Settings › Shortcuts can switch the shortcut back to the command palette.
- **Contextual actions**, at the top of the right-click menu and as a button in the command bar, only for what is selected:
  - Images: convert (PNG, JPG, WebP, BMP, TIFF, GIF), resize, compress, edit metadata (title, subject, authors, tags,
    comments, rating), remove metadata without recompressing (EXIF, GPS, XMP, comments), and compare two images.
    A new file is always written next to the original; <kbd>Ctrl</kbd>+<kbd>Z</kbd> removes it.
  - Archives: look inside, extract here (without an extra folder), extract to a folder, and check integrity.
  - Code projects and Git repositories: open a terminal, open in VS Code / Cursor / VSCodium / Zed, Git status (branch,
    ahead/behind, changed files, last commit) and the coloured diff.
- **Folder identity** (right click › Customize folder): colour, badge, your own image as icon, and a colour or picture as
  background when the folder is open. Stored by Lince (no `desktop.ini`), works on any drive and follows renames.
- Tool windows no longer let list shortcuts (like <kbd>Space</kbd> for Quick Look) act behind them.

## 0.1.12 (2026-12-31)

- **Organize** (command bar, next to Sort and View): sorts the loose files of a folder into subfolders by extension
  (`pdf`, `html`, `jpg`…) or by kind (Images, Documents, Videos, Code, 3D models…). Shows every folder first, skips files
  that are still downloading or open, and <kbd>Ctrl</kbd>+<kbd>Z</kbd> undoes it.
- **Shelf** (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>E</kbd>, or drop files on it): collect files from several folders, then
  copy or move them all into the current folder, or drag them together into any app. It is kept between sessions.
- **Automatic rules**: watch a folder and move (or copy) new files by type and name to another folder, with `{año}`/`{year}`,
  `{mes}`/`{month}` and `{ext}` in the destination. Files are handled once they finish downloading; every move can be
  undone, and rules can also be applied to what is already there.
- **Previous versions** of a file from File History and volume snapshots: open, save a copy next to it, or restore (the
  current file goes to the Recycle Bin).
- **Encrypted vaults** (`.lvault`, a 7z with AES-256 and encrypted names): open like a folder with the password, edit
  inside, and lock again (automatically when Lince goes to the background). Files opened from a vault are removed from the
  temporary folder when it locks.
- Password-protected 7z archives can now be changed from inside (add, remove, rename) keeping their password.

## 0.1.11 (2026-12-31)

- Fixed: *Win+E opens this explorer* did nothing on recent Windows 11 builds, which no longer read the registry key for
  that shortcut. While Lince is open or in the background it now takes Win+E itself (without opening the Start menu) and
  shows *This PC*; the registry key stays as a fallback. Switching the option on or off applies at once.
- The window comes to the front more reliably when another app or shortcut asks it to open a folder.

## 0.1.10 (2026-12-31)

- Fixed: pictures in a subfolder of a ZIP (or other archive) showed a generic icon instead of their thumbnail and preview.
- Inside an archive, the command bar no longer offers *Set as desktop background* or *Rotate* (they only work on real files).
- New screenshots and a README that walks through every feature, each with its picture.

## 0.1.9 (2026-12-31)

- In the icons view, files keep their normal Windows icon or thumbnail, with a small Material-style badge of the file type in
  the bottom-right corner. List and column views keep the small Material icon, as in a code editor.

## 0.1.8 (2026-12-31)

- 3D model thumbnails in the file view and the preview pane for **.glb / .gltf**, **.fbx** and **.3mf** (besides .stl and .obj).
  3MF files from Bambu Studio, PrusaSlicer or Cura show the picture they carry; the others are drawn from their geometry.
- File-type icons by extension in the style of [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme)
  (MIT): over 1,100 extensions (code, documents, images, audio, video, archives, 3D…), with variants for the light theme.
  Settings → General → File icons switches back to the Windows icons.

## 0.1.7 (2026-12-31)

- Command bar like the Windows 11 File Explorer, under the address bar: **New** (folder or text document), cut, copy, paste,
  rename, share, delete, **Sort** (name, date, type, size; ascending or descending), **View** (icon sizes, list, columns, gallery,
  preview pane, sidebar, hidden items) and **Details** on the right.
- Actions for what is selected, like Windows: **Set as desktop background** and **Rotate left / right** for images, **Extract all**
  for archives. When the window is narrow they show as icons only.
- **See more** (⋯): select all, select none, invert selection, copy path, compress to ZIP, open a terminal, more Windows options
  and properties.

## 0.1.6 (2026-12-31)

- Lince Explorer is developed by **CloudBird Technologies**: shown in the installer (publisher), in the file details of `lince.exe`,
  in the About window and in the README.

## 0.1.5 (2026-12-31)

- Address bar like the Windows File Explorer: click the folder name (or press Ctrl+L) and type a path right in the toolbar.
  A list drops down with your recent folders and, as you type, the subfolders that match. Arrow keys pick one, Enter opens it,
  Tab completes the name so you can keep typing the next level, Esc cancels.

## 0.1.4 (2026-12-31)

- Icon sizes like Windows: extra large, large, medium and small icons (small ones are laid out in rows with the name beside
  the icon). Pick one from the view menu (⋯ → Icon size), or zoom smoothly with **Ctrl + mouse wheel**, or with the size
  slider in the status bar. The size is remembered.
- File-type and folder icons are now fetched at 256 px, so they stay sharp at the largest sizes.

## 0.1.3 (2026-12-31)

- Tabs like the Windows 11 File Explorer: a strip at the very top with the folder icon, the name and a close button on each tab,
  the **+** right after the last tab, and the window buttons on the same strip. The tab strip is always shown, even with one tab.
- The toolbar spans the whole window under the tabs; the sidebar starts below it.
- Window buttons are on the right (Windows style) by default; Settings → General puts them on the left.

## 0.1.2 (2026-12-31)

- New **Tools** button (wrench) in the toolbar: advanced search, duplicates, disk usage, folder sizes, dual pane, compare and
  sync, phone transfer, servers, terminal and the command palette, each with a line explaining what it does.
- A filter button inside the search box opens the advanced search; the search bar has a close button.
- Visible **Up** and **Reload** buttons next to back and forward, a light/dark switch and a **Settings** button in the toolbar.
- Settings → General: window buttons on the left (macOS style) or on the right (Windows style: minimize, maximize, close).
- The close button of a tab works (it used to vanish when the pointer reached it) and is always shown on the active tab.
- The pointer turns into a hand over everything clickable.
- The sidebar only lists tags that are in use, instead of seven empty colors.
- The toolbar adapts to narrow windows: the view switcher folds into one button and the title is never covered.

## 0.1.1 (2026-12-30)

- RAR archives are now read with [rarchive](https://crates.io/crates/rarchive), a RAR reader written in Rust (MIT), instead of UnRAR:
  faster, and every component of Lince Explorer is now open source.
- Only Windows' own fonts are used (Segoe UI, Cascadia Mono or Consolas for code, Segoe UI Emoji and Symbol); none are bundled, so
  `lince.exe` is smaller.
- The installer can turn on the Windows integration (`lince.exe --integrar menu,wine,predeterminado`) and the uninstaller removes it
  (`--desintegrar`).
- Release builds are ready to be code-signed through SignPath Foundation ([code signing policy](README.md#code-signing-policy),
  [privacy policy](PRIVACY.md)).

## 0.1.0 (2026-12-30)

The first public release.

### Browsing
- Four views: icons with thumbnails of pictures, videos and PDFs, list with resizable columns, columns like the Finder, and a gallery.
- Tabs that can be pinned, renamed and reordered; back and forward with the mouse's side buttons; sessions are remembered.
- Sidebar with Favorites, drives with a usage bar, network, saved searches and colour tags.
- Light, dark or Windows' own appearance.
- Dual pane (Ctrl+D) with copy and move to the other side.

### Search
- Name index of every local drive, saved to disk and kept up to date with the NTFS change journal; it can also be built from the Master File Table.
- Filters: `tipo:`, `tamaño:`, `fecha:`, `ruta:`, `contiene:` (also inside Word, Excel, PowerPoint and PDF) and `re:` regular expressions.
- Saved searches and a command palette (Ctrl+P, Ctrl+Alt+Space from any app).

### Preview
- Preview pane and Quick Look on Space: pictures, video and audio with sound, multi-page PDF, Word, Excel and PowerPoint text.
- Code with syntax colours in about 40 languages.
- Font files (.ttf, .otf, .ttc) as a specimen sheet, without installing them.
- 3D models (.stl, .obj), shaded and turned by moving the mouse.
- Compare two files side by side, line by line.

### Files
- Copy queue with pause, speed, time left and conflict handling; small files copied in parallel (12× faster than Windows' engine).
- Its own Recycle Bin code, compatible with Windows' Recycle Bin (20,000 files in ~10 ms).
- Undo and redo, bulk rename with preview, folder sizes, the full Windows context menu and drag and drop with other apps.
- ZIP, 7z, RAR, tar and ISO open like folders; ZIP, 7z and tar can be edited; ZIP and 7z with AES-256 passwords.

### Tools
- Compare two folders and sync them in one step: one way, the other way, both ways or mirror.
- Duplicate finder by name, size and content.
- Disk usage map.
- Send files to and from a phone on the local network with a QR code.

### Windows
- An installer that needs no administrator rights, with a Start menu entry, optional Windows integration and an uninstaller in Settings → Apps; or a portable zip.
- Optional "Open in Lince" context menu entry, Win+E and default folder handler (current user only).
- Keeps running hidden in the background with very little memory.
- Every keyboard shortcut can be changed.
- Screen readers (Narrator, NVDA) through AccessKit.
