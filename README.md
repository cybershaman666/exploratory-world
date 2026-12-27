# Exploratory World

Nativní desktopová aplikace pro objevování propojených znalostí. Hlavním vstupem má být stylizovaný interaktivní globus, ale stejně důležité jsou objekty, technologie, lidé, materiály a další entity.

> **Aktuální stav:** fáze 0 — projektový základ. Desktop shell, globus a datové konektory jsou teprve plánované.

## Dokumenty

- [Projektový brief a technická specifikace](EXPLORATORY_WORLD_PROJECT_BRIEF.md)
- [Architektura](docs/ARCHITECTURE.md)
- [Pravidla pro data a licence](DATA_POLICY.md)
- [Počáteční technologická rozhodnutí](docs/adr/0001-initial-technology-decisions.md)
- [Pravidla pro přispívání](CONTRIBUTING.md)

## Technický základ

- Rust stable a Cargo workspace
- budoucí desktop shell: GTK 4 + libadwaita
- budoucí 3D globus: GtkGLArea + OpenGL
- lokální data: SQLite + FTS5
- multimédia: GStreamer
- primární distribuce: Flatpak; AppImage jako doplňková varianta

Minimální verze GTK 4 a libadwaita se upřesní před fází 1 podle cílové vývojové distribuce.

## Struktura

```text
app/                 desktop application (phase 1)
crates/ew-core/      domain logic without GTK dependencies
data/                seed data, schemas and package manifests
resources/           shaders, icons and textures
docs/                architecture and architecture decisions
tests/               integration tests
```

## Vývoj

```bash
cargo build --workspace
cargo test --workspace
cargo run -p exploratory-world
```

Momentálně spustitelná binárka pouze ověřuje workspace. GTK okno se doplní ve fázi 1.

## Licence

Aplikační kód je licencován pod **GPL-3.0-or-later**. Externí obsah si zachovává vlastní licenci; viz [DATA_POLICY.md](DATA_POLICY.md).
