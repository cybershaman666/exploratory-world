# Třetí strany

Tento soubor bude doplňován při integraci jednotlivých závislostí a datových zdrojů.

| Zdroj nebo knihovna | Použití | Poznámka k licenci |
|---|---|---|
| Natural Earth 110m Admin 0 Countries | lokální polygony států a offline Earth textura | public domain; https://github.com/nvkelso/natural-earth-vector |
| image (Rust) | dekódování vložené PNG textury | MIT |
| Wikidata | entity a identifikátory | respektovat podmínky služby a atribuci |
| Wikipedia / MediaWiki | kurátorovaný seed a textový kontext | CC BY-SA 4.0; zachovat atribuci, zdroj a licenci |
| Wikimedia Commons | fotografie, audio a video | ověřit licenci a autora každého díla |
| OpenStreetMap | geografická data | ODbL a atribuce; dodržovat usage policy |
| SQLite / rusqlite | lokální znalostní databáze a FTS5 | SQLite je public domain; rusqlite je MIT |
| Demo média v `resources/media` | ukázkové obrazové, audio a video bloky | původní soubory vytvořené pro projekt, CC0 |
| GTK 4 / libadwaita | desktop UI | C knihovny LGPL; Rust bindings MIT |
| GStreamer | lokální multimédia | LGPL; doplnit při přidání závislostí |
| WebKitGTK 6 / webkit6 | oficiální online video embedy | WebKitGTK LGPL; Rust bindings MIT; online pouze, bez offline kopie |
| CSIRO — RV Investigator | technické zdroje a odkaz na oficiální video | reference a atribuce; konkrétní média mají vlastní podmínky, automatické stažení se nepoužívá |
| YouTube | oficiální embed RV Investigator time-lapse | pouze oficiální embed; podmínky YouTube, bez stahování |

Před vydáním balíčku je nutné doplnit úplné notice pro všechny skutečně použité knihovny, fonty, datové sady a média.
