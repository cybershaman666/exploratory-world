# EXPLORATORY WORLD
## Projektový brief a technická specifikace 0.2

**Datum:** 27. 12. 2026  
**Cílová platforma:** Linux desktop  
**Charakter projektu:** open-source, offline-first, discovery-first multimediální atlas

---

## 1. Vize produktu

Exploratory World je samostatná desktopová aplikace, která umožňuje poznávat svět prostřednictvím interaktivního globusu a univerzální sítě propojených znalostí. Není to vyhledávač, katalog odkazů ani běžná encyklopedie. Je to prostředí pro spontánní objevování.

Globus je přirozeným vstupem, nikoliv hranicí obsahu. Uživatel může začít u země, města, krajiny nebo řeky, ale stejně tak u vlaku, budovy, stroje, výrobku, hudebního nástroje, materiálu, technologie, člověka či společnosti. Nemusí znát název ani správné klíčové slovo. Může si všimnout objektu na fotografii, mapě nebo v příběhu a postupně zjistit, co je zač, kdo jej navrhl či vyrobil, jak funguje, proč vznikl a s čím souvisí. Cílem je objevovat i věci, o jejichž existenci uživatel předem nevěděl.

Inspirací je multimediální Microsoft Encarta: její propojení textu, map, fotografií, videa, zvuku, hudby a animací do jednoho souvislého uživatelského prostředí. Nepřebírá se zastaralý vzhled ani obsah, ale principy jejího UX.

### Základní produktové zásady

1. **Objevování před vyhledáváním.** Vyhledávání může existovat jako doplněk, ale nikdy nesmí být hlavní vstupní branou.
2. **Jeden svět, jedno rozhraní.** Text, fotografie, video, audio, mapy, grafy a interaktivní prvky tvoří jeden obsahový celek.
3. **Technologie ustupuje do pozadí.** Uživatel nemá řešit, z jaké služby pochází médium nebo jaký backend jej vykresluje.
4. **Nativní desktopová aplikace.** Nejde o webovou stránku zabalenou do okna. Jádro aplikace a lokální obsah musí fungovat bez běžného browseru.
5. **Offline-first.** Základní svět, navigace a lokální znalostní obsah fungují bez internetu. Online zdroje svět rozšiřují, ale nejsou podmínkou jeho existence.
6. **Otevřený ekosystém.** Žádný poskytovatel nesmí být kritickou závislostí. Konektory lze přidávat, vypínat nebo nahrazovat.
7. **Kvalita nad kvantitou.** Lepší je několik dobře vybraných, ověřených a propojených objevů než stovky náhodných odkazů.
8. **Transparentní původ obsahu.** Každé převzaté dílo a významný fakt musí mít dohledatelný zdroj; u médií také autora a licenci, pokud jsou dostupné.
9. **Místo i objekt jsou vstupní branou.** Znalostní systém nesmí být omezený na geografické body. Musí stejně dobře reprezentovat místa, věci, stavby, stroje, technologie, materiály, lidi, organizace, události a kulturní jevy.
10. **Vysvětlovat souvislosti a původ.** U objektů má být možné přirozeně přejít od toho, co vidím, k tomu, kdo to navrhl, kdo to vyrobil, jak to funguje, z čeho se to skládá, proč to vzniklo a jak se to vyvíjelo.

### Co produkt není

- Není to další webový vyhledávač.
- Není to pouze 3D mapa nebo Google Earth klon.
- Není to dashboard plný dlaždic a doporučovacích karet.
- Není to agregátor, který pouze otevírá externí weby.
- Není to chatbot, jehož hlavním rozhraním je textové pole.

---

## 2. Cílový uživatelský zážitek

### Výchozí obrazovka

Po spuštění se zobrazí stylizovaný 3D globus. Bez povinného vyhledávacího pole, bez seznamu článků a bez přeplněného dashboardu.

Vizuální směr:
- tmavé, klidné oceány;
- přirozené odstíny pevnin;
- jemné výškové stínování a reliéf;
- decentní hranice států a popisky, které přibývají až při přiblížení;
- minimum ikon a vizuálního šumu;
- plynulá rotace, zoom a výběr oblasti.

### Cesta objevování

1. Uživatel si prohlíží globus a přiblíží oblast.
2. Aplikace nabídne zajímavosti dané oblasti, včetně méně známých jevů.
3. Uživatel otevře objev, například horskou železnici v Japonsku, konkrétní vlak, stanici, most nebo technické zařízení.
4. Detail se zobrazí jako integrovaný multimediální příběh: text, fotografie, video z kabiny, mapa trasy, zvuky nádraží, technické schéma, statistiky a historické souvislosti.
5. Uživatel může pokračovat od místa k objektu a od objektu k jeho částem, konstruktérům, designérům, výrobcům, materiálům, technologiím a principům fungování. Například vlak → trakční systém → elektromotor → výrobce → použitý materiál → historie technologie.
6. Související objevy umožní pokračovat také k širším tématům, například k vodní energetice, geologii, urbanismu, průmyslovému designu nebo historii dopravy.
7. Návrat zachová kontext, polohu na globusu a ideálně i pozici v obsahu.

### Rozvržení aplikace

- **Hlavní plocha:** globus nebo integrovaná obsahová scéna.
- **Boční navigace:** vrstvy a tematické okruhy; může být skrytá.
- **Kontextový panel:** informace o vybraném místě, objektu nebo objevu.
- **Obsahová plocha:** multimediální dokument s jednotným rendererem.
- **Inspektor objektu:** jednotné zobrazení identity, vlastností, technických parametrů a vztahů dané entity; může se otevřít z mapy, fotografie, diagramu nebo textu.
- **Globální ovládání médií:** jednotné pro lokální audio/video; externí přehrávače mohou mít vlastní ovládání, pokud to vyžaduje jejich platforma.

Média se nesmí otevírat do samostatných VLC oken nebo do běžného browseru. Lokální média budou vykreslena přímo v obsahu. U služeb typu YouTube nebo Dailymotion se oficiální přehrávač vloží do vyhrazeného místa uvnitř stejné obrazovky. Jeho vnitřní ovládání a chování však nelze libovolně přepisovat.

---

### Průzkum objektů: od „co je to?“ k „jak a proč to funguje?“

Exploratory World nesmí být pouze geografickou encyklopedií. Geografie poskytuje přirozenou mapu světa, ale poznávání musí pokračovat k věcem, které svět tvoří. Uživatel může narazit na vlak, most, budovu, turbínu, židli, hudební nástroj nebo výrobní zařízení a otevřít jejich vlastní průzkumnou cestu.

U každého objektu se podle dostupnosti dat mohou postupně odkrývat tyto vrstvy:

1. **Identita:** co to je, typ, model, varianta, název a alternativní označení.
2. **Původ:** kdo a kdy objekt navrhl, vyvinul, vyrobil nebo uvedl do provozu; kde a proč vznikl.
3. **Fungování:** princip činnosti, pohon, mechanismy, konstrukce, komponenty a technické parametry.
4. **Design a architektura:** autorství, ergonomie, estetický směr, konstrukční rozhodnutí a kulturní kontext.
5. **Materiály a výroba:** z čeho je objekt vyroben, jaké výrobní postupy byly použity a proč.
6. **Provoz a dopad:** k čemu slouží, jak se používá, jaký problém řeší a jak ovlivnil své okolí.
7. **Vývoj:** předchůdci, inspirace, varianty, nástupci a změny v čase.

Ne všechny objekty musí mít všechny vrstvy. Aplikace zobrazuje pouze doložené informace a jasně rozlišuje ověřené údaje, odhady a neznámé hodnoty.

Důležitá je také možnost vybírat entity přímo z médií: například kliknout na označený vlak na fotografii, na součást v technickém schématu nebo na budovu v panoramatu. To umožní pokračovat v průzkumu bez znalosti názvu objektu. Rozpoznávání objektů pomocí AI může být pozdější volitelnou funkcí; MVP může používat ručně připravené hotspoty a anotace.

---

## 3. Doporučený technologický stack

### Základ

| Vrstva | Technologie | Rozhodnutí / účel |
|---|---|---|
| OS | Linux | Primární a první cílová platforma |
| UI toolkit | GTK 4 | Nativní desktopové rozhraní |
| Vizuální styl | libadwaita | Konzistentní GTK vzhled a komponenty |
| Rust/GTK vazby | gtk4-rs | Oficiální Rust bindings pro GTK |
| UI architektura | Relm4 | Volitelná, doporučená vrstva pro komponenty a stav UI |
| Backend | Rust stable | Veškerá doménová logika, data, konektory a synchronizace |
| 3D globus MVP | GtkGLArea + OpenGL + glow | Přímé vykreslení do GTK widgetu |
| Matematika grafiky | glam | Vektory, matice, transformace a projekce |
| Databáze | SQLite + FTS5 | Lokální znalostní databáze a fulltext |
| Geometrie | geo + geo-types | Geografické výpočty a tvary |
| Prostorový index | rstar | R-tree index pro rychlé hledání objektů v okolí |
| Geografické soubory | GeoJSON / GeoPackage | Import a distribuce geografických dat |
| Multimédia | GStreamer + gstreamer-rs | Lokální audio/video a streamovací pipeline |
| HTTP klient | reqwest | Online API a download manager |
| Serializace | serde | JSON a datové manifesty |
| Async práce | tokio a/nebo GLib futures | Síťové a dlouhotrvající úlohy mimo GTK main thread |
| Logování | tracing | Diagnostika, logy konektorů a výkonu |
| Balíčkování | Flatpak | Primární distribuční formát; AppImage případně doplňkově |

### Proč GtkGLArea místo wgpu v první verzi

GtkGLArea je GTK widget určený pro OpenGL vykreslování a integruje výstup jako texturu do GTK renderovací scény. Pro první stylizovaný globus je to přímá a relativně jednoduchá cesta. Renderer musí být oddělený od UI, aby bylo možné později přejít na wgpu nebo jinou implementaci bez přepisování Discovery Engine a zbytku aplikace.

### Důležitá pravidla implementace

- GTK widgety a změny UI zůstávají na hlavním GUI threadu.
- Síť, import dat, indexování a dekódování nesmějí blokovat UI.
- UI nesmí přímo obsahovat SQL dotazy ani logiku poskytovatelů.
- Doménové moduly nesmějí záviset na GTK.
- Všechna externí volání musí mít timeout, rate limit, retry/backoff a chybový stav.
- Konektory musí být volitelné. Selhání jednoho zdroje nesmí rozbít aplikaci.

---

## 4. Architektura aplikace

```text
┌──────────────────────────────────────────────────────────┐
│                    GTK 4 + libadwaita                     │
│  Globe View · Navigation · Content View · Media Controls  │
└──────────────────────────────┬───────────────────────────┘
                               │ application services
┌──────────────────────────────▼───────────────────────────┐
│                         Rust Core                         │
│                                                          │
│  Discovery Engine     Entity / Knowledge Graph             │
│  Navigation           Content Renderer      Media Engine   │
│  Attributes & Claims  Relationships         Licensing      │
│  Package Manager      Provider Registry     Sync Manager  │
└──────────────┬─────────────────────┬─────────────────────┘
               │                     │
┌──────────────▼─────────────┐ ┌─────▼────────────────────┐
│       Local Data Layer     │ │     Provider Adapters     │
│ SQLite · FTS5 · GeoJSON    │ │ Wikimedia · Openverse     │
│ GeoPackage · Media Cache   │ │ Europeana · Radio etc.    │
└────────────────────────────┘ └───────────┬───────────────┘
                                            │
                                   External APIs / services
```

### Moduly

- `globe`: vykreslení glóbu, rotace, zoom, výběr země a místa.
- `geography`: země, regiony, místa, hranice, souřadnice a geometrie.
- `entities`: jednotná identita míst, věcí, staveb, vozidel, technologií, materiálů, jazyků, písem, kulturních jevů, lidí, organizací a událostí.
- `knowledge_graph`: typované vztahy mezi entitami, jejich vlastnosti, tvrzení, časová platnost a provenience.
- `discovery`: výběr a řazení zajímavostí podle oblasti, tématu, vzácnosti, kvality a aktuální cesty objevování.
- `content`: kompozice multimediálních dokumentů z bloků, které mohou odkazovat na libovolnou entitu.
- `media`: společné rozhraní pro obraz, audio, video, streamy a přehrávání.
- `providers`: samostatné adaptéry externích zdrojů.
- `licensing`: vyhodnocení práv, atribuce a povolených operací.
- `storage`: SQLite, soubory, cache a migrace.
- `offline`: balíčky regionů/témat, download manager a kontrola dostupnosti.
- `sync`: aktualizace dat, změny zdrojů a synchronizace.

### Návrh struktury repozitáře

```text
exploratory-world/
├── Cargo.toml
├── Cargo.lock
├── LICENSE
├── README.md
├── CONTRIBUTING.md
├── THIRD_PARTY_NOTICES.md
├── docs/
│   ├── PRODUCT_BRIEF.md
│   ├── ARCHITECTURE.md
│   ├── DATA_POLICY.md
│   └── adr/
├── crates/
│   ├── ew-core/
│   ├── ew-geography/
│   ├── ew-discovery/
│   ├── ew-entities/
│   ├── ew-knowledge-graph/
│   ├── ew-content/
│   ├── ew-media/
│   ├── ew-storage/
│   ├── ew-providers/
│   └── ew-offline/
├── app/
│   ├── src/main.rs
│   └── src/ui/
├── data/
│   ├── seed/
│   ├── schemas/
│   └── manifests/
├── resources/
│   ├── shaders/
│   ├── icons/
│   └── textures/
└── tests/
```

Pro MVP lze začít jednodušším jedním Cargo workspace a moduly uvnitř `src/`. Rozdělení do samostatných crates má smysl až ve chvíli, kdy se hranice modulů ustálí.

---

## 5. Obsahový systém: jedna multimediální kompozice

Klíčová součást produktu. Nevyvíjet samostatné obrazovky pro Wikipedii, video, hudbu a galerii. Obsah se skládá do jednoho dokumentu pomocí společného rendereru.

### Typy bloků v dokumentu

- `heading`, `paragraph`, `quote`, `fact`, `source_note`
- `image`, `image_gallery`, `historical_image`
- `video_local`, `video_embed`, `audio_local`, `audio_stream`
- `map`, `route`, `timeline`, `chart`, `table`
- `diagram`, `technical_specs`, `component_list`, `exploded_view`, `cross_section`
- `entity_reference`, `person_profile`, `organization_profile`, `related_entities`, `related_discoveries`
- `source_credit`

Blok nese obsah nebo referenci na obsah, rozvržení, metadata, původ a licenční informace. Dokument může míchat lokální a online prvky, ale uživatel ho vnímá jako jeden celek.

### Přehrávání

- Lokální audio a video: GStreamer, vložené přímo do obsahové plochy.
- Jednoduchá lokální média mohou využít GTK media widgets, složitější přehrávání přímo gstreamer-rs.
- YouTube/Dailymotion: oficiální embed/player zobrazený uvnitř vyhrazeného místa v aplikaci, pravděpodobně přes omezený WebKitGTK view. WebKitGTK není hlavní aplikace ani navigační prostředí.
- Externí přehrávače mohou mít vlastní ovládací prvky, reklamy, přihlášení či regionální omezení. Aplikace může sjednotit okolní layout, ale nesmí obcházet pravidla poskytovatele.
- Zvukové prostředí může pokračovat při procházení souvisejícího obsahu, s jasným globálním ovládáním.

---

## 6. Datové zdroje a konektory

Každý zdroj je samostatný adaptér. Discovery Engine pracuje s jednotným modelem obsahu, ale data, která poskytovatel zakazuje agregovat nebo dlouhodobě ukládat, musí zůstat oddělena a být zobrazována podle jeho podmínek.

### Doporučené pořadí integrace

| Priorita | Zdroj | Přínos | Poznámka |
|---|---|---|---|
| P0 | Natural Earth | Základní hranice a fyzická geografie | Data jsou public domain; ideální pro první glóbus |
| P0 | Wikidata | Strukturované entity, vztahy, souřadnice a identifikátory | Základ znalostního grafu; respektovat limity služby |
| P0 | Wikipedia / MediaWiki REST API | Články, souhrny, historie a textový kontext | Texty jsou licencované, nikoli public domain; zachovat atribuci a licenci |
| P0 | Wikimedia Commons | Fotografie, audio, video, historické mapy | U každého díla ověřit konkrétní licenci a autora |
| P1 | Openverse | Vyhledávání otevřených fotografií a audio děl | Licence z API ověřovat u originálního zdroje; Openverse upozorňuje, že přesnost licencí negarantuje |
| P1 | OpenStreetMap | Silnice, železnice, stanice, budovy a detailní infrastruktura | ODbL a atribuce; nevyužívat veřejný OSM tile server pro hromadné/offline stahování |
| P1 | Radio Browser | Rozhlasové stanice podle země, města, jazyka a žánru | Komunitní služba; dostupnost streamů se mění |
| P1 | Europeana | Evropské kulturní dědictví a muzejní sbírky | Vyžaduje API klíč; licence se liší podle jednotlivého díla |
| P1 | Internet Archive | Knihy, historické nahrávky, dokumenty a média | U každého materiálu ověřit práva a režim stažení |
| P2 | YouTube Data API + official player | Dokumenty, průjezdy tras, technická videa a virtuální prohlídky | Pouze oficiální přehrávač; žádné stahování, kopírování, offline playback ani nepovolená agregace API dat |
| P2 | Dailymotion API v2 + Player | Alternativní videokatalog a přehrávač | API vyžaduje access token; používat oficiální embed |
| P2 | MusicBrainz | Metadata interpretů, alb a nahrávek | Metadata, nikoli hudební streamovací knihovna |
| P2 | Freesound | Zvuky prostředí, přírody a dopravy | API podmínky rozlišují nekomerční a komerční použití; licence každé nahrávky zvlášť |
| P2 | Jamendo | Nezávislá hudba | API podmínky a komerční použití ověřit před integrací |
| Externí reference | Google Arts & Culture | Virtuální výstavy, sbírky a kulturní příběhy | Nepředpokládat veřejné univerzální API; používat kurátorované odkazy a otevřené alternativy, dokud není dohodnut oficiální přístup |

### Konektorové rozhraní

Všechny konektory mají společný kontrakt, například:

```rust
#[async_trait::async_trait]
pub trait ContentProvider: Send + Sync {
    fn id(&self) -> &'static str;

    async fn discover(
        &self,
        context: DiscoveryContext,
    ) -> Result<Vec<ProviderItem>, ProviderError>;

    async fn fetch_details(
        &self,
        item_id: &str,
    ) -> Result<ProviderItem, ProviderError>;
}
```

Konkrétní implementace může potřebovat odlišné metody pro vyhledávání, embed, stream, autentizaci nebo licenci. Společný kontrakt nesmí nutit poskytovatele k operacím, které jeho API nebo podmínky nepovolují.

---

## 7. Datový model a provenience

Základní datový princip: **všechno, co lze samostatně poznávat, je entita**. Místo není zvláštní typ databázového světa oddělený od věcí a lidí. Geografická poloha je jedna z vlastností a vztahů entity, nikoliv podmínka její existence.

### Typy entit

Příklady typů, které musí model zvládnout bez změny základní architektury:

- `place`: země, region, město, vesnice, hora, řeka, ostrov, stanice.
- `object`: konkrétní fyzický předmět nebo artefakt.
- `vehicle`: vlak, letadlo, loď, automobil, kosmické zařízení.
- `building` / `infrastructure`: budova, most, tunel, železnice, elektrárna, přístav.
- `machine` / `component`: stroj, zařízení, motor, podvozek, senzor, konstrukční součást.
- `technology` / `system`: princip, výrobní postup, pohon, dopravní nebo energetický systém.
- `material`: ocel, beton, dřevo, kompozit, keramika a další materiály.
- `person`: architekt, konstruktér, designér, vědec, umělec, řemeslník, historická osobnost.
- `organization`: výrobce, studio, univerzita, výzkumný ústav, kulturní instituce.
- `event`: historická událost, uvedení výrobku, stavba, výstava, technologický milník.
- `language`: jazyk, jazyková varianta, dialekt nebo znakový jazyk.
- `writing_system`: písmo, abeceda, znaková soustava nebo pravopisný systém.
- `mythology` / `belief_system`: mytologie, kosmologie, náboženský či světonázorový systém; jeho příběhy a postavy mohou být samostatné entity.
- `work` / `tradition` / `concept`: umělecké dílo, hudební skladba, tradice, jazykový nebo mytologický koncept.
- `cultural_practice` / `artistic_movement`: zvyk, obřad, řemeslná praxe, hudební tradice, architektonický nebo designový směr.
- `species` / `ecosystem`: druh organismu nebo ekologický celek, pokud se rozšiřuje přírodovědný obsah.

Typy budou definované jako data a hierarchie, ne jako pevně zakódované Rust enumy, které by vyžadovaly změnu aplikace při každém novém oboru. Rust může mít obecný typ `EntityTypeId`; konkrétní typy budou v databázi.

### Základní tabulky

- `entities`: kanonická identita každé entity, její stabilní interní ID a základní typ.
- `entity_types`: hierarchie typů a jejich popis.
- `entity_labels`: názvy, alternativní názvy, transliterace a jazykové varianty; později i zápis v původním písmu a výslovnost.
- `entity_identifiers`: externí identifikátory, například Wikidata QID, VIAF nebo identifikátor výrobce.
- `entity_attributes`: typované vlastnosti a parametry, včetně jednotek, jazyka a případné časové platnosti.
- `entity_relations`: orientované a typované vztahy mezi dvěma entitami.
- `claims`: jednotlivá faktická tvrzení a hodnoty s uvedením zdroje, data získání, případné platnosti a stavu ověření.
- `topics`: témata a oborové štítky, které mohou propojovat různé typy entit.
- `discoveries`: kurátorované vstupní body a příběhy, které upozorňují na zajímavé entity nebo jejich skupiny; nejsou náhradou samotných entit.
- `places` / `spatial_features`: geometrie a geografické reprezentace navázané na `entity_id`. Ne každá entita musí mít polohu a jedna entita může mít více prostorových reprezentací.
- `content_documents` a `content_blocks`: multimediální dokumenty a jejich jednotlivé bloky.
- `media_assets`: fotografie, audio, video, mapa, technický diagram či 3D médium.
- `entity_media`: vazba médií na entity, včetně role média a případných hotspotů.
- `sources`: původ článku, databáze, API nebo dokumentu.
- `licenses`: licence, právní stav a povolené operace.
- `offline_packages`: manifesty stažitelných geografických a tematických balíčků.
- `provider_records`: externí identifikátory a metadata, pouze v rozsahu dovoleném daným API.

### Vztahy jako základ objevování

Vztahy musí být typované, směrové a dohledatelné ke zdroji. Příklady predikátů:

- `designed_by` — navrženo osobou nebo studiem;
- `manufactured_by` — vyrobeno organizací;
- `located_in` — nachází se v místě;
- `part_of` / `has_component` — je součástí / má součást;
- `powered_by` — používá určitý pohon;
- `uses_technology` — využívá technologii;
- `made_of` — je vyrobeno z materiálu;
- `built_for` — vzniklo pro určitý účel;
- `operates_on` — pracuje na infrastruktuře nebo systému;
- `inspired_by` / `influenced_by` — inspirováno / ovlivněno;
- `succeeded_by` / `derived_from` — vývojový předchůdce / odvozeno z;
- `created_by`, `discovered_by`, `studied_by`, `depicts`, `documents` a `related_to`;
- `spoken_in`, `written_in`, `uses_script`, `has_dialect`, `belongs_to_tradition`;
- `has_architectural_style`, `uses_material`, `influenced_design_of`.

Vazba nesmí být jen dvojice ID. Má mít zdroj, případné časové rozmezí, kvalifikátory a stav ověření. Například vztah „navrženo osobou X“ může být doložen jiným zdrojem než technický údaj o výkonu motoru. Rozporná tvrzení se nesmějí tiše slít do jedné hodnoty.

### Příklad: vlak jako vstupní bod

Uživatel klikne na vlak na mapě nebo na fotografii. Aplikace jej identifikuje jako entitu typu `vehicle` a může nabídnout navázané cesty: model a výrobce; designér a vývojový tým; motor a trakční systém; podvozek a brzdy; materiály; trať a infrastruktura; provozní účel; historický vývoj. Z detailu motoru se dá pokračovat k principu elektromotoru, z výrobce k jeho dalším produktům a z trati k historii regionu. Stejný princip funguje pro budovu, most, nástroj, hudební nástroj, materiál nebo kulturní tradici.

### Příklad datového záznamu entity

```json
{
  "id": "entity-train-example",
  "type": "vehicle",
  "labels": {
    "en": "Example high-speed train",
    "cs": "Ukázkový vysokorychlostní vlak"
  },
  "identifiers": {
    "wikidata": "Q..."
  },
  "attributes": [
    { "key": "traction_type", "value": "electric", "source_id": "source-001" }
  ],
  "relations": [
    { "predicate": "manufactured_by", "target_id": "entity-manufacturer-example", "source_id": "source-002" },
    { "predicate": "powered_by", "target_id": "entity-traction-system-example", "source_id": "source-003" }
  ]
}
```

Jde o schematický příklad datového formátu, nikoliv o faktografický záznam konkrétního vlaku.

### Příklad záznamu média

```json
{
  "id": "media-000123",
  "kind": "image",
  "title": "Railway in Kurobe Gorge",
  "creator": "Example Photographer",
  "provider": "wikimedia_commons",
  "source_url": "https://commons.wikimedia.org/…",
  "license_id": "CC-BY-SA-4.0",
  "local_path": "media/images/media-000123.jpg",
  "offline_allowed": true,
  "redistribution_allowed": true,
  "attribution": "Title — Creator — Source — License"
}
```

Neznámá licence znamená výchozí zákaz automatického stažení a redistribuce. Licence nesmí být odhadována z názvu webu ani z licence celého API. U Creative Commons se u každého použitého díla eviduje minimálně název, autor, zdroj a licence; další podmínky jako NC, ND a SA musí být respektovány.

---

## 8. Offline strategie: Balanced

Offline režim je součást jádra, nikoliv volitelný doplněk.

### Základní instalace musí obsahovat

- stylizovaný globus a nízkoúrovňová geografická data;
- kontinenty, státní hranice, názvy zemí a základní místa;
- základní kurátorovaný katalog objevů ze všech světadílů;
- témata, vztahy a základní znalostní obsah;
- lokální SQLite databázi a vyhledávání v uloženém obsahu;
- metadata zdrojů a licencí.

### Regionální a tematické balíčky

Uživatel si může stáhnout například Japonsko, Island, železniční infrastrukturu nebo polární oblasti. Balíčky mohou obsahovat podrobnější geodata, články, fotografie, diagramy a média, jejichž licence offline uložení dovoluje.

Cílový rozsah pro uživatelsky vybrané offline balíčky je přibližně **10–30 GB**, ale skutečná velikost se stanoví až podle reálného obsahu a komprese. Není to slib, že celý svět bude včetně všech videí offline.

### Co offline nebude

- YouTube videa přes YouTube API.
- Obsah, u kterého licence nebo podmínky poskytovatele zakazují ukládání či offline přehrávání.
- Online rozhlasové streamy bez staženého a licenčně povoleného lokálního záznamu.

Aplikace musí tyto limity vysvětlit, ale nesmí kvůli nim znepřístupnit zbytek článku nebo související lokální obsah.

---

## 9. Open-source a licence projektu

### Doporučení

- **Aplikační kód:** GPL-3.0-or-later jako výchozí licence.
- **Dokumentace:** CC BY-SA 4.0 nebo jiná jasně uvedená otevřená licence.
- **Vlastní datové balíčky:** licence uvedená v manifestu každého balíčku.
- **Externí obsah:** zachovává původní licenci; open-source licence aplikace se na něj automaticky nevztahuje.

Připravit soubory `LICENSE`, `THIRD_PARTY_NOTICES.md`, `DATA_POLICY.md` a automatickou kontrolu licenčních metadat při importu.

---

## 10. Roadmapa

### Fáze 0 — Projektový základ

- Založit Git repozitář a Cargo workspace.
- Zvolit GPL-3.0-or-later pro aplikační kód.
- Připravit README, architekturu, pravidla přispívání a první ADR dokumenty.
- Rozhodnout minimální podporovanou verzi GTK a distribuční metodu.

**Výstup:** sestavitelný prázdný projekt a jasná pravidla.

### Fáze 1 — Desktop shell a globus

- GTK 4 + libadwaita aplikace.
- Relm4 komponenty, pokud se potvrdí jejich přínos pro stav UI.
- GtkGLArea renderer s OpenGL.
- Stylizovaná koule, oceány, kontinenty a státní hranice z Natural Earth.
- Rotace, zoom, výběr země a jednoduchý kontextový panel.
- Základní offline provoz.

**Výstup:** samostatná aplikace, kterou lze spustit bez internetu a prohlížet v ní Zemi.

### Fáze 2 — Geografie, entity a discovery

- SQLite schéma a seed data pro univerzální entity.
- Země, regiony, místa, objekty, stavby, vozidla, technologie, lidé a organizace.
- Typované vztahy mezi entitami včetně zdrojů a časové platnosti.
- Náhodný objev a „Co je tady zajímavého?“ pro vybranou oblast nebo právě zobrazený objekt.
- Cesty objevování: místo → objekt → součást → technologie → konstruktér/výrobce → související místo nebo historický kontext.
- Kurátorovaný počáteční dataset přibližně 50–100 kvalitních záznamů a jejich vztahů, ne automaticky generované stránky.

**Výstup:** uživatel může začít u místa nebo konkrétní věci a přirozeně pokračovat přes její původ, konstrukci, fungování, autory a souvislosti.

### Fáze 3 — Unified Content Renderer

- Dokument složený z textových, obrazových, mapových a mediálních bloků.
- Fotogalerie a zobrazení zdrojů.
- Integrované lokální audio/video přes GStreamer.
- Bloky pro technické parametry, diagramy, řezy, seznamy komponent a profily lidí či organizací.
- Bloky pro ukázky výslovnosti, zvukové ukázky jazyků, ukázky písem a přepisy.
- Možnost označit entitu přímo v textu, fotografii, mapě nebo technickém diagramu a otevřít její inspektor.
- Zachování navigačního kontextu a pozice při návratu.
- Jednotný vzhled a ovládání v celém obsahu.

**Výstup:** první multimediální „Encarta-like“ obsah, ve kterém lze zkoumat nejen místo, ale i jednotlivé věci a jejich části.

### Fáze 4 — Základní otevřené zdroje

- Wikipedia / MediaWiki REST.
- Wikidata.
- Wikimedia Commons.
- Openverse.
- U každého výsledku původ, autor a licence.
- Rate limiting, cache a chování při výpadku zdroje.

**Výstup:** obsah se umí doplňovat z otevřených zdrojů a bezpečně ukládat, kde to licence dovoluje.

### Fáze 5 — Offline balíčky

- Manifest balíčku.
- Správce stahování, pozastavení a pokračování.
- Kontrola licence a diskového prostoru.
- Aktualizace a integrita souborů.
- První regionální balíček, například Japonsko.

**Výstup:** uživatel stáhne oblast a může ji plnohodnotně prozkoumávat bez internetu.

### Fáze 6 — Další multimédia a poskytovatelé

- Radio Browser, Europeana, Internet Archive, MusicBrainz a vhodné hudební/zvukové zdroje.
- YouTube a Dailymotion přes povolené oficiální embed přehrávače.
- Volitelná integrace Google Arts & Culture přes oficiální odkazy nebo partnerství.
- Rozšířený přehrávač, titulky a zvukové prostředí.

**Výstup:** širší multimediální ekosystém bez závislosti na jediném providerovi.

### Fáze 7 — Pokročilé poznávání

- Časové osy, historické vrstvy a porovnání míst i objektů v čase.
- Trasové průjezdy, infrastruktura a technické diagramy.
- Interaktivní řezy, rozložené pohledy, popsané komponenty a 3D modely tam, kde existují kvalitní a licenčně použitelné podklady.
- Propojení architektury, průmyslového a produktového designu, konstrukce, materiálů a technologií.
- Lepší graf souvislostí a objevování neobvyklých témat.
- Volitelná AI vrstva pro vysvětlování a doporučování souvislostí, nikoliv jako hlavní rozhraní.

**Výstup:** bohatý svět propojených poznatků, od geografických míst až po vnitřní principy konkrétních objektů.

---

## 11. Definice MVP a kritéria hotovosti

MVP není hotové, dokud nesplňuje všechny následující body:

- Aplikace se spustí jako samostatný GTK desktop program.
- Zobrazí stylizovaný interaktivní globus.
- Uživatel může globus otáčet, přibližovat a vybrat stát nebo oblast.
- Zobrazuje lokálně uložené objevy pro vybranou oblast.
- Má základní univerzální model entit alespoň pro místo, fyzický objekt/vozidlo, osobu, organizaci, technologii, jazyk a písmo.
- Umí uložit a zobrazit několik typovaných vztahů, například „navrhl“, „vyrobil“, „nachází se v“, „používá technologii“ a „je součástí“.
- Uživatel otevře detail místa nebo objektu a přejde na související entitu.
- Obsah je složen v jednom integrovaném rendereru.
- Základní text, fotografie a alespoň jedno lokální audio/video médium fungují přímo v aplikaci.
- Aplikace se základním obsahem funguje bez internetu.
- Žádné základní workflow nevyžaduje běžný browser ani samostatný přehrávač.
- U každého převzatého obsahu je uložen původ a licenční stav.

### Co není podmínkou MVP

- Kompletní globální databáze.
- Všechny externí konektory.
- YouTube offline playback.
- AI funkce.
- Fotorealistický terén a 3D budovy.
- Synchronizace mezi zařízeními.

---

## 12. První konkrétní vývojové kroky

1. Vytvořit repozitář `exploratory-world`.
2. Nainstalovat Rust stable, GTK 4, libadwaita a GStreamer vývojové balíčky.
3. Vytvořit minimální GTK aplikaci s jedním oknem.
4. Přidat GtkGLArea a zobrazit jednoduchou kouli se shaderem.
5. Připravit import Natural Earth: pobřeží a státní hranice.
6. Přidat rotaci myší a zoom.
7. Přidat SQLite databázi s několika ručně připravenými místy, objekty a vztahy.
8. Kliknutí na stát zobrazí lokální objev; výběr konkrétního objektu otevře jeho inspektor.
9. Přidat několik propojených ukázkových entit: místo, vozidlo nebo stavbu, výrobce, návrháře a technologii; doplnit jeden příklad jazyka a písma.
10. Teprve poté rozšiřovat renderer o multimediální bloky.

### Arch Linux / EndeavourOS — výchozí vývojové balíčky

Názvy balíčků a potřebné pluginy se mohou podle distribuce a verze měnit; před instalací je vhodné ověřit aktuální balíčky v repozitářích.

```bash
sudo pacman -S --needed \
  base-devel pkgconf rustup \
  gtk4 libadwaita \
  gstreamer gst-plugins-base gst-plugins-good \
  gst-plugins-bad gst-libav \
  mesa

rustup default stable
rustc --version
cargo --version
```

WebKitGTK bych přidal až ve fázi integrace externích přehrávačů, nikoli jako základ aplikace.

---

## 13. Technická rozhodnutí, která je potřeba výslovně zaznamenat

| Rozhodnutí | Výchozí volba | Stav |
|---|---|---|
| Primární platforma | Linux | Schváleno |
| UI toolkit | GTK 4 + libadwaita | Schváleno |
| Backend | Rust | Schváleno |
| UI architektura | Relm4 | Doporučeno, ověřit v prototypu |
| Vizuální styl | Stylizovaný atlasový globus | Schváleno |
| První renderer | GtkGLArea + OpenGL | Doporučeno |
| Databáze | SQLite + FTS5 | Doporučeno |
| Offline strategie | Balanced, regionální balíčky cca 10–30 GB podle výběru | Schváleno jako cíl |
| Obsahové rozhraní | Jeden integrovaný multimediální renderer | Schváleno jako princip |
| Zdrojový kód | GPL-3.0-or-later | Doporučeno |
| YouTube | Oficiální embed, žádné nepovolené stahování/offline | Omezeno podmínkami služby |
| Google Arts & Culture | Externí reference / případné partnerství | Bez předpokladu veřejného API |

---

## 14. Referenční dokumentace

- GTK a Rust: https://www.gtk.org/docs/language-bindings/rust/
- gtk4-rs: https://gtk-rs.org/gtk4-rs/stable/latest/docs/gtk4/
- GtkGLArea: https://gtk-rs.org/gtk4-rs/stable/latest/docs/gtk4/struct.GLArea.html
- Relm4: https://relm4.org/book/stable/
- GTK MediaFile: https://gtk-rs.org/gtk4-rs/stable/latest/docs/gtk4/struct.MediaFile.html
- GStreamer Rust bindings: https://gstreamer.freedesktop.org/documentation/rust/stable/latest/
- Natural Earth: https://www.naturalearthdata.com/ a https://www.naturalearthdata.com/about/terms-of-use/
- OpenStreetMap copyright/licence: https://www.openstreetmap.org/copyright
- OSM tile usage policy: https://operations.osmfoundation.org/policies/tiles/
- MediaWiki REST API: https://www.mediawiki.org/wiki/API:REST_API/en
- YouTube developer policies: https://developers.google.com/youtube/terms/developer-policies
- Dailymotion API v2: https://developers.dailymotion.com/reference/introduction
- Openverse API: https://api.openverse.org/v1/
- Europeana APIs: https://api.europeana.eu/en
- Radio Browser API: https://api.radio-browser.info/
- Creative Commons attribution: https://wiki.creativecommons.org/Best_practices_for_attribution

---

## Závěrečné shrnutí

Exploratory World má být moderní, otevřenou a offline-first evolucí multimediální encyklopedie. Jeho hlavním rozhraním je stylizovaný globus; jeho hlavním mechanismem je zvědavost; jeho hlavním obsahem jsou propojené multimediální příběhy. Globus je však pouze jedním vstupem do poznávání: stejně důležitým objektem může být vlak, most, budova, motor, materiál, hudební nástroj, člověk, výrobce nebo technologický princip.

Základem znalostí je univerzální graf entit a typovaných vztahů. Uživatel může přejít od místa k objektu, od objektu k jeho částem, od konstrukce k principu fungování a od výrobku k lidem a organizacím, které za ním stojí. Architektura, design, technika, historie, kultura a příroda nejsou oddělené sekce, ale propojené pohledy na tentýž svět.

GTK 4 a Rust tvoří nativní základ, SQLite a lokální balíčky zajišťují offline fungování a modulární konektory přivádějí otevřený i externí obsah. Veškerá média musí být součástí jednoho souvislého prostředí, nikoliv rozdrobená do cizích oken a aplikací.

**První milník není „mít celý svět“. První milník je mít funkční globus, vybrat na něm místo nebo objekt, zjistit, co to je, kdo a proč to vytvořil, jak to funguje, a přirozeně pokračovat k dalšímu objevu.**
