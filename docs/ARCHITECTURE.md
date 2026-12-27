# Architektura

## Hranice vrstev

`GTK 4 + libadwaita → application services → Rust Core → SQLite / provider adapters`

- GTK widgety a změny UI zůstávají na hlavním GUI threadu.
- Síť, import, indexování a dekódování nesmějí blokovat UI.
- UI neobsahuje SQL dotazy ani logiku poskytovatelů.
- Doménové moduly nezávisí na GTK.
- Všechna externí volání mají timeout, rate limit, retry/backoff a chybový stav.

## Moduly

- `globe`: vykreslení glóbu, rotace, zoom a výběr místa.
- `geography`: země, regiony, místa, hranice a geometrie.
- `entities`: jednotná identita míst, věcí, technologií, lidí a organizací.
- `knowledge_graph`: typované vztahy, tvrzení, časová platnost a provenience.
- `discovery`: výběr a řazení zajímavostí.
- `content`: multimediální dokumenty složené z bloků.
- `media`: společné rozhraní pro obraz, audio, video a streamy.
- `providers`: samostatné adaptéry externích zdrojů.
- `licensing`: práva, atribuce a povolené operace.
- `storage`: SQLite, soubory, cache a migrace.
- `offline`: balíčky, stahování a kontrola dostupnosti.
- `sync`: aktualizace dat a synchronizace.

## Aktuální workspace

```text
app/                 GTK desktop shell, projekce a OpenGL renderer
crates/ew-core/      geografická data a doménová logika bez UI závislostí
```

Rozdělení do dalších crates má smysl až po ustálení hranic modulů. Pro MVP lze moduly ponechat v jednom workspace.
