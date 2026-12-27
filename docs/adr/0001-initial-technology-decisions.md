# ADR 0001: Počáteční technologická rozhodnutí

- Status: Accepted
- Datum: 2026-12-27

## Kontext

Projekt začíná od projektového briefu. Je potřeba stanovit technologický základ, aniž by se předčasně uzamkly pozdější rozhodnutí.

## Rozhodnutí

1. Primární platforma je Linux desktop.
2. Backend a doménová logika použijí Rust stable.
3. Desktop UI bude GTK 4 + libadwaita; Relm4 se ověří v prototypu.
4. První renderer glóbu bude GtkGLArea + OpenGL. Renderer zůstane oddělený od UI, aby bylo možné později vyměnit implementaci.
5. Lokální datová vrstva použije SQLite + FTS5.
6. Primární distribuce bude Flatpak; AppImage může být doplňková.
7. Aplikační kód bude licencován jako GPL-3.0-or-later.

## Následky

- Workspace neobsahuje GTK závislosti ještě ve fázi 0.
- Minimální verze GTK 4 a libadwaita se upřesní před fází 1 podle cílové distribuce.
- Doménová logika zůstane nezávislá na GTK.
