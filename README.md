# IQClock

Alternativa minima a HP Click per la DesignJet T2600 PostScript (e in generale per i
DesignJet con interprete PostScript/PDF). Trascini i file, scegli le opzioni, premi
**Stampa**: il file viene mandato così com'è alla porta 9100 con un'intestazione PJL.
Il RIP lo fa la stampante, quindi non serve il motore di HP Click.

Progetto indipendente, non affiliato né approvato da HP. "HP" e "DesignJet" sono marchi
dei rispettivi proprietari e qui compaiono solo per indicare la compatibilità. Il software
è fornito senza alcuna garanzia.

![IQClock con una tavola A1 in anteprima e lo stato della stampante](docs/screenshot.png)

## Uso

- **Download**: [ultima release](https://github.com/CopisteriaTurri/IQClock/releases/latest)
  (`iqclock-win-x64.exe`, `iqclock-linux-x64`). pdfium è già dentro l'eseguibile: al primo
  avvio viene estratto in `%LOCALAPPDATA%\iqclock` (`~/.cache/iqclock` su Linux).
- **Interfaccia**: `iqclock.exe` (oppure trascina i file sull'eseguibile).
  Una `pdfium.dll` messa nella stessa cartella ha la precedenza su quella inclusa.
- **Riga di comando** (su Windows l'output è visibile solo dalla build di debug):
  ```
  iqclock stampa tavola.pdf --copie 2 --rotolo 1 --grigi
  iqclock stampa tavola.pdf --prn prova.prn     # scrive il job su file senza stampare
  iqclock stampa logo.png --allinea centro       # centrato sul rotolo (vedi sotto)
  iqclock stampa tavola.pdf --scala A3           # adattata ad A3, proporzioni intatte
  iqclock stampa tavola.pdf --scala 50%          # metà misura
  iqclock stampa tavola.pdf --scala 500x700      # 500 × 700 mm, proporzioni intatte
  iqclock stampa tavola.pdf --scala 500x700!     # 500 × 700 mm, deformando
  iqclock stampa logo.png --cornice              # con la cornice di taglio attorno
  iqclock stampa a.pdf b.pdf --nesting           # più pezzi sullo stesso foglio
  iqclock stampa a4.pdf --rotolo foglio          # su foglio singolo (ingresso manuale)
  iqclock stato                                  # stato, inchiostri, carta
  iqclock snmp 1.3.6.1.2.1.43                    # diagnostica SNMP
  ```

Le impostazioni (IP, porta, larghezza rotolo, margine, soglia dei DPI, distanza e
spessore della cornice, nesting) stanno in `%APPDATA%\iqclock\config.txt`. Di default:
`192.168.10.72:9100`, rotolo 36", margine 5 mm, avviso sotto 200 dpi, cornice 3 mm
di distanza e 0,25 mm di spessore, nesting spento con i pezzi ruotati e 5 mm di
distanza, finestra 1200 × 1000 px. La finestra si apre
abbastanza alta da mostrare tutte le sezioni del pannello; con
`finestra_larghezza_px` e `finestra_altezza_px` si cambia (800–4000 × 500–4000,
fuori da lì vale il default).

Per i PDF la lista mostra quante pagine ci sono per formato (es. `A4: 9  |  A3: 2  |
320 × 450 mm: 1`): i formati ISO A per nome, gli altri con le misure al mm, senza
distinguere verticale e orizzontale. Vicino a **Stampa** c'è il totale dei PDF in coda,
copie comprese.

## Allineamento sul rotolo

Un contenuto più stretto del rotolo può uscire a **sinistra** (default), al **centro** o
a **destra**. Con "Sinistra" il file parte com'è e decide la stampante. Con "Centro" e
"Destra" IQClock manda una pagina già larga quanto il rotolo meno il margine per lato (mai
quanto il rotolo intero: provato il 30/10/2026, la T2600 la mette per il lungo e tira fuori
un foglio di 91 × 93 cm), con il contenuto spostato,
senza comandi PJL proprietari:

- **PDF**: si allarga il MediaBox di ogni pagina attorno al contenuto, che non viene
  toccato: resta vettoriale e le annotazioni restano al loro posto.
- **JPEG, TIFF, PNG**: riscritti in TIFF con una banda bianca fino alla larghezza del
  rotolo, agli stessi DPI del file (dei TIFF multipagina parte solo la prima pagina).
- **PostScript, HP-GL/2**: partono come sono, il controllo si disattiva (da riga di comando
  `--scala` lo segnala con un avviso).

Una pagina così larga la stampante non la ruota più: la rotazione di 90° che
farebbe per risparmiare carta la decide IQClock prima di allargare, con la stessa regola.
Il **margine** (bordo non stampabile per lato) è configurabile, minimo 3 mm;
se non entra nella larghezza utile la pagina parte com'è. L'anteprima mostra il file
impaginato, cioè quello che parte.
Provato sulla T2600 il 30/10/2026 con margine 5 mm (pagina da 904 mm su rotolo da 914):
un PNG 100 × 60 mm centrato e un PDF A5 verticale centrato (ruotato dall'app) escono su
fogli corti, dritti e con la cornice intera.

La **larghezza del rotolo** è quella rilevata dalla stampante via SNMP; se non arriva si
usa quella scelta a mano e, prima di stampare, IQClock chiede conferma. Da riga di comando
in quel caso serve `--larghezza-rotolo MM`.

## Nesting

Con **Nesting** (sezione NESTING, spento di default) IQClock mette più file sullo stesso
foglio invece di stampare una pagina per volta. Vale per PDF, JPEG, TIFF e PNG;
PostScript e HP-GL/2 partono da soli. Si scelgono lo spazio tra i pezzi (default 5 mm,
`nesting_distanza_mm` nella configurazione) e **Ruota i pezzi** (acceso: il lato più
corto va in altezza, così il rotolo consuma meno). Il foglio è largo quanto la parte
stampabile del rotolo, come con l'allineamento centro; con il nesting l'allineamento
non si applica.

Ogni foglio è un PDF composto da IQClock e parte come **un job** (`Nesting (N file)`,
`COPIES=1`: le copie sono pezzi). I documenti che non entrano nel rotolo in nessun
verso, o che il nesting non sa leggere (PDF cifrato, TIFF multipagina), partono uno per
uno come oggi con le loro copie. L'anteprima mostra il layout di tutta la coda e quanti
metri di carta servono rispetto alla stampa senza nesting.

Le copie sono **per pezzo**: si scelgono nella sezione NESTING (una riga per file, accanto
a Ruota e Distanza) o in COPIE del file selezionato; l'anteprima le conta nei metri di
carta e segna ogni pezzo con la sua copia (`2/3`). Cliccando un pezzo nell'anteprima si
seleziona il suo file.

- **PDF**: ogni pagina diventa un Form XObject (vettoriale, risorse comprese);
  `/Rotate` viene applicato e le annotazioni si perdono.
- **JPEG**: Image XObject con `/Filter /DCTDecode`, i byte del file così come sono:
  nessuna ricompressione.
- **TIFF, PNG**: decodificati ed entrati come RGB 8 bit compresso Flate.
- La scala e la cornice scelte per il documento si applicano prima: ogni pezzo arriva
  già scalato e incorniciato.
- Un foglio non supera 5000 mm di altezza: oltre si apre un altro foglio (molte
  implementazioni PDF rifiutano pagine più alte di 14400 pt; non è verificato se la
  T2600 ne accetta di più).

Da riga di comando: `iqclock stampa a.pdf b.pdf --nesting`, con `--distanza MM` e
`--senza-rotazione`; la larghezza del rotolo si legge dalla stampante o si dà con
`--larghezza-rotolo`. Con `--prn` viene scritto solo il primo foglio.

## Foglio singolo

Con **Foglio singolo** (sezione CARTA) il job non va sul rotolo: la stampante prende un
foglio dall'ingresso manuale. IQClock mantiene la scala scelta, quindi allineamento, nesting e
conferma della larghezza del rotolo non si applicano. Il formato del foglio si sceglie in
CARTA (A4–A0, verticale o orizzontale, oppure una misura a mano) o resta **Dalla
stampante**: sulla T2600 l'ingresso manuale dichiara le misure del foglio caricato (un A4
verticale in carta patinata pesante: 210 × 297 mm, letto il 06/11/2026). L'anteprima
disegna i fogli al posto del rotolo. **Il foglio deve essere più grande della pagina**: la
stampante si prende 22 mm sul lato d'entrata (il margine che HP dichiara per i fogli,
3 × 22 × 3 × 3 mm) e 5 mm per lato, così per un A4 chiede un foglio di 220 × 319 mm — il
06/11/2026, con un A4 caricato, ha chiesto quello invece di stampare. L'anteprima dice
allora la misura minima da caricare; oltre a quella la pagina esce ridotta o tagliata.
Una pagina per foglio, un PDF di tre pagine consuma tre fogli.

L'opzione **Adatta all'area stampabile**, disattivata di default, riduce in proporzione
le pagine troppo grandi dopo la scala scelta, senza ingrandire quelle piccole. Su un
foglio A4 l'area utile è 200 × 275 mm: una pagina A4 viene ridotta al 92,6% circa.
L'anteprima mostra la percentuale di adattamento di ciascuna pagina rispetto alla scala
scelta; il calcolo riserva anche lo spazio dell'eventuale cornice. Disattivando l'opzione
si torna alla scala scelta e all'avviso sulla misura minima del foglio. Vale per PDF,
JPEG, PNG e TIFF a pagina singola; sui TIFF multipagina l'invio viene rifiutato con un
messaggio esplicito. PostScript e HP-GL/2 restano invariati.

Dopo l'invio, per due minuti lo stato si rilegge ogni 5 s e in STAMPANTE compare la riga
dell'ingresso manuale («In attesa del foglio…», o «Foglio caricato»). Se il foglio è
caricato ma è più piccolo di quello che serve alla pagina, la riga dice la misura minima
da mettere: sulla T2600 è successo con un A4 per una pagina A4. Mentre aspetta il foglio
la stampante resta «pronta con avvisi» via SNMP e l'ingresso manuale risulta «vuoto / da
caricare» (letto il 06/11/2026), come a stampante ferma: la riga dice che l'ingresso non
è pronto, non che un job è in coda. Un job vero, mandato il 06/11/2026, si è visto passare
da «pronta» a «sta stampando» e tornare «pronta» con la rilettura ogni 5 s.

Da riga di comando `--rotolo foglio`. Il valore PJL `MEDIASOURCE` del foglio
(`MANUALFEED`) **non è documentato da HP**: il 06/11/2026 il job con quel valore è andato
all'ingresso manuale. Una pagina A4 ha chiesto un foglio di 220 × 319 mm; una successiva
prova da 200 × 275 mm su foglio A4 ha completato il ciclo SNMP «pronta → sta stampando →
pronta», consumando il foglio manuale. La verifica visiva del contenuto stampato resta
da confermare. Se un altro modello richiedesse un altro valore si cambia solo
`MEDIASOURCE_FOGLIO` in `pjl.rs`. Anche la rotazione di una pagina sul foglio non è verificata.

## Ridimensionamento

Ogni documento può partire **originale** (default), adattato a un **formato** ISO A0–A4,
a una **percentuale** (1–1000%) o a una **misura in mm** (anch'essa tra 1% e 1000% della
misura originale: da riga di comando oltre il limite c'è un errore, nella GUI il campo si ferma). Con la percentuale e la misura
le proporzioni sono bloccate di default (la pagina ci sta dentro senza deformarsi);
spuntando via il lock si possono scalare X e Y separatamente, deformando. La scala vale
solo per il documento selezionato, come le copie.

- **PDF**: la scala è vettoriale, niente rasterizzazione. Il contenuto di ogni pagina
  finisce in un Form XObject con la matrice di scala (così anche gradienti e motivi
  seguono la scala) e la pagina riceve un nuovo MediaBox/CropBox; le annotazioni seguono
  la stessa matrice. Se la pagina ha un CropBox, la scala parte da quello (i segni di
  taglio fuori dal CropBox restano fuori). Con pagine di formati diversi la scala si
  applica pagina per pagina (es. "tutto in A3"). Le pagine senza box o con `/Rotate` non
  multiplo di 90 restano come sono. Un PDF cifrato non si può scalare.
- **JPEG, TIFF, PNG**: i pixel non vengono ricampionati, cambiano solo i DPI dichiarati
  (`dpi' = dpi / fattore`). La T2600 rispetta i DPI, quindi un'immagine al 200% esce
  grande il doppio con gli stessi pixel. Con la sola scala JPEG e TIFF partono **nel loro
  formato**, uguali all'originale tranne i campi della risoluzione: un TIFF CMYK, in
  grigi, a 16 bit o con profilo ICC (e un JPEG CMYK) non passa dal decodificatore e non
  perde né colori né profondità. Il PNG invece viene sempre convertito in TIFF (la
  stampante non lo legge) e, se c'è anche l'allineamento sul rotolo, JPEG e TIFF passano
  dalla conversione in TIFF RGB 8 bit per ricomporre la pagina.
- **PostScript, HP-GL/2**: partono come sono, il controllo si disattiva.

La GUI mostra sotto la scala le misure finali della prima pagina (es. `Esce: 420 × 594
mm (A2)`); l'anteprima e gli avvisi sul rotolo usano le stesse misure scalate. In
miniatura la didascalia aggiunge `→ A3` o `→ 50 %` quando la scala non è l'originale.

## Cornice di taglio

Con **Cornice di taglio** (sezione FINITURA, vale per tutti i documenti) IQClock
aggiunge una linea continua nera **fuori** dal contenuto: il disegno resta della
sua misura e il foglio cresce di `distanza + spessore` per lato, così il bordo
esterno della linea cade sul bordo del foglio. Distanza (default 3 mm) e spessore
(0,25 mm) si scelgono accanto al toggle. Un A4 con cornice 3 + 0,25 esce
216,5 × 303,5 mm.

La linea fa parte del pezzo: l'allineamento sul rotolo la conta nelle misure (la
pagina si allarga solo per il resto) e un futuro nesting la lascerà attorno a ogni
pezzo. La taglierina della stampante taglia comunque a fine pagina.

- **PDF**: un rettangolo vettoriale in più (`re S`); il contenuto non viene toccato.
- **JPEG, TIFF, PNG**: il file viene ricomposto in TIFF RGB, con la linea disegnata
  mentre si scrive (un JPEG o TIFF CMYK o a 16 bit passa dal decodificatore).
- **PostScript, HP-GL/2**: partono come sono.

Da riga di comando `--cornice` la attiva con distanza e spessore della
configurazione.

## Risoluzione effettiva (DPI)

In miniatura, accanto ai DPI del file, compare la risoluzione con cui il documento
esce davvero: i pixel rapportati alla misura finale, cioè dopo la scala. Una riga
`212 dpi` vuol dire che va bene; `140 dpi — sotto 200` (in arancione) che il
risultato è sotto la soglia, e l'anteprima aggiunge `Attenzione: risoluzione 140
dpi, sotto la soglia di 200`. La stampa non viene mai bloccata: l'avviso serve a
decidere se ridurre la scala o accettare un disegno più morbido.

- **Immagini**: i DPI dichiarati dal file divisi per i due fattori di scala (che
  differiscono solo senza il blocco delle proporzioni); si mostra il minore. Se i
  DPI del file sono presunti la riga lo dice: `≈ 300 dpi (DPI del file presunti)`.
- **PDF**: si misurano le immagini raster incorporate (pixel e riquadro occupato
  sulla pagina, in punti), sull'originale e divise per la scala. Contano solo le
  immagini che escono con entrambi i lati di almeno 10 mm: loghi e timbri si
  ignorano. Le pagine senza immagini raster sono indicate come `vettoriale`.

La soglia è modificabile in **Avanzate** (50–600 dpi) e si salva come `soglia_dpi`
nel file di configurazione; con la finestra impostazioni (#18) si sposterà lì.

## Lingua

IQClock segue la lingua del sistema e usa l'inglese se il locale non è
riconosciuto. In **Avanzate → Lingua** puoi scegliere Italiano, English o
Lingua di sistema. La scelta vale subito nell'interfaccia e viene usata anche
dalla riga di comando al prossimo avvio. I pulsanti e le altre voci dei dialoghi
nativi dei file seguono la lingua del desktop.

### Aggiungere una lingua

1. Copia [il catalogo inglese](src/testi/en.rs) in `src/testi/` con il codice
   della lingua. Traduci le etichette e i messaggi, adattando le funzioni che
   formattano parametri e plurali.
2. In [`src/testi.rs`](src/testi.rs) registra il modulo e aggiungi la lingua a
   `Lingua` e a `TUTTE`. Aggiorna `testi`, `nome`, `codice` e `da_locale`.
3. Esegui `cargo fmt --check` e `cargo test`. Ogni catalogo deve inizializzare
   tutti i campi di `Testi`, altrimenti la compilazione fallisce. Verifica
   nell'interfaccia che i font coprano i caratteri del nuovo catalogo.

## Cosa viene mandato alla stampante

```
<ESC>%-12345X@PJL JOB NAME="tavola.pdf"
@PJL SET COPIES=2
@PJL SET MEDIASOURCE=ROLL1        (solo se scelto; per il foglio MANUALFEED)
@PJL SET RENDERMODE=COLOR|GRAYSCALE
@PJL SET CUTTER=ON|OFF            (solo se scelto)
@PJL ENTER LANGUAGE=PDF           (POSTSCRIPT, HPGL2; omesso per TIFF/JPEG/PNG)
...file...
<ESC>%-12345X@PJL EOJ NAME="tavola.pdf"
<ESC>%-12345X
```

| Comando | Fonte | Verificato sulla T2600 |
|---|---|---|
| UEL, JOB/EOJ, ENTER LANGUAGE, COPIES, RENDERMODE | HP PJL Technical Reference Manual (2003) | no |
| MEDIASOURCE=ROLL1/ROLL2/AUTO | tabella PJL dei DesignJet XL 3600 | no |
| MEDIASOURCE per il foglio singolo (`MANUALFEED`) | scelto per tentativi, non documentato da HP | che il job va all'ingresso manuale (06/11/2026) |
| CUTTER=ON/OFF | driver CUPS per DesignJet, non documentato da HP | no |
| `@PJL INFO STATUS` | manuale PJL | **non supportato**: risponde `"?"` |

I PNG vengono convertiti prima dell'invio: la stampante non li legge dal canale raw,
quindi il file viene riscritto in TIFF RGB 8 bit (LZW con predittore), appiattendo la
trasparenza sul bianco della carta e mantenendo i DPI del chunk `pHYs` (300 se
assenti). Il TIFF vive in un file temporaneo, cancellato quando il job è finito.

Con la sola scala anche JPEG e TIFF partono com'erano, con i soli campi della
risoluzione corretti in una copia temporanea: il resto del file è identico byte per
byte. Nei JPEG si riscrive sempre il JFIF (densità intere, quindi con DPI non interi
l'errore è sotto 0,5 dpi) e anche l'EXIF, che è esatto; se manca sia il JFIF sia la
risoluzione nell'EXIF si aggiunge un segmento JFIF dopo l'intestazione. Nei TIFF senza
`XResolution`/`YResolution` si aggiunge in fondo al file un IFD0 nuovo con le stesse
voci più le due mancanti (se il file era BigTIFF o rovinato si torna a decode e TIFF
RGB, come prima). TIFF multipagina: viene corretta solo la prima pagina, non
verificato sulla T2600.

Prima di fidarsi delle opzioni, conviene stampare una volta da HP Click o dal driver
Windows "su file" e confrontare l'intestazione PJL che usano.

## Stato della stampante (SNMP v1, community `public`)

Verificato sulla T2600 il 23/10/2026:

| Dato | OID |
|---|---|
| Modello | `1.3.6.1.2.1.25.3.2.1.3.1` (hrDeviceDescr) |
| Stato stampante (3 pronta, 4 stampa, 5 riscaldamento) | `1.3.6.1.2.1.25.3.5.1.1.1` |
| Stato dispositivo (2 ok, 3 avvisi, 5 errore) | `1.3.6.1.2.1.25.3.2.1.5.1` |
| Nomi cartucce | `1.3.6.1.2.1.43.11.1.1.6.1.N` |
| % inchiostro (MIB privata HP) | `1.3.6.1.4.1.11.2.3.9.4.2.1.4.1.5.4.N.1.0` |
| Ingressi carta / stato | `1.3.6.1.2.1.43.8.2.1.13.1.N` / `….11.1.N` |
| Nome supporto letto | `1.3.6.1.4.1.11.2.3.9.4.2.1.4.1.3.3.N.4.0` → "Plain Paper" (riga 1 = rotolo) |
| Larghezza rotolo | `1.3.6.1.4.1.11.2.3.9.4.2.1.4.1.3.3.N.10.0` in decipoint (1/720″): 25920 = 914,4 mm |
| Carta residua sul rotolo | `1.3.6.1.4.1.11.2.3.9.4.2.1.4.1.3.3.N.11.0`, stessa unità (1971554 = 69,6 m) |

Il `prtMarkerSuppliesLevel` standard non è implementato dalla stampante.

La tabella carta standard espone solo nomi e stati: le dimensioni stanno nella
MIB privata HP (passerella PML), verificata il 28/10/2026 contro l'EWS
(`DevMgmt/MediaHandlingDyn.xml`: Roll1 914.400000 mm, restano 69552.065476 mm).
La larghezza mostrata in GUI (`Rotolo rilevato`) e da `iqclock stato` è quella
della riga HP di un ingresso chiamato `ROLL` ed è pronta; se manca (walk vuoti o
valori ≤ 0) si usa il fallback manuale e l'anteprima va su quello. Il foglio
caricato nell'ingresso manuale non conta come rotolo: la sua riga riporta le
misure del foglio, non quelle del rotolo. Le stringhe PML hanno due byte
binari di testa che vengono scartati in lettura. Con un foglio nell'ingresso
manuale le stesse colonne 10 e 11 riportano le sue misure: un A4 caricato dà
5952 × 8418 decipoint = 210 × 297 mm (letto il 06/11/2026), e la GUI le usa per
il formato del foglio singolo.

## Limiti del prototipo

- L'anteprima mostra le prime 4 pagine (PDF con pdfium, JPEG, TIFF e PNG); PostScript
  e HP-GL/2 restano senza anteprima.
- Il nesting compone un PDF per foglio, ma le annotazioni delle pagine PDF non passano
  nel Form XObject: si perdono. Il ridimensionamento è quello descritto sopra (la scala
  non ricampiona le immagini).
- Con l'allineamento a sinistra la rotazione di 90° la decide la stampante (impostazione
  del pannello): la T2600 ruota il foglio quando così entra nel rotolo o consuma meno
  carta, e l'anteprima mostra già le pagine come usciranno. Il PJL non la controlla: provato il 29/10/2026,
  `@PJL SET AUTOROTATE=OFF` viene ignorato e `ON` non cambia niente.
- L'indicatore dei DPI legge le immagini raster di primo livello delle pagine di un
  PDF: quelle dentro un Form XObject (capita nelle esportazioni CAD) non si vedono e
  la pagina risulta `vettoriale`. Per i PDF con più di 200 pagine si misurano solo le
  prime 200, e l'anteprima lo scrive.
- Per le immagini si usano i DPI dichiarati dal file (EXIF/JFIF per JPEG, tag di
  risoluzione per TIFF, chunk `pHYs` per PNG); se mancano o non sono plausibili
  (0, 1, ecc.) si presumono 300 dpi. La lista indica i DPI usati e se sono presunti;
  l'anteprima e le misure in mm seguono quegli stessi DPI.
  Provato sulla T2600 il 29/10/2026: rispetta i DPI del JPEG (solo JFIF o solo EXIF,
  a 72 dpi), del TIFF e del PNG (150 dpi, `pHYs` portato nel TIFF convertito) e, se
  JFIF ed EXIF non coincidono, usa l'EXIF come l'anteprima.
- Nessun controllo che il job sia stato effettivamente stampato: "inviato" vuol dire
  che la stampante ha ricevuto tutti i byte.

## Compilare

```
./scarica-pdfium.sh                                    # pdfium in pdfium/ (non è in git)
cargo build --release --features pdfium-incluso       # Linux
cargo build --release --features pdfium-incluso --target x86_64-pc-windows-gnu   # Windows (serve mingw64-gcc)
cargo test
```

Le icone in `assets/` si rigenerano con `python3 genera-icona.py` (serve Pillow) e sono
in git: `iqclock.png` è quella della finestra e della taskbar, `iqclock.ico` la incorpora
`build.rs` nell'exe Windows (con versione e descrizione del file).
Su Linux, al primo avvio, l'app scrive `~/.local/share/applications/iqclock.desktop` e
l'icona in `~/.local/share/icons/`: sotto Wayland è l'unico modo per avere l'icona nella
barra (altrimenti si vede quella generica), e IQClock compare anche nel menu applicazioni.
Nelle sessioni Wayland, se XWayland è disponibile, IQClock si apre tramite X11:
è il workaround per il drag & drop dei file, non supportato dal backend Wayland di
winit 0.30 (#57). Vale comunque venga avviata l'app (menu, terminale, file manager);
con `IQCLOCK_WAYLAND=1` resta su Wayland nativo.

pdfium viene da [bblanchon/pdfium-binaries](https://github.com/bblanchon/pdfium-binaries),
release `chromium/7881`: è la versione dell'API per cui è compilato `pdfium-render` 0.9
(feature `pdfium_latest`). Aggiornando il crate va aggiornata anche `VERSIONE` nello script.
Con la feature `pdfium-incluso` (quella delle release) la libreria finisce
nell'eseguibile, che pesa circa 7 MB in più; la licenza di pdfium va distribuita insieme
(`LICENSE-pdfium.txt` nella release). Senza la feature pdfium va messa accanto
all'eseguibile; in debug l'app la trova anche in `pdfium/<piattaforma>` del progetto.

## Licenza

GPL-3.0, vedi [LICENSE](LICENSE).
