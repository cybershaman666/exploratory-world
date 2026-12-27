# Exploratory World

Nativní desktopová aplikace pro objevování propojených znalostí. Hlavním vstupem má být stylizovaný interaktivní globus, ale stejně důležité jsou objekty, technologie, lidé, materiály a další entity.

> **Aktuální stav:** fáze 1 — desktop shell a interaktivní globus. Datové konektory a ostatní fáze jsou teprve plánované.

## Dokumenty

- [Projektový brief a technická specifikace](EXPLORATORY_WORLD_PROJECT_BRIEF.md)
- [Architektura](docs/ARCHITECTURE.md)
- [Pravidla pro data a licence](DATA_POLICY.md)
- [Počáteční technologická rozhodnutí](docs/adr/0001-initial-technology-decisions.md)
- [Pravidla pro přispívání](CONTRIBUTING.md)

## Technický základ

- Rust stable a Cargo workspace
- desktop shell: GTK 4 + libadwaita
- 3D globus: GtkGLArea + OpenGL
- lokální geografická data: Natural Earth 110m GeoJSON
- budoucí znalostní databáze: SQLite + FTS5
- multimédia: GStreamer
- primární distribuce: Flatpak; AppImage jako doplňková varianta

Vývoj je ověřen na GTK 4.24.2 a libadwaita 1.10.0. Pro GLArea je vyžadováno GTK 4.12 nebo novější a desktop OpenGL 3.3.

## Struktura

```text
app/                 GTK desktop shell and OpenGL globe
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

Aplikace zobrazuje lokální glóbus bez internetového připojení. Tažení otočí Zemi, kolečko mění zoom a kliknutí vybere stát v kontextovém panelu. Tlačítko **Resetovat pohled** vrátí výchozí nastavení.

V prostředí, které mění `LD_LIBRARY_PATH` (například některé vývojové toolchainy), použij spouštěcí skript. Odstraní kolizi se systémovou Mesa knihovnou a spustí aplikaci na Waylandu i X11:

```bash
./scripts/run-desktop.sh
```

Geografická data: [Natural Earth 110m Admin 0 Countries](https://github.com/nvkelso/natural-earth-vector/blob/master/geojson/ne_110m_admin_0_countries.geojson), public domain.

## Licence

Aplikační kód je licencován pod **GPL-3.0-or-later**. Externí obsah si zachovává vlastní licenci; viz [DATA_POLICY.md](DATA_POLICY.md).
