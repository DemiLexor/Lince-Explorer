# Privacy policy

Lince Explorer has no telemetry, analytics, crash reporting, accounts or automatic updates. It never connects to the internet on its own.
Settings, tags and saved searches stay in `%APPDATA%\Lince`; the search index, thumbnails and caches in `%LOCALAPPDATA%\Lince`.

This program will not transfer any information to other networked systems unless specifically requested by the user or the person
installing or operating it. The connections it can make are listed here, each with what starts it and how to control it.

| Connection | When | What is sent | How to control it |
|---|---|---|---|
| **Phone transfer** on your local network | Only while its window is open ("Recibir archivos del teléfono" or "Enviar la selección al teléfono"); off otherwise | A small web page and the files you choose, directly between this PC and your phone on the same Wi-Fi; nothing leaves your network. The address carries a random code and stops working when you close the window. | Close the window or don't open it |
| **Network folders** (shared folders, NAS) | Only when you open one | What Windows itself sends to reach the folder, with the credentials you gave Windows | Don't open them |

## Uninstalling

Remove Lince Explorer from Windows **Settings › Apps › Installed apps › Lince Explorer › Uninstall**. The uninstaller also removes the
Windows integration you chose (the "Open in Lince" menu entry, Win+E, opening folders by default) and asks whether to delete your settings
and search index. With the portable version, turn the integration off in Lince's settings and delete its folder, `%APPDATA%\Lince` and
`%LOCALAPPDATA%\Lince`.

Questions: open an issue at https://github.com/DemiLexor/Lince-Explorer/issues.
