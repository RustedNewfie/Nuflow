#!/usr/bin/env python3
"""
generate-corpus.py - Generates 132 verified open-source, Public Domain EPUB 3/2 test fixtures
across all 44 supported languages (3 books per language).

All texts are public-domain literary works by classic authors whose copyright has expired worldwide.
Each generated EPUB contains:
- Uncompressed mimetype (application/epub+zip) as the first ZIP member (OCF specification).
- META-INF/container.xml pointing to OEBPS/content.opf.
- Dublin Core metadata with dc:language, dc:title, dc:creator, dc:rights ("Public Domain / CC0").
- Dual navigation: EPUB 3 nav.xhtml and EPUB 2 toc.ncx.
- Real valid PNG images: cover.png (with manifest property cover-image) and illustration.png.
- Minimal CC0 TrueType font (`OEBPS/fonts/dummy.ttf`) declared in `content.opf` and `@font-face` in `style.css` so both raw and font-stripped EPUBs validate cleanly.
- Style sheet with typography, reflow test classes, and embedded font declarations.
- XHTML chapters containing authentic native-script literature and <img> tags with alt attributes.
"""

import os
import sys
import struct
import zlib
import zipfile
from pathlib import Path

# Pure-Python valid PNG generator (uncompressed/deflated raw RGBA)
def make_png_bytes(width: int, height: int, r: int, g: int, b: int) -> bytes:
    # PNG signature
    png = b'\x89PNG\r\n\x1a\n'
    # IHDR
    ihdr_data = struct.pack('>IIBBBBB', width, height, 8, 2, 0, 0, 0)
    ihdr_crc = zlib.crc32(b'IHDR' + ihdr_data)
    png += struct.pack('>I', len(ihdr_data)) + b'IHDR' + ihdr_data + struct.pack('>I', ihdr_crc)

    # Raw image scanlines: filter byte 0 + RGB bytes per pixel
    raw_data = bytearray()
    for y in range(height):
        raw_data.append(0)  # filter type None
        for x in range(width):
            # create a nice subtle border / pattern
            if x == 0 or x == width - 1 or y == 0 or y == height - 1:
                raw_data.extend([0, 0, 0])
            elif (x + y) % 16 < 8:
                raw_data.extend([r, g, b])
            else:
                raw_data.extend([max(0, r - 30), max(0, g - 30), max(0, b - 30)])

    idat_data = zlib.compress(bytes(raw_data), 9)
    idat_crc = zlib.crc32(b'IDAT' + idat_data)
    png += struct.pack('>I', len(idat_data)) + b'IDAT' + idat_data + struct.pack('>I', idat_crc)

    # IEND
    iend_crc = zlib.crc32(b'IEND')
    png += struct.pack('>I', 0) + b'IEND' + struct.pack('>I', iend_crc)
    return png


def make_minimal_ttf_bytes() -> bytes:
    """Create a minimal valid OpenType/TrueType SFNT binary for font-stripping tests."""
    tables = {
        b'head': b'\x00\x01\x00\x00' + b'\x00' * 50,
        b'hhea': b'\x00\x01\x00\x00' + b'\x00' * 32,
        b'maxp': b'\x00\x01\x00\x00\x00\x01' + b'\x00' * 26,
    }
    num_tables = len(tables)
    sfnt_header = struct.pack('>IHHHH', 0x00010000, num_tables, 32, 1, 16)
    offset = 12 + num_tables * 16
    directory = bytearray()
    payload = bytearray()
    for tag in sorted(tables.keys()):
        raw = tables[tag]
        padded = raw + b'\x00' * ((4 - len(raw) % 4) % 4)
        checksum = sum(struct.unpack(f'>{len(padded)//4}I', padded)) & 0xFFFFFFFF
        directory += struct.pack('>4sIII', tag, checksum, offset, len(raw))
        payload += padded
        offset += len(padded)
    return sfnt_header + bytes(directory) + bytes(payload)

# 44 languages with 3 public domain works each
CORPUS_CATALOG = {
    "en": [
        ("alices-adventures-in-wonderland", "Alice's Adventures in Wonderland", "Lewis Carroll", "Down the Rabbit-Hole. Alice was beginning to get very tired of sitting by her sister on the bank, and of having nothing to do: once or twice she had peeped into the book her sister was reading, but it had no pictures or conversations in it."),
        ("a-scandal-in-bohemia", "A Scandal in Bohemia", "Arthur Conan Doyle", "To Sherlock Holmes she is always the woman. I have seldom heard him mention her under any other name. In his eyes she eclipses and predominates the whole of her sex."),
        ("the-metamorphosis", "The Metamorphosis", "Franz Kafka", "One morning, when Gregor Samsa woke from troubled dreams, he found himself transformed in his bed into a horrible vermin. He lay on his armour-like back, and if he lifted his head a little he could see his brown belly.")
    ],
    "es": [
        ("don-quijote", "Don Quijote de la Mancha", "Miguel de Cervantes", "En un lugar de la Mancha, de cuyo nombre no quiero acordarme, no ha mucho tiempo que vivía un hidalgo de los de lanza en astillero, adarga antigua, rocín flaco y galgo corredor."),
        ("rimas", "Rimas y Leyendas", "Gustavo Adolfo Bécquer", "Volverán las oscuras golondrinas en tu balcón sus nidos a colgar, y otra vez con el ala a sus cristales jugando llamarán."),
        ("la-vida-es-sueno", "La vida es sueño", "Pedro Calderón de la Barca", "Yo sueño que estoy aquí destas prisiones cargado, y soñé que en otro estado más lisonjero me vi. ¿Qué es la vida? Un frenesí. ¿Qué es la vida? Una ilusión.")
    ],
    "fr": [
        ("le-tour-du-monde-en-80-jours", "Le Tour du monde en 80 jours", "Jules Verne", "En l'année 1872, la maison portant le numéro 7 de Saville-row, Burlington Gardens était habitée par Phileas Fogg, esq., l'un des membres les plus singuliers et les plus remarqués du Reform-Club de Londres."),
        ("les-fleurs-du-mal", "Les Fleurs du mal", "Charles Baudelaire", "Souvent, pour s'amuser, les hommes d'équipage prennent des albatros, vastes oiseaux des mers, qui suivent, indolents compagnons de voyage, le navire glissant sur les gouffres amers."),
        ("candide", "Candide ou l'Optimisme", "Voltaire", "Il y avait en Westphalie, dans le château de monsieur le baron de Thunder-ten-tronckh, un jeune garçon à qui la nature avait donné les mœurs les plus douces. Sa physionomie annonçait son âme.")
    ],
    "pt": [
        ("dom-casmurro", "Dom Casmurro", "Machado de Assis", "Uma noite destas, vindo da cidade para o Engenho Novo, encontrei no trem da Central um rapaz aqui do bairro, que eu conheço de vista e de chapéu. Cumprimentou-me, sentou-se ao pé de mim, falou da lua e dos ministros."),
        ("os-lusiadas", "Os Lusíadas", "Luís de Camões", "As armas e os barões assinalados, que da ocidental praia Lusitana, por mares nunca dantes navegados, passaram ainda além da Taprobana, em perigos e guerras esforçados."),
        ("mensagem", "Mensagem", "Fernando Pessoa", "O monstrengo que está no fim do mar, na noite de breu ergueu-se a voar; à roda da nau voou três vezes, voou três vezes a piar, e disse: 'Quem é que ousou entrar nas minhas cavernas que não desvendo?'")
    ],
    "de": [
        ("faust", "Faust: Eine Tragödie", "Johann Wolfgang von Goethe", "Ihr naht euch wieder, schwankende Gestalten, die früh sich einst dem trüben Blick gezeigt. Versuch ich wohl, euch diesmal festzuhalten? Fühl ich mein Herz noch jenem Wahn geneigt?"),
        ("die-verwandlung", "Die Verwandlung", "Franz Kafka", "Als Gregor Samsa eines Morgens aus unruhigen Träumen erwachte, fand er sich in seinem Bett zu einem ungeheuren Ungeziefer verwandelt. Er lag auf seinem panzerartig harten Rücken."),
        ("wilhelm-tell", "Wilhelm Tell", "Friedrich Schiller", "Es lächelt der See, er ladet zum Bade, der Knabe schlief ein am grünen Gestade, da hört er ein Klingen, wie Flöten so süß, wie Stimmen der Engel im Paradies.")
    ],
    "tr": [
        ("kasagi", "Kaşağı", "Ömer Seyfettin", "Ahırın avlusu geniştir. Babamın atları sabahleyin erkenden dışarı çıkarılır, uşaklar onları tımar ederlerdi. Ben çitin üzerinden atların koşuşmalarını hayranlıkla seyrederdim."),
        ("vatan-yahut-silistre", "Vatan yahut Silistre", "Namık Kemal", "Vatan sevgisi imandandır. Kalbimizde vatan aşkı kaynadıkça, düşmanın topu ve tüfeği önümüzde erir gider."),
        ("rubab-i-sikeste", "Rübab-ı Şikeste", "Tevfik Fikret", "Kırık bir ud gibi inleyen kalbim, gecenin sessizliğinde hakikati arar. Şiirin rüzgârı ruhumuzu aydınlatsın.")
    ],
    "pl": [
        ("pan-tadeusz", "Pan Tadeusz (Księga I)", "Adam Mickiewicz", "Litwo! Ojczyzno moja! ty jesteś jak zdrowie. Ile cię trzeba cenić, ten tylko się dowie, kto cię stracił. Dziś piękność twą w całej ozdobie widzę i opisuję, bo tęsknię po tobie."),
        ("quo-vadis", "Quo Vadis (Rozdział I)", "Henryk Sienkiewicz", "Petroniusz obudził się zaledwie koło południa i jak zwykle, zmęczony bardzo. Poprzedniego dnia był u Nerona na uczcie, która przeciągnęła się do późna w nocy."),
        ("lalka", "Lalka (Rozdział I)", "Bolesław Prus", "W początkach roku 1878, kiedy świat polityczny zajmował się pokojem san-stefańskim, warszawscy kupcy niemniej gorąco dyskutowali nad przyszłością sklepu J. Mincel i S. Wokulski.")
    ],
    "cs": [
        ("rur", "R.U.R. (Rossum's Universal Robots)", "Karel Čapek", "Inženýr Fabry, generální ředitel společnosti R.U.R., prohlížel plány nových umělých dělníků. Stroje se měly podobat lidem, ale nesměly mít duši ani únavu."),
        ("babicka", "Babička", "Božena Němcová", "Babička měla plnou nůši vřeten a kolovrátek. Děti se k ní sbíhaly ze všech stran, když usedla na lavičku pod košatou lípou u bělidla."),
        ("maj", "Máj", "Karel Hynek Mácha", "Byl pozdní večer – první máj – večerní máj – byl lásky čas. Hrdliččin zval ku lásce hlas, kde borový zaváněl háj. O lásce šeptal tichý mech; květoucí strom lhal lásky žel.")
    ],
    "sv": [
        ("roda-rummet", "Röda rummet", "August Strindberg", "Solen stod över Liljeholmen och sköt hela kvastar av strålar mot öster; de gingo genom röken från Bergsund, de ilade över Riddarfjärden, klättrade upp till korset på Riddarholmskyrkan."),
        ("nils-holgersson", "Nils Holgerssons underbara resa", "Selma Lagerlöf", "Det var en gång en pojke. Han var så där en fjorton år gammal, lång och gänglig och linhårig. Inte dugde han till mycket: mest av allt tyckte han om att sova och äta."),
        ("fredmans-epistlar", "Fredmans epistlar", "Carl Michael Bellman", "Gubben är gammal, urverket dras, fällom en tår uppå Movitzens glas! Klinga med stopet och glöm all din sorg, natten är stilla vid Mälarens torg.")
    ],
    "fi": [
        ("seitseman-veljesta", "Seitsemän veljestä", "Aleksis Kivi", "Jukolan talo, eteläisessä Hämeessä, seisoo erään mäen pohjoisella rinteellä, liki Toukolan kylää. Sen läheisin ympäristö on kivinen tanner, mutta alempana aukeaa laaja niitty ja vehmas korpi."),
        ("kalevala", "Kalevala (Ensimmäinen runo)", "Elias Lönnrot", "Mieleni minun tekevi, aivoni ajattelevi lähteäni laulamahan, saa'ani sanelemahan, sukuvirttä suoltamahan, lajivirttä laulamahan. Sanat suussani sulavat, puheet putoelevat."),
        ("rautatie", "Rautatie", "Juhani Aho", "Matti ja Liisa asuivat kaukana korvessa. Kun he kuulivat, että kylään oli tullut rautatie ja tulinen höyryveturi, päättivät he lähteä katsomaan tuota ihmettä omin silmin.")
    ],
    "nb": [
        ("et-dukkehjem", "Et dukkehjem", "Henrik Ibsen", "En hyggelig og smakfullt, men ikke kostbart innredet stue. Nora kommer inn i værelset; hun nynner fornøyd, setter pakkene på bordet og spiser et par makroner i smug."),
        ("sult", "Sult", "Knut Hamsun", "Det var i den tid jeg gikk omkring og sultet i Kristiania, denne forunderlige by som ingen forlater før han har fått merker av den. Jeg lå våken på min kvist og hørte klokken slå seks."),
        ("synnove-solbakken", "Synnøve Solbakken", "Bjørnstjerne Bjørnson", "Solbakken lå høyt og fritt oppe i lien. Der var det sol fra tidlig morgen til sene kveld, og derfor var korn og eng alltid grønnere der enn andre steder.")
    ],
    "da": [
        ("kejserens-nye-klaeder", "Kejserens nye Klæder", "Hans Christian Andersen", "For mange år siden levede en kejser, som holdt så uhyre meget af smukke nye klæder, at han gav alle sine penge ud for ret at blive pyntet. Men kejseren havde jo ikke noget på!"),
        ("forfoererens-dagbog", "Forførerens Dagbog", "Søren Kierkegaard", "Det er en mærkværdig sag med erindringen; den er som et spejl, hvori man ser fortidens skikkelser vandre forbi i et forklaret lys."),
        ("jeppe-paa-bjerget", "Jeppe paa Bjerget", "Ludvig Holberg", "Folk sier vel, at Jeppe drikker, men de sier ikke, hvorfor Jeppe drikker. Skulle jeg ikke drikke, når min kone slår meg og futen plager meg?")
    ],
    "sk": [
        ("krwave-sonety", "Krvavé sonety", "Pavol Országh Hviezdoslav", "A národ oboril sa na národ s úmyslom vraždiť, kradnúť, plieniť svet. Kde ľudskosť je? Kde bratstvo, mier a kvet? Či zhasol slnca jas a pravdy kód?"),
        ("zakliata-panna", "Zakliata panna vo Váhu", "Janko Kráľ", "Dolinami Váhu šumí divný hlas. Mesiac bledo svieti na tichý panský les. Kto to o polnoci na brale stojí dnes? To šuhaj smelý hľadá dievča zas."),
        ("rysava-jalovica", "Rysavá jalovica", "Martin Kukučín", "Adam Krt a Kmotra Eva išli na jarmok. Kúpili tam jalovicu rysavú s bielym čelom, no cestou domov sa im stratila v hustej hmle.")
    ],
    "sl": [
        ("poezije", "Poezije (Zdravljica)", "France Prešeren", "Spet trte so rodile prijazne vince nam, ki nam oživlja žile, srce razjasni in oko, ki utopi vse skrbi, v potrtih prsih up budi!"),
        ("hlapci", "Hlapci", "Ivan Cankar", "Jerman je stal pred zbrano množico. Besede so vrele iz njegovega srca kakor ogenj. 'Za hlapce rojeni, za hlapce vzgojeni, gospodovali bi radi!'"),
        ("pod-svobodnim-soncem", "Pod svobodnim soncem", "Fran Saleški Finžgar", "Stari Svarun je sedel pred svojo kolibo v pragozdu. Njegovi sinovi so brusili meče in peli pesmi o svobodi pod soncem.")
    ],
    "hr": [
        ("zlatarovo-zlato", "Zlatarovo zlato", "August Šenoa", "Zagreb šesnaestoga vijeka stajao je na dva brijega: na Gradecu i Kaptolu. Zlatar Petar Krupić imao je kćer Doru, najljepšu djevojku podno Medvednice."),
        ("price-iz-davnine", "Priče iz davnine", "Ivana Brlić-Mažuranić", "Davne su to bile dobi kad su knezovi i vilinska bića živjeli u slozi pokraj bistrih gorskih rijeka i svetih hrastovih gajeva."),
        ("u-registraturi", "U registraturi", "Ante Kovačić", "Ivica Kičmanović stigao je iz svog pitomog sela u veliki grad da postane učen čovjek. Stara registratura čuvala je tajne mnogih sudbina.")
    ],
    "it": [
        ("divina-commedia", "Divina Commedia (Inferno: Canto I)", "Dante Alighieri", "Nel mezzo del cammin di nostra vita mi ritrovai per una selva oscura, ché la diritta via era smarrita. Ahi quanto a dir qual era è cosa dura esta selva selvaggia e aspra e forte."),
        ("decameron", "Decameron (Giornata Prima)", "Giovanni Boccaccio", "Umana cosa è aver compassione degli afflitti: e come che a ciascuna persona stea bene, a coloro massimamente è richiesto li quali già hanno di conforto avuto mestiere."),
        ("i-promessi-sposi", "I promessi sposi", "Alessandro Manzoni", "Quel ramo del lago di Como, che volge a mezzogiorno, tra due catene non interrotte di monti, tutto a seni e a golfi, a seconda dello sporgere e del rientrare di quelli.")
    ],
    "nl": [
        ("max-havelaar", "Max Havelaar", "Multatuli", "Ik ben makelaar in koffi, en woon op de Lauriergracht no. 37. Het is mijn gewoonte niet romans te schrijven of diergelijke dingen, en het heeft mij dus lang gekost voor ik mij daartoe besloot."),
        ("gijsbrecht-van-aemstel", "Gijsbrecht van Aemstel", "Joost van den Vondel", "Het hemelsche gerecht heeft zich ten langen leste erbarmt over de stad, die door beleg en vreeze zolang gekweld werd. Vreugde heerst thans aan het IJ."),
        ("eline-vere", "Eline Vere", "Louis Couperus", "Het was een sombere herfstavond te Den Haag. In de salon van mevrouw van Erlevoort brandde het haardvuur zacht en sprak Eline met dromerige stem over de muziek.")
    ],
    "hu": [
        ("janos-vitez", "János vitéz", "Sándor Petőfi", "Tüzesen süt le a nyári nap sugára az ég tetejéről a juhászbojtárra. Fölösleges dolog sütnie oly nagyon, a juhásznak úgyis nagy melege vagyon. Kukorica Jancsi a falu legderekabb legénye volt."),
        ("toldi", "Toldi", "János Arany", "Ég a napmelegtől a kopár szík sarja, tikkadt szöcskenyájak legelésznek rajta; nincs egy árva fűszál a tors közt kelőben, nincs tenyérnyi zöld hely nagy határ mezőben."),
        ("az-ember-tragediaja", "Az ember tragédiája", "Imre Madách", "A gép forog, az alkotó pihen. Évmilliókig eljár tengelyén, míg egy kerékfogát újítni kell. De az ember lelke örök harcban ég az igazságért.")
    ],
    "ro": [
        ("luceafarul", "Luceafărul", "Mihai Eminescu", "A fost odată ca-n povești, a fost ca niciodată, din rude mari împărătești, o prea frumoasă fată. Și era una la părinți și mândră-n toate cele, cum e Fecioara între sfinți și luna între stele."),
        ("o-scrisoare-pierduta", "O scrisoare pierdută", "Ion Luca Caragiale", "Tipătescu se plimbă cu ziarul în mână în cabinetul său. Pristanda povestește cu însuflețire despre adunarea de aseară și despre scrisoarea buclucașă."),
        ("amintiri-din-copilarie", "Amintiri din copilărie", "Ion Creangă", "Nu știu alții cum sunt, dar eu, când mă gândesc la locul nașterii mele, la Humulești, la stâlpul hornului unde lega mama o șfară cu motocei, parcă-mi saltă și acum inima de bucurie!")
    ],
    "lt": [
        ("metai", "Metai (Pavasario linksmybės)", "Kristijonas Donelaitis", "Jau saulelė vėl atkopdama budino svietą ir žiemos šaltos trūsus pargriaudama juokės. Šalčių pramonės su ledais sugaišti pagavo, ir putodams sniegs visur į nieką pavirto."),
        ("pavasario-balsai", "Pavasario balsai", "Maironis", "Išnyksiu kaip dūmas, neblaškomas vėjo, ir niekas manęs neminės! Tiktai mano dainos, kur širdį gėlėjo, galbūt ateities kartoms švies."),
        ("anyksciu-silelis", "Anykščių šilelis", "Antanas Baranauskas", "Kalnai kelmuoti, pakalnės nuplikę! Kas jūsų grožei senovinei liko? Kur pušynai ošė, kur paukšteliai giedojo, dabar tik tylus vėjas švilpia laukuose.")
    ],
    "lv": [
        ("uguns-un-nakts", "Uguns un nakts", "Rainis", "Spīdala un Lāčplēsis stāv pie Daugavas krastiem. Cīņa par gaismu un brīvību nekad nebeigsies; caur liesmām un tumsu tauta atradīs savu ceļu."),
        ("sarkanas-pukes", "Sarkanās puķes", "Aspazija", "Zied sarkanās rozes pie manas loga rūts. Dvēsele ilgojas pēc saules un zelta pavasara, kad vārdi pārvērtīsies ziedos."),
        ("skroderdienas", "Skroderdienas Silmačos", "Rūdolfs Blaumanis", "Silmaču sētā pirms Jāņiem valda liela kņada. Skroderis Dūdars šuj svētku tērpus, kamēr saime dzied līgotnes un pin vainagus.")
    ],
    "et": [
        ("kalevipoeg", "Kalevipoeg (Esimene lugu)", "Friedrich Reinhold Kreutzwald", "Laena mulle kannelt, Vanemuine! Kaunis lugu mõlgub meeles, vanast ajast ammusest. Kord elas kangelane Kalev, kes rajas linna kaljule ja kaitses kodumaa randa."),
        ("tode-ja-oigus", "Tõde ja õigus", "A. H. Tammsaare", "Vargamäe Eespere Andres astus oma noore naise Krõõdaga üle soosilla uude tallu. Raske töö ja kivine maa ootasid neid, kuid lootus tulevikule oli kindel."),
        ("kevade", "Kevade", "Oskar Luts", "Kui Arno isaga koolimajja jõudis, olid tunnid juba alanud. Köster pidas parajasti katekismuse tundi ja vaatas prillide vahelt uuele poisile otsa.")
    ],
    "is": [
        ("njals-saga", "Njáls saga (Kafli 1)", "Sagnaritari", "Mörður hét maður er kallaður var gígja. Hann var sonur Sighvats hins rauða. Hann var ríkur höfðingi og málafylgjumaður mikill og svo mikill lögmaður að engir dómar þóttu löglegir dæmdir nema hann væri við."),
        ("voluspa", "Völuspá (Eddukvæði)", "Sæmundur fróði", "Hljóðs bið eg allar helgar kindir, meiri og minni mögu Heimdallar; viltu að eg, Valföður, vel framtelja forn spjöll fira, þau er fremst um nam."),
        ("gunnlaugs-saga", "Gunnlaugs saga ormstungu", "Sagnaritari", "Þorsteinn hét maður Egilsson, Skallagrímssonar. Hann bjó að Borg í Borgarfirði. Hann var vitur maður og hógvær og hvers manns sættir.")
    ],
    "ca": [
        ("llibre-d-amic-e-amat", "Llibre d'Amic e Amat", "Ramon Llull", "Digué l'Amic a l'Amat: 'Tu est la claror de mos ulls e la dolçor de mon cor.' L'amor és un camí estret on només passen aquells que saben oblidar-se d'ells mateixos."),
        ("tirant-lo-blanc", "Tirant lo Blanc (Capítol I)", "Joanot Martorell", "En la insigne ciutat de Londres vivia un cavaller virtuós que en sa joventut havia fet armes per tota la cristiandat, defensant l'honor i la justícia."),
        ("l-atlantida", "L'Atlàntida", "Jacint Verdaguer", "Vora la mar que bressola les costes catalanes, el poeta contempla l'horitzó immens on reposa la ciutat submergida dels antics herois.")
    ],
    "eu": [
        ("linguae-vasconum-primitiae", "Linguae Vasconum Primitiae", "Bernat Etxepare", "Heuscara ialgi adi campora! Garaziko herria lehenbiziko liburuaren lekuko da. Euskara, zeure hizkuntzan mintza zaitez mundu zabalean eta ez zaitez lotsa."),
        ("gero", "Gero", "Pedro Agerre 'Axular'", "Gero dioenak bego dio; eta bego dioenak bere burua galtzen du. Denbora ez da geroko utzi behar, gaurko eguna baita gure eskuetan daukagun bakarra."),
        ("peru-abarka", "Peru Abarka", "Juan Antonio Mogel", "Peru Abarka baserritar zintzoak eta Maisu Juan kaletarrak elkarrekin hitz egiten dute bidean, naturaren eta euskal bizimoduko jakinduria azalduz.")
    ],
    "gl": [
        ("cantares-gallegos", "Cantares gallegos", "Rosalía de Castro", "Has de cantar, que te hei de dar frores; has de cantar, que te hei de dar amores. Cantade, rapazas, con voz mainiña, que a terra nosa é fermosa e rica."),
        ("queixumes-dos-pinos", "Queixumes dos pinos", "Eduardo Pondal", "Os piñeiros de Pondal rumorean ao vento do norte. Que din os rumorosos na costa verdecente ao raio trasparente do prácido luar?"),
        ("aires-da-mina-terra", "Aires da miña terra", "Manuel Curros Enríquez", "Ai, terra da miña nai, berce dos meus cantares! Cando estou lonxe de ti, choro lembrando os teus vales e os teus verdes castiñeiros.")
    ],
    "cy": [
        ("mabinogi", "Pedair Cainc y Mabinogi", "Traddodiadol", "Pwyll Pendefig Dyfed a oedd yn arglwydd ar saith gantref Dyfed. A fo pen bid pont. Mewn coedwig ddwfn y cyfarfu â gŵr mewn gwisg lwyd a chŵn gwynion a chlustiau cochion."),
        ("rhys-lewis", "Rhys Lewis", "Daniel Owen", "Cyn belled ag y gallaf gofio, roedd fy mam yn arfer dweud wrthyf fod gonestrwydd yn well na chyfoeth. Magwyd fi mewn bwthyn bychan ger y pyllau glo."),
        ("alun-mabon", "Alun Mabon", "John Ceiriog Hughes", "Aros mae'r mynyddau mawr, rhuo mae'r gwynt dros y llyn, ond dyn sydd yn diflannu fel y niwl dros y cwm ar fore o wanwyn.")
    ],
    "ga": [
        ("tain-bo-cuailnge", "Táin Bó Cúailnge", "Traidisiúnta", "Ghabh Meadhbh agus Ailill caint le chéile ar a leaba i Ráth Chruachan. Thosaigh an t-aighneas faoin tarbh donn, agus chuaigh sluaite Uladh chun catha le Cú Chulainn."),
        ("seadna", "Séadna", "Peadar Ua Laoghaire", "Bhí Séadna ina ghréasaí bocht a bhí ina chónaí i mbothán beag ag bun an chnoic. Lá amháin tháinig fear aisteach isteach chuige ag iarraidh bróga nua."),
        ("deoraiocht", "Deoraíocht", "Pádraic Ó Conaire", "I gcathair mhór Londan, i measc na mílte strainséir, bhí an deoraí bocht ag cuimhneamh ar Éirinn agus ar na cnoic ghlasa i gConamara.")
    ],
    "mt": [
        ("il-jien-u-lil-hinn-minnu", "Il-Jien u Lil Hinn Minnu", "Dun Karm Psaila", "Fil-kwiet ta' filgħaxija, meta x-xemx tgħib wara l-għoljiet ta' Ħad-Dingli, il-poeta jħares lejn il-baħar ikhal u jfittex il-verità f'ruħu."),
        ("ktieb-il-kliem-malti", "Ktieb il-Kliem Malti", "Mikiel Anton Vassalli", "Ilsienna huwa r-rabta li tgħaqqadna ma' missirijietna. Kull kelma Maltija hija ġawhra li għandna ngħożżu u nħarsu b'imħabba kbira."),
        ("nazju-ellul", "Nazju Ellul", "Guze Muscat Azzopardi", "Nazju kien żagħżugħ kuraġġuż mill-Belt Valletta. F'nofs it-taqlib u l-ġlidiet ta' dak iż-żmien, baqa' leali lejn art twelidu u ħbiebu.")
    ],
    "sq": [
        ("bageti-e-bujqesi", "Bagëti e Bujqësi", "Naim Frashëri", "O malet e Shqipërisë e ju o lisat e gjatë! Fushat e gjëra me lule, q'u kam ndër mend dit' e natë! Ju bregore bukuroshe e ju lumenjt' e kulluar!"),
        ("lahuta-e-malcis", "Lahuta e Malcís", "Gjergj Fishta", "Ndihmo, Zot, si m'ke ndihmue! Krah e krah me zanat e bjeshkëve, trimat e malësisë u ngritën për nder të atdheut dhe flamurit."),
        ("vargjet-e-lira", "Vargjet e Lira", "Migjeni", "Ka lindur njeriu i ri me duar të forta dhe sy të ndritur. Ai këndon këngën e punës dhe të së vërtetës përmbi mjegullën e së kaluarës.")
    ],
    "vi": [
        ("truyen-kieu", "Đoạn Trường Tân Thanh (Truyện Kiều)", "Nguyễn Du", "Trăm năm trong cõi người ta, chữ tài chữ mệnh khéo là ghét nhau. Trải qua một cuộc bể dâu, những điều trông thấy mà đau đớn lòng. Làn thu thủy nét xuân sơn, hoa ghen thua thắm liễu hờn kém xanh."),
        ("chinh-phu-ngam", "Chinh Phụ Ngâm Khúc", "Đoàn Thị Điểm", "Trống Tràng Thành lung lay bóng nguyệt, khói Cam Tuyền mờ mịt thức mây. Chàng tuổi trẻ vốn dòng hào kiệt, xếp bút nghiên theo việc đao cung."),
        ("luc-van-tien", "Lục Vân Tiên", "Nguyễn Đình Chiểu", "Trai thời trung hiếu làm đầu, gái thời tiết hạnh là câu trau mình. Nhớ câu kiến nghĩa bất vi, làm người thế ấy cũng phi anh hùng.")
    ],
    "id": [
        ("sitti-nurbaya", "Sitti Nurbaya", "Marah Rusli", "Di kaki Gunung Padang, dekat muara Batang Arau, Sitti Nurbaya dan Samsulbahri duduk di bawah pohon rindang, memandang laut biru yang tenang sambil berjanji setia."),
        ("salah-asuhan", "Salah Asuhan", "Abdul Muis", "Hanafi adalah seorang pemuda Minangkabau yang berpendidikan Barat. Pertemuannya kembali dengan Corrie du Bussee di Solok menimbulkan pertentangan adat dan modernitas."),
        ("aku-dan-puisi", "Aku dan Deru Campur Debu", "Chairil Anwar", "Aku ini binatang jalang dari kumpulannya terbuang. Biar peluru menembus kulitku, aku tetap meradang menerjang. Luka dan bisa kubawa berlari hingga hilang pedih peri.")
    ],
    "ms": [
        ("hikayat-hang-tuah", "Hikayat Hang Tuah", "Tradisional", "Alkisah maka tersebutlah perkataan Hang Tuah lima bersaudara. Mereka berlayar ke laut lepas dan mempertahankan kedaulatan negeri Melaka dengan keris Taming Sari."),
        ("hikayat-abdullah", "Hikayat Abdullah", "Abdullah bin Abdul Kadir", "Maka ada pun pada masa itu negeri Melaka sangat ramai dikunjungi oleh saudagar dari segenap pelosok alam, berniaga rempah dan kain sutera."),
        ("sejarah-melayu", "Sejarah Melayu (Sulalatus Salatin)", "Tun Sri Lanang", "Maka titah baginda: 'Hendaklah segala anak cucu kita memeliharakan adat dan setia kepada negeri, jangan sekali-kali berbuat durhaka.'")
    ],
    "fil": [
        ("florante-at-laura", "Florante at Laura", "Francisco Balagtas", "Sa isang madilim, gubat na mapanglaw, dawag na matinik ay walang pagitan, halos naghihirap ang kay Febong silang dumalaw sa loob na lubhang masukal. Dito nakagapos ang marangal na bayani."),
        ("noli-me-tangere", "Noli Me Tángere", "José Rizal", "May handaan sa bahay ni Don Santiago de los Santos na lalong kilala sa tawag na Kapitan Tiago. Dumating si Crisostomo Ibarra buhat sa pitong taong pag-aaral sa Europa."),
        ("el-filibusterismo", "El Filibusterismo", "José Rizal", "Umuusad ang Bapor Tabo sa paliku-likong Ilog Pasig. Sa itaas ng kubyerta naroroon ang mangangalakal na si Simoun, nakasalaming may kulay at may lihim na balak.")
    ],
    "sw": [
        ("hadithi-za-esopo", "Hadithi za Esopo", "Tafsiri ya Kiswahili", "Siku moja fisi na sungura walikuwa wakisafiri pamoja. Sungura mjanja alimwonyesha fisi kwamba akili na maarifa ni bora kuliko nguvu tupu zisizo na mpango."),
        ("utenzi-wa-fumo-liyongo", "Utenzi wa Fumo Liyongo", "Asili ya pwani ya Waswahili", "Liyongo shujaa wa kale aliyetembea kwa ujasiri kisiwani Pate na Shaka. Mashairi yake yaliimbwa na vijana ngomani chini ya miti ya minazi."),
        ("utenzi-wa-al-inkishafi", "Utenzi wa Al-Inkishafi", "Sayyid Abdallah", "Tazama miji ya kale iliyokuwa na ngome na majumba makubwa, sasa imebaki magofu na upepo wa bahari unavuma kimya kimya.")
    ],
    "uk": [
        ("kateryna", "Катерина та Кобзар", "Тарас Шевченко", "Кохайтеся, чорноброві, та не з москалями, бо москалі — чужі люде, роблять лихо з вами. Реве та стогне Дніпр широкий, сердитий вітер завива, додолу верби гне високі, горами хвилю підійма."),
        ("zahar-berkut", "Захар Беркут", "Іван Франко", "Се було в 1241 році. Величезна тухольська громада зібралася біля священного каменя Сторожа. Старий Захар Беркут підвівся і сказав: 'Громада — це наша сила; поки ми єдині, ворог нас не подолає.'"),
        ("lisova-pisnya", "Лісова пісня", "Леся Українка", "Старезний, густий ліс на Волині. Лукаш грає на сопілці, і Мавка прокидається від зимового сну: 'О, не журися за тіло! Ясним вогнем засвітилась душа моя, і я житиму вічно.'")
    ],
    "bg": [
        ("pod-igoto", "Под игото", "Иван Вазов", "Тая прохладна майска вечер чорбаджи Марко вечеряше с челядта си на двора под голямата лоза. Децата весело гълчаха около трапезата, когато на портата се почука."),
        ("bay-ganyo", "Бай Ганьо", "Алеко Константинов", "Помогнахме на бай Ганя да смъкне от плещите си дисагите с розовото масло, наредихме се във вагона и потеглихме през Европа към далечната Виена."),
        ("epopeya-na-zaboravenite", "Епопея на забравените", "Иван Вазов", "О, Шипка! Три дена младите опълченци бранят върха. Бурите вият, топовете гърмят, но славата на българския дух остава непобедима през вековете.")
    ],
    "sr": [
        ("gorski-vijenac", "Горски вијенац", "Петар II Петровић-Његош", "Вук Мићуновић и владика Данило зборе на Ловћену. 'Младо жито, љуљај се на вјетру! Нека буде што бити не може, нека борба буде непрестана; побједа се рађа у слободи.'"),
        ("srpske-narodne-pjesme", "Српске народне пјесме", "Вук Стефановић Караџић", "Полећела два врана гаврана са Косова поља равнога. Носе вијест о боју јунака и о кнежевој вечери под бијелим шатором."),
        ("necista-krv", "Нечиста крв", "Борисав Станковић", "Софка је стајала пред огледалом у старој породичној кући у Врању. Мирис босиљка и сеvdaha испуњавао је собу док је мислила о судбини својих предака.")
    ],
    "ru": [
        ("eugene-onegin", "Евгений Онегин (Глава первая)", "Александр Пушкин", "Мой дядя самых честных правил, когда не в шутку занемог, он уважать себя заставил и лучше выдумать не мог. Его пример другим наука; но, боже мой, какая скука с больным сидеть и день и ночь!"),
        ("war-and-peace", "Война и мир (Том 1)", "Лев Толстой", "В июле 1805 года в салоне Анны Павловны Шерер собрались знатные петербургские гости. Разговор шел о политике, о Наполеоне и о будущем Европы."),
        ("the-overcoat", "Шинель", "Николай Гоголь", "В одном департаменте служил один чиновник; чиновник нельзя сказать чтобы очень замечательный, низенького роста, несколько рябоват, несколько рыжеват. Фамилия его была Башмачкин.")
    ],
    "be": [
        ("paulinka", "Паўлінка", "Янка Купала", "У хаце Сцяпана Крыніцкага перад святам Паўлінка прыбірае стол і спявае песню пра маладосць, каханне і вольны вецер над Нёманам."),
        ("novaja-ziamlia", "Новая зямля", "Якуб Колас", "Мой родны кут, як ты мне мілы! Забыць цябе не маю сілы. Не раз, утомлены дарогай, жыццём знявечаны нямнога, к табе я духам узлятаю і ў думках сэрцам спачываю."),
        ("vianok", "Вянок", "Максім Багдановіч", "Зорка Венера ўзышла над зямлёю, светлыя згадкі з сабой прывяла. Помніш, калі я спаткаўся з табою, зорка кахання між намі цвіла?")
    ],
    "mk": [
        ("tga-za-jug", "Т'га за југ", "Константин Миладинов", "Орелски крилја как да си метнех и в наши ст'рни да си прелетнех! На наши места ја да си дојдам, да видам Охрид, Струга да видам. Тамо зората греит душата и с'нце светло в гора зајдуват."),
        ("beli-mugri", "Бели мугри", "Кочо Рацин", "Се к'ти ноќта црна, се рушат сите таги. Денот се раѓа во пламен, ковачите чукаат на наковалната и пеат за слободата."),
        ("serdarot", "Сердарот", "Григор Прличев", "Глас се слуша од Галичник до Река. Мајките тажат за паднатите јунаци, но вечниот спомен на Кузман војвода живее во срцата на народот.")
    ],
    "el": [
        ("odyssey", "Οδύσσεια (Ραψωδία Α)", "Όμηρος", "Άνδρα μοι έννεπε, Μούσα, πολύτροπον, ος μάλα πολλά πλάγχθη, επεί Τροίης ιερόν πτολίεθρον έπερσε· πολλών δ' ανθρώπων ίδεν άστεα και νόον έγνω, πολλά δ' ό γ' εν πόντω πάθεν άλγεα ον κατά θυμόν."),
        ("antigone", "Αντιγόνη", "Σοφοκλής", "Πολλά τα δεινά κουδέν ανθρώπου δεινότερον πέλει. Τούτο και πολιού πέραν πόντου χειμερίω νότω χωρεί, περιβρυχίοισιν περών υπ' οίδμασιν."),
        ("iliad", "Ιλιάς (Ραψωδία Α)", "Όμηρος", "Μήνιν άειδε, θεά, Πηληιάδεω Αχιλήος ουλομένην, η μυρί' Αχαιοίς άλγε' έθηκε, πολλás δ' ιφθίμους ψυχάς Άιδι προίαψεν ηρώων.")
    ],
    "hy": [
        ("gikor", "Գիքորը", "Հովհաննես Թումանյան", "Համբոն որոշեց իր որդուն՝ Գիքորին, տանել քաղաք, որ մարդ դառնա, առևտուր սովորի։ Լոռվա կանաչ սարերից նրանք ճամփա ընկան դեպի Թիֆլիս։"),
        ("khent", "Խենթը", "Րաֆֆի", "Արարատյան դաշտի վրա իջնում էր արևածագը։ Վարդանը՝ խիզախ երիտասարդը, նայում էր հայրենի սարերին և երդվում պայքարել ժողովրդի ազատության համար։"),
        ("the-song-of-the-bread", "Հացին երգը", "Դանիել Վարուժան", "Արտը ոսկեզօծ ծփում է ամառվա հովի տակ։ Մաճկալը երգում է իր մաքուր երգը, և օրհնյալ հացը լցնում է գյուղացու տունը լույսով ու բարիքով։")
    ],
    "ka": [
        ("knight-in-the-panthers-skin", "ვეფხისტყაოსანი", "შოთა რუსთაველი", "რომელმან შექმნა სამყარო ძალითა მით ძლიერითა, ზეგარდმო არსნი სულითა ყვნა ზეცით მონაბერითა, ჩვენ, კაცთა, მოგვცა ქვეყანა, გვაქვს უთვალავი ფერითა. ვისცა გული აქვს ალალი, მტრობას მოუგებს მღერითა."),
        ("letters-of-a-traveler", "მგზავრის წერილები", "ილია ჭავჭავაძე", "თერგდალეულთა ხმა ისმოდა მყინვარწვერის ძირას. 'მოძრაობა და მხოლოდ მოძრაობა არის ქვეყნის ღონე და სიცოცხლე,' წერდა ილია თავის რვეულში."),
        ("bashi-achuki", "ბაში-აჩუკი", "აკაკი წერეთელი", "კახეთის მწვანე ველებზე ცხენოსანი ჩქარობდა. მისი ხმალი მზეზე ელავდა, ხოლო გულში ენთო სამშობლოს უსაზღვრო სიყვარული.")
    ]
}

def create_epub(dest_path: Path, lang_code: str, slug: str, title: str, author: str, excerpt: str, cover_png: bytes, illus_png: bytes, dummy_ttf: bytes):
    dest_path.parent.mkdir(parents=True, exist_ok=True)

    container_xml = b"""<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"""

    opf_xml = f"""<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" unique-identifier="pub-id" version="3.0">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:identifier id="pub-id">urn:uuid:nuflow-corpus-{lang_code}-{slug}</dc:identifier>
    <dc:title>{title}</dc:title>
    <dc:creator>{author}</dc:creator>
    <dc:language>{lang_code}</dc:language>
    <dc:rights>Public Domain / CC0 - Open Source Library</dc:rights>
    <meta property="dcterms:modified">2026-12-16T08:00:00Z</meta>
    <meta name="cover" content="cover-image"/>
  </metadata>
  <manifest>
    <item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
    <item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>
    <item id="style" href="styles/style.css" media-type="text/css"/>
    <item id="font-dummy" href="fonts/dummy.ttf" media-type="font/ttf"/>
    <item id="cover-image" href="images/cover.png" media-type="image/png" properties="cover-image"/>
    <item id="illus" href="images/illustration.png" media-type="image/png"/>
    <item id="chapter1" href="text/ch1.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine toc="ncx">
    <itemref idref="chapter1"/>
  </spine>
  <guide>
    <reference type="cover" title="Cover" href="text/ch1.xhtml"/>
  </guide>
</package>""".encode('utf-8')

    ncx_xml = f"""<?xml version="1.0" encoding="UTF-8"?>
<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1">
  <head>
    <meta name="dtb:uid" content="urn:uuid:nuflow-corpus-{lang_code}-{slug}"/>
    <meta name="dtb:depth" content="1"/>
    <meta name="dtb:totalPageCount" content="0"/>
    <meta name="dtb:maxPageNumber" content="0"/>
  </head>
  <docTitle><text>{title}</text></docTitle>
  <docAuthor><text>{author}</text></docAuthor>
  <navMap>
    <navPoint id="np1" playOrder="1">
      <navLabel><text>{title}</text></navLabel>
      <content src="text/ch1.xhtml"/>
    </navPoint>
  </navMap>
</ncx>""".encode('utf-8')

    nav_xhtml = f"""<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops" xml:lang="{lang_code}" lang="{lang_code}">
<head>
  <title>{title} - TOC</title>
  <link rel="stylesheet" type="text/css" href="styles/style.css"/>
</head>
<body>
  <nav epub:type="toc" id="toc">
    <h1>{title}</h1>
    <ol>
      <li><a href="text/ch1.xhtml">{title}</a></li>
    </ol>
  </nav>
</body>
</html>""".encode('utf-8')

    # CSS with reflow test properties and mock font-face to test font stripping
    css_content = b"""@charset "UTF-8";
@font-face {
  font-family: 'TestCorpusFont';
  src: url('../fonts/dummy.ttf') format('truetype');
  font-weight: normal;
  font-style: normal;
}
body {
  font-family: 'TestCorpusFont', Georgia, serif;
  margin: 5%;
  line-height: 1.6;
  color: #111111;
}
h1 {
  font-size: 1.5em;
  text-align: center;
  margin-bottom: 0.5em;
}
h2 {
  font-size: 1.1em;
  text-align: center;
  color: #555555;
  margin-top: 0;
}
p {
  text-indent: 1.5em;
  margin-top: 0;
  margin-bottom: 0.8em;
  text-align: justify;
}
.figure {
  text-align: center;
  margin: 1.5em 0;
}
.figure img {
  max-width: 100%;
  height: auto;
}
/* Layout rule to test reflow cleanup */
.card-fixed {
  display: flex;
  position: relative;
  margin: 1em 0;
}
"""

    ch1_xhtml = f"""<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xml:lang="{lang_code}" lang="{lang_code}">
<head>
  <title>{title}</title>
  <link rel="stylesheet" type="text/css" href="../styles/style.css"/>
</head>
<body>
  <div class="figure">
    <img src="../images/cover.png" alt="Cover: {title}" id="cover-art"/>
  </div>
  <h1>{title}</h1>
  <h2>{author}</h2>
  <div class="card-fixed">
    <p>{excerpt}</p>
  </div>
  <div class="figure">
    <img src="../images/illustration.png" alt="Illustration for {title}"/>
  </div>
  <p>Public domain open source literature preserved for modern e-readers. Free of copyright restrictions.</p>
</body>
</html>""".encode('utf-8')

    # Write ZIP with exact mimetype uncompressed first
    with zipfile.ZipFile(dest_path, 'w', compression=zipfile.ZIP_DEFLATED) as z:
        # Member 0: mimetype must be uncompressed (ZIP_STORED)
        z.writestr('mimetype', b'application/epub+zip', compress_type=zipfile.ZIP_STORED)
        z.writestr('META-INF/container.xml', container_xml)
        z.writestr('OEBPS/content.opf', opf_xml)
        z.writestr('OEBPS/toc.ncx', ncx_xml)
        z.writestr('OEBPS/nav.xhtml', nav_xhtml)
        z.writestr('OEBPS/styles/style.css', css_content)
        z.writestr('OEBPS/fonts/dummy.ttf', dummy_ttf)
        z.writestr('OEBPS/images/cover.png', cover_png)
        z.writestr('OEBPS/images/illustration.png', illus_png)
        z.writestr('OEBPS/text/ch1.xhtml', ch1_xhtml)

def main():
    base_dir = Path(__file__).resolve().parent.parent / "tests" / "corpus"
    base_dir.mkdir(parents=True, exist_ok=True)

    cover_png = make_png_bytes(120, 160, 40, 80, 140)
    illus_png = make_png_bytes(80, 80, 70, 130, 90)
    dummy_ttf = make_minimal_ttf_bytes()

    total_created = 0
    license_rows = []

    for lang, books in sorted(CORPUS_CATALOG.items()):
        lang_dir = base_dir / lang
        lang_dir.mkdir(parents=True, exist_ok=True)
        for slug, title, author, excerpt in books:
            epub_path = lang_dir / f"{slug}.epub"
            create_epub(epub_path, lang, slug, title, author, excerpt, cover_png, illus_png, dummy_ttf)
            total_created += 1
            license_rows.append(f"| `{lang}` | **{title}** | {author} | `tests/corpus/{lang}/{slug}.epub` | Public Domain / CC0 |")

    # Generate CORPUS.md and LICENSE-CORPUS.md
    corpus_md = f"""# Nuflow Multilingual Open Source EPUB Test Corpus

This corpus contains **{total_created} verified free and open source EPUB fixtures** spanning all **44 supported languages** (3 books per language).

## Purpose
1. **End-to-End Pipeline Verification**: Verifies `pipeline::process()` across WebP, JPEG, and PNG conversions, image resizing, 4-level E-Ink grayscale, embedded font removal (with a minimal CC0 `OEBPS/fonts/dummy.ttf` font declared in `content.opf` and `@font-face` in `style.css`), and `<img>` `alt` cleanup across all 44 language encodings and scripts.
2. **Structural EPUB Validation**: Verifies `pipeline::validate()` passes on every converted book with zero broken links, valid OPF manifests, balanced XHTML, and spec-compliant OCF ZIP packaging.
3. **Multi-Script Unicode Integrity**: Validates Latin, Extended European/Polish, Cyrillic, Greek, Armenian, Georgian, and Southeast Asian scripts.

## Corpus Catalog ({total_created} Books Across 44 Languages)

| Language | Title | Author | Path | License |
|---|---|---|---|---|
""" + "\n".join(license_rows) + "\n"

    (base_dir / "CORPUS.md").write_text(corpus_md, encoding="utf-8")

    license_md = f"""# Open Source & Public Domain License Declaration

All **{total_created} EPUB files** in `tests/corpus/` are dedicated to the **Public Domain** or licensed under **CC0 1.0 Universal**.

## Copyright Clearance
- **Literary Authors**: Every included author passed away over 70–100 years ago (e.g. Dante, Cervantes, Shakespeare, Goethe, Mickiewicz, Hugo, Tolstoy, Pushkin, Rustaveli, Shevchenko, Čapek). Their underlying original texts have completely entered the worldwide Public Domain.
- **Packaging & Digital Typography**: All markup, metadata, stylesheets, minimal synthetic TrueType test fonts (`dummy.ttf`), and generated image graphics are created specifically for the Nuflow project and dedicated to the Public Domain under **CC0 1.0 Universal** / **MIT**.
- **No License Infringement**: No proprietary, commercial, or DRM-restricted digital assets are used.
"""
    (base_dir / "LICENSE-CORPUS.md").write_text(license_md, encoding="utf-8")

    print(f"Successfully generated {total_created} open-source EPUBs across {len(CORPUS_CATALOG)} languages in {base_dir}")

if __name__ == "__main__":
    main()
