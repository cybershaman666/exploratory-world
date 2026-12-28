# Exploratory World

Nativní desktopová aplikace pro objevování propojených znalostí. Hlavním vstupem má být stylizovaný interaktivní globus, ale stejně důležité jsou objekty, technologie, lidé, materiály a další entity.

> **Aktuální stav:** první kompletní vertikální scénář — RV Investigator na globu, technické parametry, diesel-elektrický pohon a oficiální online video. Externí konektory a pokročilé diagramy jsou teprve plánované.

## Dokumenty

- [Projektový brief a technická specifikace](EXPLORATORY_WORLD_PROJECT_BRIEF.md)
- [Architektura](docs/ARCHITECTURE.md)
- [Pravidla pro data a licence](DATA_POLICY.md)
- [Počáteční technologická rozhodnutí](docs/adr/0001-initial-technology-decisions.md)
- [Pravidla pro přispívání](CONTRIBUTING.md)

## Technický základ

- Rust stable a Cargo workspace
- desktop shell: GTK 4 + libadwaita
- 3D globus: GtkGLArea + OpenGL s offline Earth texturou a hladkým sphere shaderem
- lokální geografická data: Natural Earth 110m GeoJSON
- lokální znalostní databáze: SQLite + FTS5
- multimédia: GTK MediaFile / MediaControls s GStreamer backendem; oficiální online embedy přes WebKitGTK 6
- primární distribuce: Flatpak; AppImage jako doplňková varianta

Vývoj je ověřen na GTK 4.24.2 a libadwaita 1.10.0. Pro GLArea je vyžadováno GTK 4.12 nebo novější a desktop OpenGL 3.3. Oficiální video embedy vyžadují systémový WebKitGTK 6 (`webkitgtk-6.0`).

## Struktura

```text
app/                 GTK desktop shell and OpenGL globe
crates/ew-core/      domain logic without GTK dependencies
crates/ew-storage/   SQLite schema, seed import and knowledge queries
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

Aplikace zobrazuje lokální glóbus bez internetového připojení. Tažení otočí Zemi s plynulým dojížděním, kolečko nebo tlačítka **+/−** mění nelineární zoom s jemnějším ovládáním blízko povrchu a kliknutí vybere stát. Kliknutí na objev v pravém panelu automaticky zaostří jeho polohu; u entity bez přímých souřadnic použije zemi z discovery záznamu. **Přiblížit výběr** centrum vybraného státu přiblíží; při větším zoomu se jeho název zobrazí přímo na glóbu. **Resetovat pohled** vrátí výchozí nastavení.

Výběr státu otevře kurátorované objevy z lokální SQLite databáze. **Náhodný objev** vybere libovolnou entitu a inspektor umožní procházet typované vztahy, technické atributy a zdroje. Databáze se ukládá do `~/.local/share/exploratory-world/exploratory.db`. Dokumenty se skládají z textových, mapových, obrazových a mediálních bloků; lokální audio a video se přehrávají přímo v obsahu. Demo média v `resources/media` jsou původní CC0 soubory. Renderer podporuje i diagramy, komponenty a datové bloky. Mechanismus interaktivních hotspotů je dostupný; demo hotspoty v ukázkovém obrázku ukazují navigaci na související entity.

První vertikální scénář **RV Investigator** je dostupný přímo z oranžového markeru na globu i ze seznamu objevů. Otevře technické parametry, provozovatele, místo stavby, princip diesel-elektrického pohonu a oficiální YouTube embed CSIRO. Ukázková poloha v Tichém oceánu není aktuální poloha lodi. Technické hodnoty CSIRO zatím nesou stav `official_source_pending`, protože přímé otevření oficiální stránky bylo v vývojovém prostředí blokováno. Video se nestahuje ani neukládá offline; jeho přehrání vyžaduje internet.

Skutečné licencované ilustrácie a technické nákresy jsou dalším krokem.

V prostředí, které mění `LD_LIBRARY_PATH` (například některé vývojové toolchainy), použij spouštěcí skript. Odstraní kolizi se systémovou Mesa knihovnou a spustí aplikaci na Waylandu i X11:

```bash
./scripts/run-desktop.sh
```

Geografická data: [Natural Earth 110m Admin 0 Countries](https://github.com/nvkelso/natural-earth-vector/blob/master/geojson/ne_110m_admin_0_countries.geojson), public domain. Offline textura `resources/textures/earth.png` se dá znovu vygenerovat skriptem `scripts/generate_earth_texture.py`; PNG je součástí repozitáře, takže aplikace texturu nestahuje. Kurátorovaný seed používá odkazy na Wikipedii pod licencí CC BY-SA 4.0; jednotlivé zdroje jsou uloženy v databázi.

## Licence

Aplikační kód je licencován pod **GPL-3.0-or-later**. Externí obsah si zachovává vlastní licenci; viz [DATA_POLICY.md](DATA_POLICY.md).
