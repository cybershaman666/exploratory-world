# Architektura

## Hranice vrstev

`GTK 4 + libadwaita → application services → Rust Core → SQLite / provider adapters`

- GTK widgety a změny UI zůstávají na hlavním GUI threadu.
- Síť, import, indexování a dekódování nesmějí blokovat UI.
- UI neobsahuje SQL dotazy ani logiku poskytovatelů.
- Doménové moduly nezávisí na GTK.
- Všechna externí volání mají timeout, rate limit, retry/backoff a chybový stav.

## Moduly

- `globe`: projekce, rotace, logaritmický zoom, focus entity a výběr místa.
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
app/                 GTK shell, globus, discovery, inspektor a multimediální renderer
crates/ew-core/      geografická data a doménová logika bez UI závislostí
crates/ew-storage/   SQLite schéma, seed import a dotazy na znalostní graf
```

Discovery panel a `ContentRenderer` volají pouze rozhraní `ew-storage`; SQL zůstává mimo GTK. Seed obsahuje lokální geometrie Natural Earth, kurátorované entity se zdroji, licencemi, atributy, typovanými vztahy, multimediální dokumenty a `entity_media` hotspoty s relativními souřadnicemi a cílovými entitami. Tabulka `entity_locations` umožňuje umístit objev na globu i mimo polygony států; stav `illustrative` odděluje ukázkovou polohu od skutečné polohy objektu. Kliknutí na discovery předá entitu focus handleru, který použije přímé souřadnice nebo zemi z discovery záznamu. Globe renderer používá vloženou equirectangular Natural Earth texturu s mipmapingem; nepoužívá plošné trojúhelníky států, takže se na povrchu neobjevují facetované barvy. Lokální média používají GTK media widgety s GStreamer backendem. Blok `video_embed` používá WebKitGTK 6 pro oficiální online přehrávače a nikdy nevytváří offline kopii. Externí poskytovatelé navážou ve fázi 4.
