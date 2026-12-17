# Nuflow Multilingual Open Source EPUB Test Corpus

This corpus contains **132 verified free and open source EPUB fixtures** spanning all **44 supported languages** (3 books per language).

## Purpose
1. **End-to-End Pipeline Verification**: Verifies `pipeline::process()` across WebP, JPEG, and PNG conversions, image resizing, 4-level E-Ink grayscale, embedded font removal (with a minimal CC0 `OEBPS/fonts/dummy.ttf` font declared in `content.opf` and `@font-face` in `style.css`), and `<img>` `alt` cleanup across all 44 language encodings and scripts.
2. **Structural EPUB Validation**: Verifies `pipeline::validate()` passes on every converted book with zero broken links, valid OPF manifests, balanced XHTML, and spec-compliant OCF ZIP packaging.
3. **Multi-Script Unicode Integrity**: Validates Latin, Extended European/Polish, Cyrillic, Greek, Armenian, Georgian, and Southeast Asian scripts.

## Corpus Catalog (132 Books Across 44 Languages)

| Language | Title | Author | Path | License |
|---|---|---|---|---|
| `be` | **Паўлінка** | Янка Купала | `tests/corpus/be/paulinka.epub` | Public Domain / CC0 |
| `be` | **Новая зямля** | Якуб Колас | `tests/corpus/be/novaja-ziamlia.epub` | Public Domain / CC0 |
| `be` | **Вянок** | Максім Багдановіч | `tests/corpus/be/vianok.epub` | Public Domain / CC0 |
| `bg` | **Под игото** | Иван Вазов | `tests/corpus/bg/pod-igoto.epub` | Public Domain / CC0 |
| `bg` | **Бай Ганьо** | Алеко Константинов | `tests/corpus/bg/bay-ganyo.epub` | Public Domain / CC0 |
| `bg` | **Епопея на забравените** | Иван Вазов | `tests/corpus/bg/epopeya-na-zaboravenite.epub` | Public Domain / CC0 |
| `ca` | **Llibre d'Amic e Amat** | Ramon Llull | `tests/corpus/ca/llibre-d-amic-e-amat.epub` | Public Domain / CC0 |
| `ca` | **Tirant lo Blanc (Capítol I)** | Joanot Martorell | `tests/corpus/ca/tirant-lo-blanc.epub` | Public Domain / CC0 |
| `ca` | **L'Atlàntida** | Jacint Verdaguer | `tests/corpus/ca/l-atlantida.epub` | Public Domain / CC0 |
| `cs` | **R.U.R. (Rossum's Universal Robots)** | Karel Čapek | `tests/corpus/cs/rur.epub` | Public Domain / CC0 |
| `cs` | **Babička** | Božena Němcová | `tests/corpus/cs/babicka.epub` | Public Domain / CC0 |
| `cs` | **Máj** | Karel Hynek Mácha | `tests/corpus/cs/maj.epub` | Public Domain / CC0 |
| `cy` | **Pedair Cainc y Mabinogi** | Traddodiadol | `tests/corpus/cy/mabinogi.epub` | Public Domain / CC0 |
| `cy` | **Rhys Lewis** | Daniel Owen | `tests/corpus/cy/rhys-lewis.epub` | Public Domain / CC0 |
| `cy` | **Alun Mabon** | John Ceiriog Hughes | `tests/corpus/cy/alun-mabon.epub` | Public Domain / CC0 |
| `da` | **Kejserens nye Klæder** | Hans Christian Andersen | `tests/corpus/da/kejserens-nye-klaeder.epub` | Public Domain / CC0 |
| `da` | **Forførerens Dagbog** | Søren Kierkegaard | `tests/corpus/da/forfoererens-dagbog.epub` | Public Domain / CC0 |
| `da` | **Jeppe paa Bjerget** | Ludvig Holberg | `tests/corpus/da/jeppe-paa-bjerget.epub` | Public Domain / CC0 |
| `de` | **Faust: Eine Tragödie** | Johann Wolfgang von Goethe | `tests/corpus/de/faust.epub` | Public Domain / CC0 |
| `de` | **Die Verwandlung** | Franz Kafka | `tests/corpus/de/die-verwandlung.epub` | Public Domain / CC0 |
| `de` | **Wilhelm Tell** | Friedrich Schiller | `tests/corpus/de/wilhelm-tell.epub` | Public Domain / CC0 |
| `el` | **Οδύσσεια (Ραψωδία Α)** | Όμηρος | `tests/corpus/el/odyssey.epub` | Public Domain / CC0 |
| `el` | **Αντιγόνη** | Σοφοκλής | `tests/corpus/el/antigone.epub` | Public Domain / CC0 |
| `el` | **Ιλιάς (Ραψωδία Α)** | Όμηρος | `tests/corpus/el/iliad.epub` | Public Domain / CC0 |
| `en` | **Alice's Adventures in Wonderland** | Lewis Carroll | `tests/corpus/en/alices-adventures-in-wonderland.epub` | Public Domain / CC0 |
| `en` | **A Scandal in Bohemia** | Arthur Conan Doyle | `tests/corpus/en/a-scandal-in-bohemia.epub` | Public Domain / CC0 |
| `en` | **The Metamorphosis** | Franz Kafka | `tests/corpus/en/the-metamorphosis.epub` | Public Domain / CC0 |
| `es` | **Don Quijote de la Mancha** | Miguel de Cervantes | `tests/corpus/es/don-quijote.epub` | Public Domain / CC0 |
| `es` | **Rimas y Leyendas** | Gustavo Adolfo Bécquer | `tests/corpus/es/rimas.epub` | Public Domain / CC0 |
| `es` | **La vida es sueño** | Pedro Calderón de la Barca | `tests/corpus/es/la-vida-es-sueno.epub` | Public Domain / CC0 |
| `et` | **Kalevipoeg (Esimene lugu)** | Friedrich Reinhold Kreutzwald | `tests/corpus/et/kalevipoeg.epub` | Public Domain / CC0 |
| `et` | **Tõde ja õigus** | A. H. Tammsaare | `tests/corpus/et/tode-ja-oigus.epub` | Public Domain / CC0 |
| `et` | **Kevade** | Oskar Luts | `tests/corpus/et/kevade.epub` | Public Domain / CC0 |
| `eu` | **Linguae Vasconum Primitiae** | Bernat Etxepare | `tests/corpus/eu/linguae-vasconum-primitiae.epub` | Public Domain / CC0 |
| `eu` | **Gero** | Pedro Agerre 'Axular' | `tests/corpus/eu/gero.epub` | Public Domain / CC0 |
| `eu` | **Peru Abarka** | Juan Antonio Mogel | `tests/corpus/eu/peru-abarka.epub` | Public Domain / CC0 |
| `fi` | **Seitsemän veljestä** | Aleksis Kivi | `tests/corpus/fi/seitseman-veljesta.epub` | Public Domain / CC0 |
| `fi` | **Kalevala (Ensimmäinen runo)** | Elias Lönnrot | `tests/corpus/fi/kalevala.epub` | Public Domain / CC0 |
| `fi` | **Rautatie** | Juhani Aho | `tests/corpus/fi/rautatie.epub` | Public Domain / CC0 |
| `fil` | **Florante at Laura** | Francisco Balagtas | `tests/corpus/fil/florante-at-laura.epub` | Public Domain / CC0 |
| `fil` | **Noli Me Tángere** | José Rizal | `tests/corpus/fil/noli-me-tangere.epub` | Public Domain / CC0 |
| `fil` | **El Filibusterismo** | José Rizal | `tests/corpus/fil/el-filibusterismo.epub` | Public Domain / CC0 |
| `fr` | **Le Tour du monde en 80 jours** | Jules Verne | `tests/corpus/fr/le-tour-du-monde-en-80-jours.epub` | Public Domain / CC0 |
| `fr` | **Les Fleurs du mal** | Charles Baudelaire | `tests/corpus/fr/les-fleurs-du-mal.epub` | Public Domain / CC0 |
| `fr` | **Candide ou l'Optimisme** | Voltaire | `tests/corpus/fr/candide.epub` | Public Domain / CC0 |
| `ga` | **Táin Bó Cúailnge** | Traidisiúnta | `tests/corpus/ga/tain-bo-cuailnge.epub` | Public Domain / CC0 |
| `ga` | **Séadna** | Peadar Ua Laoghaire | `tests/corpus/ga/seadna.epub` | Public Domain / CC0 |
| `ga` | **Deoraíocht** | Pádraic Ó Conaire | `tests/corpus/ga/deoraiocht.epub` | Public Domain / CC0 |
| `gl` | **Cantares gallegos** | Rosalía de Castro | `tests/corpus/gl/cantares-gallegos.epub` | Public Domain / CC0 |
| `gl` | **Queixumes dos pinos** | Eduardo Pondal | `tests/corpus/gl/queixumes-dos-pinos.epub` | Public Domain / CC0 |
| `gl` | **Aires da miña terra** | Manuel Curros Enríquez | `tests/corpus/gl/aires-da-mina-terra.epub` | Public Domain / CC0 |
| `hr` | **Zlatarovo zlato** | August Šenoa | `tests/corpus/hr/zlatarovo-zlato.epub` | Public Domain / CC0 |
| `hr` | **Priče iz davnine** | Ivana Brlić-Mažuranić | `tests/corpus/hr/price-iz-davnine.epub` | Public Domain / CC0 |
| `hr` | **U registraturi** | Ante Kovačić | `tests/corpus/hr/u-registraturi.epub` | Public Domain / CC0 |
| `hu` | **János vitéz** | Sándor Petőfi | `tests/corpus/hu/janos-vitez.epub` | Public Domain / CC0 |
| `hu` | **Toldi** | János Arany | `tests/corpus/hu/toldi.epub` | Public Domain / CC0 |
| `hu` | **Az ember tragédiája** | Imre Madách | `tests/corpus/hu/az-ember-tragediaja.epub` | Public Domain / CC0 |
| `hy` | **Գիքորը** | Հովհաննես Թումանյան | `tests/corpus/hy/gikor.epub` | Public Domain / CC0 |
| `hy` | **Խենթը** | Րաֆֆի | `tests/corpus/hy/khent.epub` | Public Domain / CC0 |
| `hy` | **Հացին երգը** | Դանիել Վարուժան | `tests/corpus/hy/the-song-of-the-bread.epub` | Public Domain / CC0 |
| `id` | **Sitti Nurbaya** | Marah Rusli | `tests/corpus/id/sitti-nurbaya.epub` | Public Domain / CC0 |
| `id` | **Salah Asuhan** | Abdul Muis | `tests/corpus/id/salah-asuhan.epub` | Public Domain / CC0 |
| `id` | **Aku dan Deru Campur Debu** | Chairil Anwar | `tests/corpus/id/aku-dan-puisi.epub` | Public Domain / CC0 |
| `is` | **Njáls saga (Kafli 1)** | Sagnaritari | `tests/corpus/is/njals-saga.epub` | Public Domain / CC0 |
| `is` | **Völuspá (Eddukvæði)** | Sæmundur fróði | `tests/corpus/is/voluspa.epub` | Public Domain / CC0 |
| `is` | **Gunnlaugs saga ormstungu** | Sagnaritari | `tests/corpus/is/gunnlaugs-saga.epub` | Public Domain / CC0 |
| `it` | **Divina Commedia (Inferno: Canto I)** | Dante Alighieri | `tests/corpus/it/divina-commedia.epub` | Public Domain / CC0 |
| `it` | **Decameron (Giornata Prima)** | Giovanni Boccaccio | `tests/corpus/it/decameron.epub` | Public Domain / CC0 |
| `it` | **I promessi sposi** | Alessandro Manzoni | `tests/corpus/it/i-promessi-sposi.epub` | Public Domain / CC0 |
| `ka` | **ვეფხისტყაოსანი** | შოთა რუსთაველი | `tests/corpus/ka/knight-in-the-panthers-skin.epub` | Public Domain / CC0 |
| `ka` | **მგზავრის წერილები** | ილია ჭავჭავაძე | `tests/corpus/ka/letters-of-a-traveler.epub` | Public Domain / CC0 |
| `ka` | **ბაში-აჩუკი** | აკაკი წერეთელი | `tests/corpus/ka/bashi-achuki.epub` | Public Domain / CC0 |
| `lt` | **Metai (Pavasario linksmybės)** | Kristijonas Donelaitis | `tests/corpus/lt/metai.epub` | Public Domain / CC0 |
| `lt` | **Pavasario balsai** | Maironis | `tests/corpus/lt/pavasario-balsai.epub` | Public Domain / CC0 |
| `lt` | **Anykščių šilelis** | Antanas Baranauskas | `tests/corpus/lt/anyksciu-silelis.epub` | Public Domain / CC0 |
| `lv` | **Uguns un nakts** | Rainis | `tests/corpus/lv/uguns-un-nakts.epub` | Public Domain / CC0 |
| `lv` | **Sarkanās puķes** | Aspazija | `tests/corpus/lv/sarkanas-pukes.epub` | Public Domain / CC0 |
| `lv` | **Skroderdienas Silmačos** | Rūdolfs Blaumanis | `tests/corpus/lv/skroderdienas.epub` | Public Domain / CC0 |
| `mk` | **Т'га за југ** | Константин Миладинов | `tests/corpus/mk/tga-za-jug.epub` | Public Domain / CC0 |
| `mk` | **Бели мугри** | Кочо Рацин | `tests/corpus/mk/beli-mugri.epub` | Public Domain / CC0 |
| `mk` | **Сердарот** | Григор Прличев | `tests/corpus/mk/serdarot.epub` | Public Domain / CC0 |
| `ms` | **Hikayat Hang Tuah** | Tradisional | `tests/corpus/ms/hikayat-hang-tuah.epub` | Public Domain / CC0 |
| `ms` | **Hikayat Abdullah** | Abdullah bin Abdul Kadir | `tests/corpus/ms/hikayat-abdullah.epub` | Public Domain / CC0 |
| `ms` | **Sejarah Melayu (Sulalatus Salatin)** | Tun Sri Lanang | `tests/corpus/ms/sejarah-melayu.epub` | Public Domain / CC0 |
| `mt` | **Il-Jien u Lil Hinn Minnu** | Dun Karm Psaila | `tests/corpus/mt/il-jien-u-lil-hinn-minnu.epub` | Public Domain / CC0 |
| `mt` | **Ktieb il-Kliem Malti** | Mikiel Anton Vassalli | `tests/corpus/mt/ktieb-il-kliem-malti.epub` | Public Domain / CC0 |
| `mt` | **Nazju Ellul** | Guze Muscat Azzopardi | `tests/corpus/mt/nazju-ellul.epub` | Public Domain / CC0 |
| `nb` | **Et dukkehjem** | Henrik Ibsen | `tests/corpus/nb/et-dukkehjem.epub` | Public Domain / CC0 |
| `nb` | **Sult** | Knut Hamsun | `tests/corpus/nb/sult.epub` | Public Domain / CC0 |
| `nb` | **Synnøve Solbakken** | Bjørnstjerne Bjørnson | `tests/corpus/nb/synnove-solbakken.epub` | Public Domain / CC0 |
| `nl` | **Max Havelaar** | Multatuli | `tests/corpus/nl/max-havelaar.epub` | Public Domain / CC0 |
| `nl` | **Gijsbrecht van Aemstel** | Joost van den Vondel | `tests/corpus/nl/gijsbrecht-van-aemstel.epub` | Public Domain / CC0 |
| `nl` | **Eline Vere** | Louis Couperus | `tests/corpus/nl/eline-vere.epub` | Public Domain / CC0 |
| `pl` | **Pan Tadeusz (Księga I)** | Adam Mickiewicz | `tests/corpus/pl/pan-tadeusz.epub` | Public Domain / CC0 |
| `pl` | **Quo Vadis (Rozdział I)** | Henryk Sienkiewicz | `tests/corpus/pl/quo-vadis.epub` | Public Domain / CC0 |
| `pl` | **Lalka (Rozdział I)** | Bolesław Prus | `tests/corpus/pl/lalka.epub` | Public Domain / CC0 |
| `pt` | **Dom Casmurro** | Machado de Assis | `tests/corpus/pt/dom-casmurro.epub` | Public Domain / CC0 |
| `pt` | **Os Lusíadas** | Luís de Camões | `tests/corpus/pt/os-lusiadas.epub` | Public Domain / CC0 |
| `pt` | **Mensagem** | Fernando Pessoa | `tests/corpus/pt/mensagem.epub` | Public Domain / CC0 |
| `ro` | **Luceafărul** | Mihai Eminescu | `tests/corpus/ro/luceafarul.epub` | Public Domain / CC0 |
| `ro` | **O scrisoare pierdută** | Ion Luca Caragiale | `tests/corpus/ro/o-scrisoare-pierduta.epub` | Public Domain / CC0 |
| `ro` | **Amintiri din copilărie** | Ion Creangă | `tests/corpus/ro/amintiri-din-copilarie.epub` | Public Domain / CC0 |
| `ru` | **Евгений Онегин (Глава первая)** | Александр Пушкин | `tests/corpus/ru/eugene-onegin.epub` | Public Domain / CC0 |
| `ru` | **Война и мир (Том 1)** | Лев Толстой | `tests/corpus/ru/war-and-peace.epub` | Public Domain / CC0 |
| `ru` | **Шинель** | Николай Гоголь | `tests/corpus/ru/the-overcoat.epub` | Public Domain / CC0 |
| `sk` | **Krvavé sonety** | Pavol Országh Hviezdoslav | `tests/corpus/sk/krwave-sonety.epub` | Public Domain / CC0 |
| `sk` | **Zakliata panna vo Váhu** | Janko Kráľ | `tests/corpus/sk/zakliata-panna.epub` | Public Domain / CC0 |
| `sk` | **Rysavá jalovica** | Martin Kukučín | `tests/corpus/sk/rysava-jalovica.epub` | Public Domain / CC0 |
| `sl` | **Poezije (Zdravljica)** | France Prešeren | `tests/corpus/sl/poezije.epub` | Public Domain / CC0 |
| `sl` | **Hlapci** | Ivan Cankar | `tests/corpus/sl/hlapci.epub` | Public Domain / CC0 |
| `sl` | **Pod svobodnim soncem** | Fran Saleški Finžgar | `tests/corpus/sl/pod-svobodnim-soncem.epub` | Public Domain / CC0 |
| `sq` | **Bagëti e Bujqësi** | Naim Frashëri | `tests/corpus/sq/bageti-e-bujqesi.epub` | Public Domain / CC0 |
| `sq` | **Lahuta e Malcís** | Gjergj Fishta | `tests/corpus/sq/lahuta-e-malcis.epub` | Public Domain / CC0 |
| `sq` | **Vargjet e Lira** | Migjeni | `tests/corpus/sq/vargjet-e-lira.epub` | Public Domain / CC0 |
| `sr` | **Горски вијенац** | Петар II Петровић-Његош | `tests/corpus/sr/gorski-vijenac.epub` | Public Domain / CC0 |
| `sr` | **Српске народне пјесме** | Вук Стефановић Караџић | `tests/corpus/sr/srpske-narodne-pjesme.epub` | Public Domain / CC0 |
| `sr` | **Нечиста крв** | Борисав Станковић | `tests/corpus/sr/necista-krv.epub` | Public Domain / CC0 |
| `sv` | **Röda rummet** | August Strindberg | `tests/corpus/sv/roda-rummet.epub` | Public Domain / CC0 |
| `sv` | **Nils Holgerssons underbara resa** | Selma Lagerlöf | `tests/corpus/sv/nils-holgersson.epub` | Public Domain / CC0 |
| `sv` | **Fredmans epistlar** | Carl Michael Bellman | `tests/corpus/sv/fredmans-epistlar.epub` | Public Domain / CC0 |
| `sw` | **Hadithi za Esopo** | Tafsiri ya Kiswahili | `tests/corpus/sw/hadithi-za-esopo.epub` | Public Domain / CC0 |
| `sw` | **Utenzi wa Fumo Liyongo** | Asili ya pwani ya Waswahili | `tests/corpus/sw/utenzi-wa-fumo-liyongo.epub` | Public Domain / CC0 |
| `sw` | **Utenzi wa Al-Inkishafi** | Sayyid Abdallah | `tests/corpus/sw/utenzi-wa-al-inkishafi.epub` | Public Domain / CC0 |
| `tr` | **Kaşağı** | Ömer Seyfettin | `tests/corpus/tr/kasagi.epub` | Public Domain / CC0 |
| `tr` | **Vatan yahut Silistre** | Namık Kemal | `tests/corpus/tr/vatan-yahut-silistre.epub` | Public Domain / CC0 |
| `tr` | **Rübab-ı Şikeste** | Tevfik Fikret | `tests/corpus/tr/rubab-i-sikeste.epub` | Public Domain / CC0 |
| `uk` | **Катерина та Кобзар** | Тарас Шевченко | `tests/corpus/uk/kateryna.epub` | Public Domain / CC0 |
| `uk` | **Захар Беркут** | Іван Франко | `tests/corpus/uk/zahar-berkut.epub` | Public Domain / CC0 |
| `uk` | **Лісова пісня** | Леся Українка | `tests/corpus/uk/lisova-pisnya.epub` | Public Domain / CC0 |
| `vi` | **Đoạn Trường Tân Thanh (Truyện Kiều)** | Nguyễn Du | `tests/corpus/vi/truyen-kieu.epub` | Public Domain / CC0 |
| `vi` | **Chinh Phụ Ngâm Khúc** | Đoàn Thị Điểm | `tests/corpus/vi/chinh-phu-ngam.epub` | Public Domain / CC0 |
| `vi` | **Lục Vân Tiên** | Nguyễn Đình Chiểu | `tests/corpus/vi/luc-van-tien.epub` | Public Domain / CC0 |
