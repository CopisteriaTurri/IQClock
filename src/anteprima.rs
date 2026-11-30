//! Rendering delle anteprime (prime pagine dei PDF con pdfium, immagini con `image`)
//! su un thread dedicato: pdfium non è thread-safe, quindi una sola istanza lo usa.
//!
//! La libreria pdfium (`pdfium.dll` / `libpdfium.so`, build chromium/7881 di
//! bblanchon/pdfium-binaries) può stare accanto all'eseguibile; con la feature
//! `pdfium-incluso` (usata per le release) è dentro l'eseguibile e viene estratta
//! nella cache utente. Se manca, i PDF restano senza anteprima e il resto funziona.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::thread;

use eframe::egui::{ColorImage, Pos2, Rect};
use pdfium_render::prelude::*;

use crate::file;
use crate::impagina::{self, Impaginazione};
use crate::lavorazione::{self, Lavorazione};
use crate::pjl::Formato;
use crate::png;

/// Pagine renderizzate per documento (quante ne mostra l'anteprima sul rotolo).
pub const PAGINE_MAX: usize = 4;
/// Pagine di cui si misurano i DPI: un disegno di 200 pagine si scandisce in
/// fretta, oltre il valore arriverebbe troppo tardi per servire.
pub const PAGINE_DPI_MAX: usize = 200;
/// Lato minimo (mm) che un'immagine deve occupare sulla carta perché i suoi DPI
/// contino: sotto ci sono loghi, timbri e simboli, su cui un avviso sarebbe rumore.
const LATO_MIN_MM: f64 = 10.0;
/// Lato lungo massimo delle immagini di anteprima, in pixel.
const LATO_MAX: i32 = 1400;
/// Lato massimo di un dettaglio dello zoom, in pixel.
pub const LATO_DETTAGLIO_MAX: u32 = 4096;
/// Lato massimo dell'immagine da cui si ritagliano i dettagli di un file
/// raster: oltre, allo zoom massimo la differenza non si vede e la memoria sì.
const LATO_SORGENTE_DETTAGLIO: u32 = 10_000;

/// Una pagina renderizzata con le sue misure (le pagine di un PDF possono
/// avere formati diversi; per le immagini le misure si conoscono solo se
/// impaginate sul rotolo).
pub struct Pagina {
    pub immagine: ColorImage,
    pub mm: Option<(f64, f64)>,
    /// true se IQClock l'ha impaginata sul rotolo (pagina larga quanto la
    /// parte stampabile, che parte dal margine).
    pub impaginata: bool,
    /// true se IQClock ha ruotato la pagina di 90° per impaginarla.
    pub ruotata: bool,
    /// DPI effettivi più bassi delle immagini raster del documento (il minimo
    /// fra le pagine), alla scala scelta. `None` = nessuna immagine raster:
    /// pagina vettoriale, oppure DPI non misurati.
    pub dpi_min: Option<f64>,
    /// true se i DPI del file sono presunti (immagini senza DPI dichiarati).
    pub dpi_presunti: bool,
    /// true se i DPI sono misurati solo sulle prime [`PAGINE_DPI_MAX`] pagine.
    pub dpi_parziale: bool,
}

struct Richiesta {
    id: u64,
    percorso: PathBuf,
    formato: Formato,
    lavorazione: Lavorazione,
    impaginazione: Option<Impaginazione>,
}

/// Porzione di una pagina da disegnare con più pixel per lo zoom (#53).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Regione {
    pub pagina: usize,
    /// Rettangolo sulla pagina dritta (come la miniatura), da 0 a 1.
    pub uv: Rect,
    /// Pixel dell'immagine da produrre (larghezza, altezza).
    pub px: [u32; 2],
}

/// Dettaglio disegnato: la regione è quella vera, allineata ai pixel della
/// sorgente, e può differire di poco da quella chiesta.
pub struct Dettaglio {
    pub regione: Regione,
    pub immagine: ColorImage,
}

enum Lavoro {
    Pagine(Richiesta),
    Dettaglio(Richiesta, Regione),
}

/// Il documento composto per l'ultimo dettaglio chiesto: zoomando arrivano
/// molte richieste sullo stesso, e comporlo ogni volta sarebbe lento.
struct SorgenteDettaglio {
    id: u64,
    chiave: Chiave,
    contenuto: Contenuto,
}

enum Contenuto {
    /// Il PDF che parte (composto, o l'originale se non c'è niente da fare).
    Pdf(Vec<u8>),
    /// L'immagine composta come parte, in pixel non ancora deformati: la
    /// pagina impaginata si compone solo nella regione chiesta.
    Raster(Raster),
}

/// Cosa è stato chiesto: impaginazione e lavorazione. Torna con le pagine,
/// così chi le riceve scarta i risultati di una richiesta ormai superata.
pub type Chiave = (Option<Impaginazione>, Lavorazione);

pub type EsitoPagine = Result<Vec<Pagina>, String>;

pub struct Anteprime {
    richieste: Sender<Lavoro>,
}

impl Anteprime {
    /// Avvia il thread. `consegna` riceve l'id del documento, la chiave della
    /// richiesta e le pagine; `consegna_dettaglio` i dettagli dello zoom.
    /// Restituisce anche l'errore di caricamento di pdfium, se c'è stato.
    pub fn avvia(
        consegna: impl Fn(u64, Chiave, EsitoPagine) + Send + 'static,
        consegna_dettaglio: impl Fn(u64, Chiave, Dettaglio) + Send + 'static,
    ) -> (Self, Option<String>) {
        let (richieste, rx) = channel::<Lavoro>();
        let (esito_tx, esito_rx) = channel();
        thread::spawn(move || {
            let pdfium = carica_pdfium();
            let _ = esito_tx.send(pdfium.as_ref().err().cloned());
            let mut sorgente: Option<SorgenteDettaglio> = None;
            while let Ok(primo) = rx.recv() {
                // Cambiando allineamento o margine arrivano richieste a raffica:
                // per ogni documento conta solo l'ultima, e per ogni pagina
                // l'ultimo dettaglio.
                let mut ultime: Vec<Richiesta> = Vec::new();
                let mut dettagli: Vec<(Richiesta, Regione)> = Vec::new();
                for lavoro in std::iter::once(primo).chain(rx.try_iter()) {
                    match lavoro {
                        Lavoro::Pagine(r) => {
                            ultime.retain(|u| u.id != r.id);
                            ultime.push(r);
                        }
                        Lavoro::Dettaglio(r, g) => {
                            dettagli.retain(|(u, v)| u.id != r.id || v.pagina != g.pagina);
                            dettagli.push((r, g));
                        }
                    }
                }
                // Le pagine prima: senza miniatura il dettaglio non si mostra.
                for r in ultime {
                    consegna(
                        r.id,
                        (r.impaginazione, r.lavorazione),
                        pagine_per_richiesta(
                            &pdfium,
                            &r.percorso,
                            r.formato,
                            &r.lavorazione,
                            r.impaginazione.as_ref(),
                        ),
                    );
                }
                for (r, g) in dettagli {
                    if let Some(d) = dettaglio(&pdfium, &mut sorgente, &r, g) {
                        consegna_dettaglio(r.id, (r.impaginazione, r.lavorazione), d);
                    }
                }
            }
        });
        let errore = esito_rx
            .recv()
            .unwrap_or_else(|_| Some("thread anteprime terminato".into()));
        (Self { richieste }, errore)
    }

    /// L'anteprima passa da scala e impaginazione, cioè è il file che parte
    /// davvero.
    pub fn richiedi(
        &self,
        id: u64,
        percorso: PathBuf,
        formato: Formato,
        lavorazione: Lavorazione,
        impaginazione: Option<Impaginazione>,
    ) {
        let _ = self.richieste.send(Lavoro::Pagine(Richiesta {
            id,
            percorso,
            formato,
            lavorazione,
            impaginazione,
        }));
    }

    /// Dettaglio di una pagina per lo zoom, dallo stesso file composto
    /// dell'anteprima: quello che si vede ingrandito è quello che parte.
    pub fn dettaglio(
        &self,
        id: u64,
        percorso: PathBuf,
        formato: Formato,
        (impaginazione, lavorazione): Chiave,
        regione: Regione,
    ) {
        let _ = self.richieste.send(Lavoro::Dettaglio(
            Richiesta {
                id,
                percorso,
                formato,
                lavorazione,
                impaginazione,
            },
            regione,
        ));
    }
}

/// Disegna la regione chiesta, componendo il documento se non è già quello
/// in `sorgente`. `None` se il documento non si legge o non ha anteprima.
fn dettaglio(
    pdfium: &Result<Pdfium, String>,
    sorgente: &mut Option<SorgenteDettaglio>,
    r: &Richiesta,
    g: Regione,
) -> Option<Dettaglio> {
    let chiave = (r.impaginazione, r.lavorazione);
    if !sorgente
        .as_ref()
        .is_some_and(|s| s.id == r.id && s.chiave == chiave)
    {
        // Il vecchio si libera prima di comporre il nuovo: possono essere
        // centinaia di MB. Un errore non resta in memoria: alla prossima
        // regione si riprova a leggere il file.
        *sorgente = None;
        *sorgente = Some(SorgenteDettaglio {
            id: r.id,
            chiave,
            contenuto: contenuto_dettaglio(r)?,
        });
    }
    let g = Regione {
        uv: g
            .uv
            .intersect(Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0))),
        px: [
            g.px[0].clamp(1, LATO_DETTAGLIO_MAX),
            g.px[1].clamp(1, LATO_DETTAGLIO_MAX),
        ],
        ..g
    };
    if !g.uv.is_positive() {
        return None;
    }
    match &sorgente.as_ref()?.contenuto {
        Contenuto::Pdf(dati) => dettaglio_pdf(pdfium.as_ref().ok()?, dati, g),
        Contenuto::Raster(img) => (g.pagina == 0).then(|| dettaglio_raster(img, g)),
    }
}

fn contenuto_dettaglio(r: &Richiesta) -> Option<Contenuto> {
    let imp = r.impaginazione.as_ref();
    match r.formato {
        Formato::Pdf => {
            let dati = std::fs::read(&r.percorso).ok()?;
            if r.lavorazione.nulla() && imp.is_none() {
                return Some(Contenuto::Pdf(dati));
            }
            Some(Contenuto::Pdf(
                match lavorazione::componi_pdf(&dati, &r.lavorazione, imp).ok()? {
                    Some(c) => c.dati,
                    None => dati,
                },
            ))
        }
        Formato::Jpeg | Formato::Tiff | Formato::Png => {
            verifica_anteprima(r.formato, &r.percorso, &r.lavorazione, imp).ok()?;
            let originale = image::open(&r.percorso).ok()?;
            let risoluzione = file::risoluzione_immagine(&r.percorso, r.formato);
            let dimensioni = (originale.width(), originale.height());
            let ridotta = if dimensioni.0.max(dimensioni.1) > LATO_SORGENTE_DETTAGLIO {
                originale.thumbnail(LATO_SORGENTE_DETTAGLIO, LATO_SORGENTE_DETTAGLIO)
            } else {
                originale
            };
            let c = componi_immagine(
                ridotta,
                dimensioni,
                (risoluzione.x, risoluzione.y),
                &r.lavorazione,
                imp,
            );
            Some(Contenuto::Raster(c.img))
        }
        Formato::PostScript | Formato::Hpgl2 => None,
    }
}

/// Disegna solo la regione della pagina: la bitmap è grande quanto il
/// dettaglio e la pagina intera, a quella risoluzione, ci passa sotto spostata.
fn dettaglio_pdf(pdfium: &Pdfium, dati: &[u8], g: Regione) -> Option<Dettaglio> {
    let doc = pdfium.load_pdf_from_byte_slice(dati, None).ok()?;
    let pagina = doc.pages().get(g.pagina.try_into().ok()?).ok()?;
    let intera = (
        (g.px[0] as f32 / g.uv.width()).round(),
        (g.px[1] as f32 / g.uv.height()).round(),
    );
    if intera.0 > i32::MAX as f32 / 2.0 || intera.1 > i32::MAX as f32 / 2.0 {
        return None;
    }
    let origine = (
        (g.uv.min.x * intera.0).round(),
        (g.uv.min.y * intera.1).round(),
    );
    let mut bitmap =
        PdfBitmap::empty(g.px[0] as i32, g.px[1] as i32, PdfBitmapFormat::BGRA).ok()?;
    let config = PdfRenderConfig::new()
        .set_fixed_size(intera.0 as i32, intera.1 as i32)
        .set_origin(-(origine.0 as i32), -(origine.1 as i32));
    pagina
        .render_into_bitmap_with_config(&mut bitmap, &config)
        .ok()?;
    let rgba = bitmap.as_image().ok()?.to_rgba8();
    let uv = Rect::from_min_size(
        Pos2::new(origine.0 / intera.0, origine.1 / intera.1),
        eframe::egui::Vec2::new(g.px[0] as f32 / intera.0, g.px[1] as f32 / intera.1),
    );
    Some(Dettaglio {
        regione: Regione { uv, ..g },
        immagine: ColorImage::from_rgba_unmultiplied(
            [rgba.width() as usize, rgba.height() as usize],
            &rgba,
        ),
    })
}

/// Ritaglia la regione dai pixel composti, allargata ai pixel interi, e la
/// porta ai pixel chiesti (con le proporzioni della regione sulla pagina).
fn dettaglio_raster(img: &Raster, g: Regione) -> Dettaglio {
    let (l, a) = img.dimensioni();
    let (l, a) = (l as f32, a as f32);
    let x0 = (g.uv.min.x * l).floor().clamp(0.0, l - 1.0);
    let y0 = (g.uv.min.y * a).floor().clamp(0.0, a - 1.0);
    let x1 = (g.uv.max.x * l).ceil().clamp(x0 + 1.0, l);
    let y1 = (g.uv.max.y * a).ceil().clamp(y0 + 1.0, a);
    let (rl, ra) = ((x1 - x0) as u32, (y1 - y0) as u32);
    // Più pixel di quelli che ci sono non servono: si ingrandisce la texture.
    let px = [g.px[0].clamp(1, rl), g.px[1].clamp(1, ra)];
    let ridotto = img.ritaglio_ridotto(x0 as u32, y0 as u32, rl, ra, px[0], px[1]);
    let rgba = image::DynamicImage::ImageRgb8(ridotto).to_rgba8();
    Dettaglio {
        regione: Regione {
            uv: Rect::from_min_max(Pos2::new(x0 / l, y0 / a), Pos2::new(x1 / l, y1 / a)),
            px,
            ..g
        },
        immagine: ColorImage::from_rgba_unmultiplied(
            [rgba.width() as usize, rgba.height() as usize],
            &rgba,
        ),
    }
}

fn verifica_anteprima(
    formato: Formato,
    percorso: &Path,
    lav: &Lavorazione,
    imp: Option<&Impaginazione>,
) -> Result<(), String> {
    if formato != Formato::Tiff {
        return Ok(());
    }
    match lavorazione::rifiuto_anteprima_tiff(percorso, lav, imp) {
        Ok(None) => Ok(()),
        Ok(Some(motivo)) => Err(motivo.to_owned()),
        Err(errore) => Err(format!("Verifica del TIFF non riuscita: {errore:#}")),
    }
}

/// I PDF senza pdfium (o illeggibili) danno zero pagine senza bloccare il resto.
fn pagine_per_richiesta(
    pdfium: &Result<Pdfium, String>,
    percorso: &Path,
    formato: Formato,
    lav: &Lavorazione,
    imp: Option<&Impaginazione>,
) -> EsitoPagine {
    verifica_anteprima(formato, percorso, lav, imp)?;
    Ok(match formato {
        Formato::Pdf => match pdfium {
            Ok(p) => pagine_pdf(p, percorso, lav, imp).unwrap_or_default(),
            Err(_) => Vec::new(),
        },
        Formato::Jpeg | Formato::Tiff | Formato::Png => {
            immagine(percorso, formato, lav, imp).into_iter().collect()
        }
        Formato::PostScript | Formato::Hpgl2 => Vec::new(),
    })
}

/// Cerca pdfium accanto all'eseguibile, poi (in debug) in `pdfium/<piattaforma>`
/// del progetto, poi quello incluso nell'eseguibile, infine tra le librerie di sistema.
fn carica_pdfium() -> Result<Pdfium, String> {
    #[allow(unused_mut)]
    let mut cartelle = cartelle_pdfium();
    #[cfg(feature = "pdfium-incluso")]
    cartelle.push(estrai_pdfium().map_err(|e| format!("estrazione di pdfium non riuscita: {e}"))?);
    carica_pdfium_in(&cartelle, true)
}

/// pdfium per i test che devono guardare i pixel: `None` se la libreria non
/// c'è in locale; in CI la sua assenza fa fallire il test.
#[cfg(test)]
pub(crate) fn pdfium_per_test() -> Option<Pdfium> {
    match carica_pdfium() {
        Ok(p) => Some(p),
        Err(e) if std::env::var_os("CI").is_some() => panic!("pdfium non caricato in CI: {e}"),
        Err(e) => {
            eprintln!("pdfium assente ({e}): test saltato");
            None
        }
    }
}

fn cartelle_pdfium() -> Vec<PathBuf> {
    let mut cartelle: Vec<PathBuf> = Vec::new();
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(Path::to_path_buf))
    {
        cartelle.push(dir);
    }
    if cfg!(debug_assertions) {
        cartelle.push(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("pdfium")
                .join(PIATTAFORMA),
        );
    }
    cartelle
}

/// Variante testabile di [`carica_pdfium`]: cerca solo in `cartelle` e, se
/// `con_fallback_sistema` è falso, non prova le librerie di sistema (così il
/// caso "libpdfium mancante" è riproducibile anche dove pdfium è installato).
fn carica_pdfium_in(cartelle: &[PathBuf], con_fallback_sistema: bool) -> Result<Pdfium, String> {
    for dir in cartelle {
        let lib = Pdfium::pdfium_platform_library_name_at_path(dir);
        if lib.exists() {
            return match Pdfium::bind_to_library(&lib) {
                Ok(bindings) => Ok(Pdfium::new(bindings)),
                // pdfium-render consente un solo binding per processo: nei test in
                // parallelo (ma non nell'app, che lo carica una volta sola) la
                // libreria può essere già inizializzata. `Pdfium::default()` in quel
                // caso riusa i binding esistenti invece di riaprire la libreria.
                Err(PdfiumError::PdfiumLibraryBindingsAlreadyInitialized) => Ok(Pdfium::default()),
                Err(e) => Err(format!("{}: {e}", lib.display())),
            };
        }
    }
    if con_fallback_sistema {
        return match Pdfium::bind_to_system_library() {
            Ok(bindings) => Ok(Pdfium::new(bindings)),
            Err(PdfiumError::PdfiumLibraryBindingsAlreadyInitialized) => Ok(Pdfium::default()),
            Err(_) => Err(messaggio_pdfium_mancante()),
        };
    }
    Err(messaggio_pdfium_mancante())
}

fn messaggio_pdfium_mancante() -> String {
    format!(
        "{} non trovata accanto all'eseguibile: anteprima dei PDF non disponibile",
        Pdfium::pdfium_platform_library_name().to_string_lossy()
    )
}

const PIATTAFORMA: &str = if cfg!(windows) {
    "win-x64"
} else {
    "linux-x64"
};

#[cfg(all(feature = "pdfium-incluso", windows))]
const PDFIUM_INCLUSO: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/pdfium/win-x64/pdfium.dll"
));
#[cfg(all(feature = "pdfium-incluso", not(windows)))]
const PDFIUM_INCLUSO: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/pdfium/linux-x64/libpdfium.so"
));

/// Scrive la pdfium inclusa nella cache utente (`%LOCALAPPDATA%\iqclock` su Windows,
/// `~/.cache/iqclock` altrove), se non c'è già identica, e ne restituisce la cartella.
#[cfg(feature = "pdfium-incluso")]
fn estrai_pdfium() -> std::io::Result<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("XDG_CACHE_HOME")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        })
        .ok_or_else(|| std::io::Error::other("cartella di cache non trovata"))?;
    let dir = base.join("iqclock");
    let lib = Pdfium::pdfium_platform_library_name_at_path(&dir);
    if std::fs::read(&lib).ok().as_deref() != Some(PDFIUM_INCLUSO) {
        std::fs::create_dir_all(&dir)?;
        // Prima su un file a parte: due istanze avviate insieme non vedono mai
        // una libreria scritta a metà.
        let tmp = dir.join(format!("pdfium-{}.tmp", std::process::id()));
        std::fs::write(&tmp, PDFIUM_INCLUSO)?;
        std::fs::rename(&tmp, &lib).inspect_err(|_| {
            let _ = std::fs::remove_file(&tmp);
        })?;
    }
    Ok(dir)
}

fn pagine_pdf(
    pdfium: &Pdfium,
    percorso: &Path,
    lav: &Lavorazione,
    imp: Option<&Impaginazione>,
) -> Result<Vec<Pagina>, String> {
    // Lo stesso PDF (scalato e impaginato) che `stampante.rs` manderebbe. Se non
    // si riesce a comporlo (per esempio un PDF cifrato da scalare) niente
    // anteprima: mostrare l'originale farebbe credere che parta così.
    let composto = if lav.nulla() && imp.is_none() {
        None
    } else {
        let dati = std::fs::read(percorso).map_err(|e| e.to_string())?;
        lavorazione::componi_pdf(&dati, lav, imp).map_err(|e| format!("{e:#}"))?
    };
    let carica = |e: PdfiumError| e.to_string();
    // I DPI si misurano sul file originale: la pagina composta da scala e
    // allineamento tiene il contenuto in un Form XObject, e lì pdfium non vede
    // più le immagini. Sulle pagine originali il fattore di scala si applica
    // qui, così il valore è già quello che uscirà. Il documento originale si
    // chiude prima di aprire quello da disegnare: due PDF aperti insieme per
    // niente sono memoria sprecata.
    let dpi_originale = match &composto {
        Some(c) => {
            let originale = pdfium.load_pdf_from_file(percorso, None).map_err(carica)?;
            Some(dpi_documento(&originale, &c.fattori_scala))
        }
        None => None,
    };
    let (doc, posizioni) = match &composto {
        Some(c) => (
            pdfium
                .load_pdf_from_byte_slice(&c.dati, None)
                .map_err(carica)?,
            c.posizioni.as_slice(),
        ),
        None => (
            pdfium.load_pdf_from_file(percorso, None).map_err(carica)?,
            &[][..],
        ),
    };
    // Senza scala né allineamento il documento aperto è già l'originale.
    let (dpi_min, dpi_parziale) = dpi_originale.unwrap_or_else(|| dpi_documento(&doc, &[]));
    // Come scale_page_to_display_size, ma senza ruotare le pagine orizzontali:
    // l'anteprima deve mostrare la pagina com'è.
    let config = PdfRenderConfig::new()
        .set_target_width(LATO_MAX)
        .set_maximum_width(LATO_MAX)
        .set_maximum_height(LATO_MAX);
    let mut out = Vec::new();
    for (n, pagina) in doc.pages().iter().take(PAGINE_MAX).enumerate() {
        let rgba = pagina
            .render_with_config(&config)
            .map_err(carica)?
            .as_image()
            .map_err(carica)?
            .to_rgba8();
        let dim = [rgba.width() as usize, rgba.height() as usize];
        out.push(Pagina {
            immagine: ColorImage::from_rgba_unmultiplied(dim, &rgba),
            mm: Some((
                pagina.width().to_mm() as f64,
                pagina.height().to_mm() as f64,
            )),
            impaginata: posizioni.get(n).is_some_and(Option::is_some),
            ruotata: posizioni.get(n).copied().flatten().is_some_and(|p| p.ruota),
            dpi_min,
            dpi_presunti: false,
            dpi_parziale,
        });
    }
    Ok(out)
}

/// DPI effettivi più bassi (alla scala scelta) fra le immagini raster del PDF, e
/// se ci si è fermati a [`PAGINE_DPI_MAX`] pagine. `None` = nessuna immagine
/// abbastanza grande: pagina solo vettoriale.
fn dpi_documento(doc: &PdfDocument<'_>, fattori_scala: &[(f64, f64)]) -> (Option<f64>, bool) {
    let mut minimo: Option<f64> = None;
    for (n, pagina) in doc.pages().iter().enumerate() {
        if n >= PAGINE_DPI_MAX {
            return (minimo, true);
        }
        // Fattori effettivi nello spazio utente, già scambiati su /Rotate
        // 90/270 dalla composizione. Una pagina scartata resta a scala 1.
        let (sx, sy) = fattori_scala.get(n).copied().unwrap_or((1.0, 1.0));
        // FPDF_GetPageBoundingBox restituisce l'intersezione MediaBox/CropBox
        // nello spazio utente originale, come i bounds degli oggetti.
        let visibile = pagina.boundaries().bounding().ok().map(|b| b.bounds);
        for oggetto in pagina.objects().iter() {
            let PdfPageObject::Image(immagine) = oggetto else {
                continue;
            };
            let Ok(riquadro) = immagine.bounds() else {
                continue;
            };
            if visibile.is_some_and(|v| {
                riquadro.right() <= v.left()
                    || riquadro.left() >= v.right()
                    || riquadro.top() <= v.bottom()
                    || riquadro.bottom() >= v.top()
            }) {
                continue;
            }
            let (l, a) = (
                f64::from(riquadro.width().to_mm()),
                f64::from(riquadro.height().to_mm()),
            );
            // Conta la misura che l'immagine avrà sulla carta: un timbro di 8 mm
            // ingrandito al 200 % esce a 16 mm e i suoi DPI contano.
            if l * sx < LATO_MIN_MM || a * sy < LATO_MIN_MM {
                continue;
            }
            let (Ok(px), Ok(py)) = (immagine.width(), immagine.height()) else {
                continue;
            };
            if px <= 0 || py <= 0 {
                continue;
            }
            let Ok(matrice) = immagine.matrix() else {
                continue;
            };
            // La matrice porta il quadrato unitario dell'immagine sulla pagina.
            // Ogni asse pixel segue il proprio vettore, anche ruotato o inclinato;
            // la scala pagina agisce sulle componenti prima di misurare la lunghezza.
            let lato_x = (f64::from(matrice.a()) * sx).hypot(f64::from(matrice.b()) * sy);
            let lato_y = (f64::from(matrice.c()) * sx).hypot(f64::from(matrice.d()) * sy);
            if !(lato_x.is_finite() && lato_y.is_finite() && lato_x > 0.0 && lato_y > 0.0) {
                continue;
            }
            let dpi = file::dpi_effettivi(px as u32, lato_x * 25.4 / 72.0)
                .min(file::dpi_effettivi(py as u32, lato_y * 25.4 / 72.0));
            minimo = Some(minimo.map_or(dpi, |m: f64| m.min(dpi)));
        }
    }
    (minimo, false)
}

/// Anteprima di un'immagine. La scala cambia solo i DPI (i pixel restano) e,
/// se c'è, l'impaginazione passa dalla stessa `componi_raster` della stampa.
fn immagine(
    percorso: &Path,
    formato: Formato,
    lav: &Lavorazione,
    imp: Option<&Impaginazione>,
) -> Option<Pagina> {
    let originale = image::open(percorso).ok()?;
    let risoluzione = file::risoluzione_immagine(percorso, formato);
    let dimensioni = (originale.width(), originale.height());
    let ridotta = originale.thumbnail(LATO_MAX as u32, LATO_MAX as u32);
    drop(originale);
    let c = componi_immagine(
        ridotta,
        dimensioni,
        (risoluzione.x, risoluzione.y),
        lav,
        imp,
    );
    let (sx, sy) = c.scala;
    // I DPI effettivi sono quelli del file divisi per la scala (la pagina non
    // viene ricampionata).
    let dpi_min = Some((risoluzione.x / sx).min(risoluzione.y / sy));
    let mut img = deforma(c.img.intera(), c.fattori.0, c.fattori.1);
    if c.impaginata {
        img = image::DynamicImage::ImageRgb8(img)
            .thumbnail(LATO_MAX as u32, LATO_MAX as u32)
            .to_rgb8();
    }
    let rgba = image::DynamicImage::ImageRgb8(img).to_rgba8();
    Some(Pagina {
        immagine: ColorImage::from_rgba_unmultiplied(
            [rgba.width() as usize, rgba.height() as usize],
            &rgba,
        ),
        mm: Some(c.mm),
        impaginata: c.impaginata,
        ruotata: c.ruotata,
        dpi_min,
        dpi_presunti: risoluzione.presunta,
        dpi_parziale: false,
    })
}

/// I pixel di un'immagine composta: l'immagine stessa, oppure il pezzo con
/// cornice o impaginato, che si compone riga per riga quando serve.
enum Raster {
    Semplice(image::RgbImage),
    Composto(impagina::RasterComposto),
}

impl Raster {
    fn dimensioni(&self) -> (u32, u32) {
        match self {
            Raster::Semplice(img) => img.dimensions(),
            Raster::Composto(c) => (c.larghezza_px, c.altezza_px()),
        }
    }

    /// Tutta l'immagine (per la miniatura, che è piccola).
    fn intera(self) -> image::RgbImage {
        match self {
            Raster::Semplice(img) => img,
            Raster::Composto(c) => c.su_rotolo(),
        }
    }

    /// Riga `y` intera, in RGB.
    fn riga(&self, y: u32, out: &mut [u8]) {
        match self {
            Raster::Semplice(img) => {
                let byte = img.width() as usize * 3;
                let inizio = y as usize * byte;
                out.copy_from_slice(&img.as_raw()[inizio..inizio + byte]);
            }
            Raster::Composto(c) => c.riga(y, out),
        }
    }

    /// Il rettangolo (`x`, `y`, `l`, `a`) ridotto a `pl` × `pa` pixel (non più
    /// di `l` × `a`) con la media dei pixel che cadono in ognuno: si legge una
    /// riga alla volta, così la memoria è quella dell'uscita anche quando la
    /// regione, alla densità del contenuto, sarebbe di GB. La media tiene
    /// anche una linea di taglio più sottile di un pixel d'uscita.
    fn ritaglio_ridotto(
        &self,
        x: u32,
        y: u32,
        l: u32,
        a: u32,
        pl: u32,
        pa: u32,
    ) -> image::RgbImage {
        let (pl, pa) = (pl.clamp(1, l), pa.clamp(1, a));
        let mut riga = vec![0u8; self.dimensioni().0 as usize * 3];
        // Colonna d'uscita di ogni colonna della regione, e quante ne raccoglie.
        let colonne: Vec<usize> = (0..l as u64)
            .map(|i| (i * pl as u64 / l as u64) as usize)
            .collect();
        let mut per_colonna = vec![0u32; pl as usize];
        for &c in &colonne {
            per_colonna[c] += 1;
        }
        let mut somme = vec![0u32; pl as usize * 3];
        let mut out = image::RgbImage::new(pl, pa);
        let mut righe = 0u32;
        let mut corrente = 0u32;
        let mut scrivi = |j: u32, somme: &mut [u32], righe: u32| {
            for (c, &n) in per_colonna.iter().enumerate() {
                let n = n * righe;
                let px = out.get_pixel_mut(c as u32, j);
                for k in 0..3 {
                    px.0[k] = ((somme[c * 3 + k] + n / 2) / n) as u8;
                }
            }
            somme.fill(0);
        };
        for dy in 0..a {
            let j = (dy as u64 * pa as u64 / a as u64) as u32;
            if j != corrente {
                scrivi(corrente, &mut somme, righe);
                corrente = j;
                righe = 0;
            }
            self.riga(y + dy, &mut riga);
            let sorgente = &riga[x as usize * 3..(x + l) as usize * 3];
            for (p, &c) in sorgente.as_chunks::<3>().0.iter().zip(&colonne) {
                for k in 0..3 {
                    somme[c * 3 + k] += p[k] as u32;
                }
            }
            righe += 1;
        }
        scrivi(corrente, &mut somme, righe);
        out
    }
}

/// Un'immagine composta come parte (scala, cornice, impaginazione), in pixel
/// non ancora portati alle proporzioni di stampa.
struct ImmagineComposta {
    img: Raster,
    /// mm per pixel su x e y a meno di una costante: vedi [`deforma`].
    fattori: (f64, f64),
    /// Misure del pezzo (o della pagina impaginata) in mm.
    mm: (f64, f64),
    /// Fattori di scala della lavorazione.
    scala: (f64, f64),
    impaginata: bool,
    ruotata: bool,
}

/// Compone `ridotta` (l'immagine del file, eventualmente rimpicciolita da
/// `dimensioni` pixel originali) come la compone la stampa: la stessa funzione
/// serve alla miniatura e al dettaglio dello zoom.
fn componi_immagine(
    ridotta: image::DynamicImage,
    dimensioni: (u32, u32),
    (dpi_x, dpi_y): (f64, f64),
    lav: &Lavorazione,
    imp: Option<&Impaginazione>,
) -> ImmagineComposta {
    let (larghezza, altezza) = (
        dimensioni.0 as f64 * 25.4 / dpi_x,
        dimensioni.1 as f64 * 25.4 / dpi_y,
    );
    let (sx, sy) = lav.fattori(larghezza, altezza);
    // La cornice fa parte del pezzo: la misura cresce come quella che parte.
    let cornice = lav.cornice.as_ref();
    let ingombro = cornice.map_or(0.0, |c| 2.0 * c.ingombro_mm());
    let mm = (larghezza * sx + ingombro, altezza * sy + ingombro);
    // DPI dei pixel usati: quelli del file, scalati come i pixel e dalla scala.
    let dpi = (
        dpi_x * ridotta.width() as f64 / dimensioni.0 as f64 / sx,
        dpi_y * ridotta.height() as f64 / dimensioni.1 as f64 / sy,
    );
    let ridotta = png::su_bianco(ridotta);
    // Senza impaginazione il pezzo esce della sua misura: con la cornice la si
    // disegna con la stessa funzione che scrive il TIFF che parte.
    let senza_rotolo = |ridotta: image::RgbImage| ImmagineComposta {
        img: match cornice {
            Some(c) => Raster::Composto(impagina::RasterComposto::con_cornice(ridotta, dpi, c)),
            None => Raster::Semplice(ridotta),
        },
        fattori: (sx / dpi_x, sy / dpi_y),
        mm,
        scala: (sx, sy),
        impaginata: false,
        ruotata: false,
    };
    let Some(imp) = imp else {
        return senza_rotolo(ridotta);
    };
    match impagina::componi_raster(ridotta, dpi, imp, cornice) {
        // Pixel a DPI diversi su x e y: le proporzioni di stampa le dà `fattori`.
        Ok(c) => ImmagineComposta {
            fattori: (1.0 / c.dpi.0, 1.0 / c.dpi.1),
            mm: (
                c.larghezza_px as f64 * 25.4 / c.dpi.0,
                c.altezza_px() as f64 * 25.4 / c.dpi.1,
            ),
            scala: (sx, sy),
            impaginata: true,
            ruotata: c.ruotata,
            img: Raster::Composto(c),
        },
        Err(ridotta) => senza_rotolo(ridotta),
    }
}

/// Miniatura con le proporzioni di stampa. `fx` e `fy` sono i mm per pixel a
/// meno di una costante (scala diviso DPI): con valori diversi l'immagine esce
/// deformata (percentuale o misura senza proporzioni, oppure DPI diversi su x e
/// y), e così deve vederla l'anteprima. Il lato lungo resta quello della miniatura.
fn deforma(img: image::RgbImage, fx: f64, fy: f64) -> image::RgbImage {
    if (fx / fy - 1.0).abs() < 1e-6 {
        return img;
    }
    let (l, a) = (img.width() as f64 * fx, img.height() as f64 * fy);
    let k = img.width().max(img.height()) as f64 / l.max(a);
    let (l, a) = (
        (l * k).round().max(1.0) as u32,
        (a * k).round().max(1.0) as u32,
    );
    image::imageops::resize(&img, l, a, image::imageops::FilterType::Triangle)
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::impagina::Allineamento;
    use crate::lavorazione::{FormatoIso, Scala};
    use lopdf::dictionary;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Duration;

    static CONTATORE: AtomicU64 = AtomicU64::new(0);
    fn file_temp(suffisso: &str) -> PathBuf {
        let n = CONTATORE.fetch_add(1, Ordering::SeqCst);
        std::env::temp_dir().join(format!("iqclock-test-{}-{n}{suffisso}", std::process::id()))
    }

    /// PDF minimo con una pagina per ogni MediaBox `(larghezza, altezza)` in pt.
    fn crea_pdf(pagine_pt: &[(i32, i32)]) -> PathBuf {
        let mut doc = lopdf::Document::with_version("1.5");
        let pagine_id = doc.new_object_id();
        let mut kids = Vec::new();
        for &(l, a) in pagine_pt {
            let pagina = doc.add_object(dictionary! {
                "Type" => "Page",
                "Parent" => pagine_id,
                "MediaBox" => vec![0.into(), 0.into(), l.into(), a.into()],
            });
            kids.push(pagina.into());
        }
        let n = pagine_pt.len() as i64;
        doc.objects.insert(
            pagine_id,
            lopdf::Object::Dictionary(dictionary! {
                "Type" => "Pages", "Kids" => kids, "Count" => lopdf::Object::Integer(n),
            }),
        );
        let catalogo = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pagine_id });
        doc.trailer.set("Root", catalogo);
        let pdf = file_temp(".pdf");
        doc.save(&pdf).unwrap();
        pdf
    }

    /// PDF A4 con un'immagine grigia 300 × 300 px disegnata su un riquadro di
    /// `larghezza_pt` × `altezza_pt` punti (a 72 pt un pollice, 300 dpi) e
    /// l'eventuale `/Rotate` di pagina in gradi.
    fn pdf_con_immagine(larghezza_pt: f64, altezza_pt: f64, ruota: i64) -> PathBuf {
        pdf_con_raster(
            300,
            300,
            &format!("{larghezza_pt} 0 0 {altezza_pt} 20 20"),
            ruota,
        )
    }

    fn pdf_con_raster(px: usize, py: usize, matrice: &str, ruota: i64) -> PathBuf {
        let mut doc = lopdf::Document::with_version("1.5");
        let pagine_id = doc.new_object_id();
        let immagine = doc.add_object(lopdf::Stream::new(
            dictionary! {
                "Type" => "XObject",
                "Subtype" => "Image",
                "Width" => px as i64,
                "Height" => py as i64,
                "ColorSpace" => "DeviceGray",
                "BitsPerComponent" => 8,
            },
            vec![0x80; px * py],
        ));
        let contenuto = doc.add_object(lopdf::Stream::new(
            lopdf::Dictionary::new(),
            format!("q {matrice} cm /Im0 Do Q").into_bytes(),
        ));
        let pagina = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pagine_id,
            "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
            "Rotate" => ruota,
            "Resources" => dictionary! { "XObject" => dictionary! { "Im0" => immagine } },
            "Contents" => contenuto,
        });
        doc.objects.insert(
            pagine_id,
            lopdf::Object::Dictionary(dictionary! {
                "Type" => "Pages", "Kids" => vec![pagina.into()], "Count" => 1,
            }),
        );
        let catalogo = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pagine_id });
        doc.trailer.set("Root", catalogo);
        let pdf = file_temp(".pdf");
        doc.save(&pdf).unwrap();
        pdf
    }

    /// Pdfium caricato davvero, oppure `None` con avviso (sviluppo locale senza
    /// `scarica-pdfium.sh`). In CI la libreria deve esserci: lì l'assenza è un
    /// errore, altrimenti i test di rendering passerebbero senza girare.
    fn pdfium_o_salta() -> Option<Pdfium> {
        pdfium_per_test()
    }

    #[test]
    fn rende_un_pdf_a1() {
        let Some(pdfium) = pdfium_o_salta() else {
            return;
        };
        // Una pagina A1 (1684 × 2384 pt) vuota.
        let pdf = crea_pdf(&[(1684, 2384)]);

        let pagine = pagine_pdf(&pdfium, &pdf, &Lavorazione::default(), None).unwrap();
        std::fs::remove_file(&pdf).unwrap();
        assert_eq!(pagine.len(), 1);
        let [l, a] = pagine[0].immagine.size;
        assert_eq!(a, LATO_MAX as usize);
        assert!((l as f64 / a as f64 - 1684.0 / 2384.0).abs() < 0.01);
        let (l_mm, a_mm) = pagine[0].mm.unwrap();
        assert!((l_mm - 594.0).abs() < 1.0 && (a_mm - 841.0).abs() < 1.0);
    }

    /// Verifica dimensioni e proporzioni dell’anteprima di un A1 adattato ad A4
    /// senza allineamento sul rotolo.
    #[test]
    fn anteprima_di_un_pdf_scalato() {
        let Some(pdfium) = pdfium_o_salta() else {
            return;
        };
        // A1 (1684 × 2384 pt) adattata ad A4: 209,8 × 297 mm.
        let pdf = crea_pdf(&[(1684, 2384)]);
        let lav = Lavorazione {
            scala: Scala::Formato(FormatoIso::A4),
            ..Default::default()
        };
        let pagine = pagine_pdf(&pdfium, &pdf, &lav, None).unwrap();
        std::fs::remove_file(&pdf).unwrap();
        assert_eq!(pagine.len(), 1);
        let (l_mm, a_mm) = pagine[0].mm.unwrap();
        assert!(
            (l_mm - 210.0).abs() < 1.0 && (a_mm - 297.0).abs() < 1.0,
            "{l_mm} × {a_mm}"
        );
        let [l, a] = pagine[0].immagine.size;
        assert!((l as f64 / a as f64 - 210.0 / 297.0).abs() < 0.01);
        // Non è un'impaginazione sul rotolo: la pagina resta dov'è.
        assert!(!pagine[0].impaginata && !pagine[0].ruotata);
    }

    /// Verifica i DPI dei raster nel PDF dopo scala e rotazione, escludendo
    /// i timbri troppo piccoli e le pagine solo vettoriali.
    #[test]
    fn dpi_delle_immagini_di_un_pdf() {
        let Some(pdfium) = pdfium_o_salta() else {
            return;
        };
        // 300 × 300 px su un pollice quadro: 300 dpi.
        let pdf = pdf_con_immagine(72.0, 72.0, 0);
        let pagine = pagine_pdf(&pdfium, &pdf, &Lavorazione::default(), None).unwrap();
        let dpi = pagine[0].dpi_min.expect("immagine raster nel PDF");
        assert!((dpi - 300.0).abs() < 0.5, "{dpi}");
        assert!(!pagine[0].dpi_presunti && !pagine[0].dpi_parziale);

        // Al 200 % la pagina esce grande il doppio, con metà dei DPI.
        let lav = Lavorazione {
            scala: Scala::Percentuale { x: 200.0, y: 200.0 },
            ..Default::default()
        };
        let pagine = pagine_pdf(&pdfium, &pdf, &lav, None).unwrap();
        let dpi = pagine[0].dpi_min.expect("immagine raster nel PDF");
        assert!((dpi - 150.0).abs() < 0.5, "{dpi}");
        std::fs::remove_file(&pdf).unwrap();

        // Riquadro sotto i 10 mm: è un timbro, non conta.
        let timbro = pdf_con_immagine(20.0, 20.0, 0);
        let pagine = pagine_pdf(&pdfium, &timbro, &Lavorazione::default(), None).unwrap();
        assert_eq!(pagine[0].dpi_min, None);
        // Ma ingrandito al 200 % esce a 14 mm, e allora conta: 2,5 volte i 300
        // dpi presunti da 20 pt (300 px su 7 mm), diviso 2 per la scala.
        let pagine = pagine_pdf(&pdfium, &timbro, &lav, None).unwrap();
        let dpi = pagine[0].dpi_min.expect("timbro ingrandito");
        assert!((dpi - 540.0).abs() < 1.0, "{dpi}");
        std::fs::remove_file(&timbro).unwrap();

        // Pagina ruotata di 90° e scala senza proporzioni: la x della pagina
        // (orizzontale di 72 pt, 300 dpi) prende il fattore della y visiva, che
        // al 200 % è 2. Confrontando gli assi al contrario verrebbe 300.
        let ruotato = pdf_con_immagine(72.0, 36.0, 90);
        let lav = Lavorazione {
            scala: Scala::Percentuale { x: 100.0, y: 200.0 },
            ..Default::default()
        };
        let pagine = pagine_pdf(&pdfium, &ruotato, &lav, None).unwrap();
        let dpi = pagine[0].dpi_min.expect("immagine raster nel PDF");
        assert!((dpi - 150.0).abs() < 0.5, "{dpi}");
        std::fs::remove_file(&ruotato).unwrap();

        // Pagina solo vettoriale: nessun DPI da mostrare.
        let vuoto = crea_pdf(&[(595, 842)]);
        let pagine = pagine_pdf(&pdfium, &vuoto, &Lavorazione::default(), None).unwrap();
        assert_eq!(pagine[0].dpi_min, None);
        std::fs::remove_file(&vuoto).unwrap();
    }

    /// Verifica che i DPI cambino soltanto per le pagine effettivamente scalate,
    /// senza applicare il fattore alle rotazioni non supportate.
    #[test]
    fn dpi_pdf_usano_solo_la_scala_applicata() {
        let Some(pdfium) = pdfium_o_salta() else {
            return;
        };
        let pdf = pdf_con_immagine(72.0, 72.0, 45);
        let lav = Lavorazione {
            scala: Scala::Percentuale { x: 200.0, y: 200.0 },
            ..Default::default()
        };
        // Rotazione non supportata: nessun PDF composto, resta a 300 dpi.
        let pagine = pagine_pdf(&pdfium, &pdf, &lav, None).unwrap();
        assert!((pagine[0].dpi_min.unwrap() - 300.0).abs() < 0.5);

        let mut doc = lopdf::Document::load(&pdf).unwrap();
        let id = *doc.get_pages().values().next().unwrap();
        let mut seconda = doc.get_dictionary(id).unwrap().clone();
        seconda.set("Rotate", 0);
        let contenuto = doc.add_object(lopdf::Stream::new(
            lopdf::Dictionary::new(),
            b"q 36 0 0 36 20 20 cm /Im0 Do Q".to_vec(),
        ));
        seconda.set("Contents", contenuto);
        let seconda_id = doc.add_object(seconda);
        let padre = doc
            .get_dictionary(id)
            .unwrap()
            .get(b"Parent")
            .unwrap()
            .as_reference()
            .unwrap();
        let pagine = doc.get_dictionary_mut(padre).unwrap();
        pagine.set(
            "Kids",
            vec![lopdf::Object::Reference(id), seconda_id.into()],
        );
        pagine.set("Count", 2);
        doc.save(&pdf).unwrap();
        // Solo la seconda pagina viene scalata: 600 -> 300 dpi.
        // La prima resta a 300, quindi il minimo è 300, non 150.
        let pagine = pagine_pdf(&pdfium, &pdf, &lav, None).unwrap();
        assert_eq!(pagine.len(), 2);
        assert!((pagine[0].dpi_min.unwrap() - 300.0).abs() < 0.5);
        std::fs::remove_file(pdf).unwrap();
    }

    /// Verifica i DPI lungo gli assi trasformati del raster, anche con rotazione
    /// della pagina e scala diversa sui due assi.
    #[test]
    fn dpi_pdf_seguono_gli_assi_dell_immagine() {
        let Some(pdfium) = pdfium_o_salta() else {
            return;
        };
        for (matrice, ruota, x, y, attesi) in [
            ("0 72 -115.2 0 200 20", 0, 100.0, 100.0, 187.5),
            ("0 72 -115.2 0 200 20", 0, 200.0, 100.0, 93.75),
            // /Rotate scambia gli assi della scala; la CTM ruota il raster.
            ("0 72 -115.2 0 200 20", 90, 100.0, 200.0, 93.75),
            // Immagine a 45°: conta la lunghezza del vettore, non il suo bounds.
            (
                "72 72 -115.2 115.2 200 20",
                0,
                100.0,
                100.0,
                187.5 / 2.0_f64.sqrt(),
            ),
        ] {
            let pdf = pdf_con_raster(400, 300, matrice, ruota);
            let lav = Lavorazione {
                scala: Scala::Percentuale { x, y },
                ..Default::default()
            };
            let pagine = pagine_pdf(&pdfium, &pdf, &lav, None).unwrap();
            let dpi = pagine[0].dpi_min.unwrap();
            assert!((dpi - attesi).abs() < 0.5, "{dpi} invece di {attesi}");
            assert!(
                file::DpiStampa {
                    dpi,
                    presunti: false
                }
                .avviso(200.0)
                .is_some()
            );
            std::fs::remove_file(pdf).unwrap();
        }
    }

    /// Verifica che i raster completamente fuori dal box visibile non influiscano
    /// sui DPI, mentre quelli parzialmente visibili continuino a contare.
    #[test]
    fn dpi_pdf_ignorano_solo_immagini_interamente_fuori_pagina() {
        let Some(pdfium) = pdfium_o_salta() else {
            return;
        };
        for ruota in [0, 90] {
            for (posizione, attesi) in [("250 400", None), ("190 120", Some(75.0))] {
                let pdf = pdf_con_raster(300, 300, &format!("288 0 0 288 {posizione}"), ruota);
                let mut doc = lopdf::Document::load(&pdf).unwrap();
                let id = *doc.get_pages().values().next().unwrap();
                // CropBox decentrato ed ereditato: i bounds restano nello
                // spazio utente, anche con /Rotate o con scala di stampa.
                let padre = doc
                    .get_dictionary(id)
                    .unwrap()
                    .get(b"Parent")
                    .unwrap()
                    .as_reference()
                    .unwrap();
                doc.get_dictionary_mut(padre).unwrap().set(
                    "CropBox",
                    vec![100.into(), 100.into(), 200.into(), 200.into()],
                );
                doc.save(&pdf).unwrap();
                for scala in [100.0, 200.0] {
                    let lav = Lavorazione {
                        scala: Scala::Percentuale { x: scala, y: scala },
                        ..Default::default()
                    };
                    let pagine = pagine_pdf(&pdfium, &pdf, &lav, None).unwrap();
                    match (pagine[0].dpi_min, attesi) {
                        (None, None) => {}
                        (Some(dpi), Some(attesi)) => {
                            assert!((dpi - attesi * 100.0 / scala).abs() < 0.5)
                        }
                        esito => panic!("{esito:?}, rotazione {ruota}, scala {scala}"),
                    }
                }
                std::fs::remove_file(pdf).unwrap();
            }
        }
        // Senza CropBox esplicito il limite è il MediaBox.
        let pdf = pdf_con_raster(300, 300, "288 0 0 288 700 900", 0);
        let pagine = pagine_pdf(&pdfium, &pdf, &Lavorazione::default(), None).unwrap();
        assert_eq!(pagine[0].dpi_min, None);
        std::fs::remove_file(pdf).unwrap();
    }

    /// Verifica che la scala aggiorni i DPI dell’anteprima e distingua
    /// la risoluzione dichiarata da quella presunta.
    #[test]
    fn dpi_effettivi_di_un_immagine() {
        // 1181 px dichiarati a 300 dpi (11811 px/m): 100 mm. Al 200 % escono
        // 150 dpi, senza ricampionare.
        let p = file_temp(".png");
        image::RgbImage::new(1181, 1181).save(&p).unwrap();
        std::fs::write(
            &p,
            crate::png::test::con_phys(&std::fs::read(&p).unwrap(), 11811),
        )
        .unwrap();
        let pagina = immagine(&p, Formato::Png, &Lavorazione::default(), None).unwrap();
        assert!((pagina.dpi_min.unwrap() - 300.0).abs() < 1.0);
        assert!(!pagina.dpi_presunti && !pagina.dpi_parziale);
        let lav = Lavorazione {
            scala: Scala::Percentuale { x: 200.0, y: 200.0 },
            ..Default::default()
        };
        let pagina = immagine(&p, Formato::Png, &lav, None).unwrap();
        assert!((pagina.dpi_min.unwrap() - 150.0).abs() < 1.0);
        std::fs::remove_file(&p).unwrap();

        // Senza DPI dichiarati valgono i 300 presunti, e l'indicatore lo dice.
        let p = png_valido(600, 300);
        let pagina = immagine(&p, Formato::Png, &Lavorazione::default(), None).unwrap();
        assert!(pagina.dpi_presunti);
        assert!((pagina.dpi_min.unwrap() - 300.0).abs() < 1.0);
        std::fs::remove_file(&p).unwrap();
    }

    #[test]
    fn mostra_solo_le_prime_quattro_pagine() {
        let Some(pdfium) = pdfium_o_salta() else {
            return;
        };
        // Sei pagine A4 vuote: l'anteprima ne mostra al massimo PAGINE_MAX.
        let pdf = crea_pdf(&[(595, 842); 6]);
        let pagine = pagine_pdf(&pdfium, &pdf, &Lavorazione::default(), None).unwrap();
        std::fs::remove_file(&pdf).unwrap();
        assert_eq!(pagine.len(), PAGINE_MAX);
    }

    /// Verifica che PDF mancanti o corrotti producano un errore anche quando
    /// è richiesta la scala, senza ripiegare sul file originale.
    #[test]
    fn pdf_corrotto_e_inesistente_danno_errore() {
        let Some(pdfium) = pdfium_o_salta() else {
            return;
        };
        let corrotto = file_temp(".pdf");
        std::fs::write(&corrotto, b"%PDF-1.5\nnon un pdf vero").unwrap();
        assert!(
            pagine_pdf(&pdfium, &corrotto, &Lavorazione::default(), None).is_err(),
            "PDF corrotto"
        );
        std::fs::remove_file(&corrotto).unwrap();
        assert!(
            pagine_pdf(&pdfium, &file_temp(".pdf"), &Lavorazione::default(), None).is_err(),
            "PDF inesistente"
        );
        // Da ridimensionare ma illeggibile: errore, non l'originale.
        let scalato = Lavorazione {
            scala: Scala::Percentuale { x: 50.0, y: 50.0 },
            ..Default::default()
        };
        let corrotto = file_temp(".pdf");
        std::fs::write(&corrotto, b"%PDF-1.5\nnon un pdf vero").unwrap();
        assert!(
            pagine_pdf(&pdfium, &corrotto, &scalato, None).is_err(),
            "scala di un PDF illeggibile"
        );
        std::fs::remove_file(&corrotto).unwrap();
    }

    /// Senza libpdfium il messaggio dice cosa manca e che i PDF restano senza
    /// anteprima; `carica_pdfium_in` con fallback disattivato lo rende
    /// riproducibile anche dove pdfium è installato.
    #[test]
    fn pdfium_mancante_messaggio_chiaro() {
        let inesistente = Path::new(env!("CARGO_MANIFEST_DIR")).join("pdfium-cella-inesistente");
        let Err(msg) = carica_pdfium_in(std::slice::from_ref(&inesistente), false) else {
            panic!("una cartella inesistente non può dare pdfium");
        };
        assert!(msg.contains("anteprima dei PDF non disponibile"), "{msg}");
        assert!(
            msg.contains(&*Pdfium::pdfium_platform_library_name().to_string_lossy()),
            "{msg}"
        );
    }

    fn png_valido(l: u32, a: u32) -> PathBuf {
        let p = file_temp(".png");
        image::RgbImage::new(l, a).save(&p).unwrap();
        p
    }

    /// Senza pdfium i PDF danno zero pagine ma le immagini funzionano comunque
    /// (l'app resta utilizzabile) e gli altri formati danno zero pagine.
    #[test]
    fn senza_pdfium_pdf_vuoto_ma_immagini_funzionano() {
        let senza: Result<Pdfium, String> = Err(messaggio_pdfium_mancante());
        let pdf = crea_pdf(&[(595, 842)]);
        assert!(
            pagine_per_richiesta(&senza, &pdf, Formato::Pdf, &Lavorazione::default(), None)
                .unwrap()
                .is_empty()
        );
        std::fs::remove_file(&pdf).unwrap();
        assert!(
            pagine_per_richiesta(
                &senza,
                &file_temp(".pdf"),
                Formato::PostScript,
                &Lavorazione::default(),
                None
            )
            .unwrap()
            .is_empty()
        );
        assert!(
            pagine_per_richiesta(
                &senza,
                &file_temp(".pdf"),
                Formato::Hpgl2,
                &Lavorazione::default(),
                None
            )
            .unwrap()
            .is_empty()
        );

        let png = png_valido(60, 40);
        let pagine =
            pagine_per_richiesta(&senza, &png, Formato::Png, &Lavorazione::default(), None)
                .unwrap();
        std::fs::remove_file(&png).unwrap();
        assert_eq!(pagine.len(), 1);
        // Le misure ci sono sempre, anche senza impaginazione: 60 × 40 px a
        // 300 dpi presunti.
        let (l, a) = pagine[0].mm.unwrap();
        assert!((l - 60.0 * 25.4 / 300.0).abs() < 0.01 && (a - 40.0 * 25.4 / 300.0).abs() < 0.01);
    }

    #[test]
    fn immagine_corrotta_da_zero_pagine() {
        let p = file_temp(".png");
        std::fs::write(&p, b"non un'immagine").unwrap();
        assert!(immagine(&p, Formato::Png, &Lavorazione::default(), None).is_none());
        let senza: Result<Pdfium, String> = Err(messaggio_pdfium_mancante());
        assert!(
            pagine_per_richiesta(&senza, &p, Formato::Png, &Lavorazione::default(), None)
                .unwrap()
                .is_empty()
        );
        assert!(
            pagine_per_richiesta(&senza, &p, Formato::Jpeg, &Lavorazione::default(), None)
                .unwrap()
                .is_empty()
        );
        assert!(
            pagine_per_richiesta(&senza, &p, Formato::Tiff, &Lavorazione::default(), None)
                .unwrap()
                .is_empty()
        );
        std::fs::remove_file(&p).unwrap();
    }

    #[test]
    fn tiff_con_cornice_segnala_un_errore_di_verifica() {
        let tiff = file::FileTemporaneo::nuovo("tiff");
        let lav = Lavorazione {
            cornice: Some(lavorazione::Cornice::default()),
            ..Default::default()
        };
        let senza_pdfium = Err(messaggio_pdfium_mancante());

        // Durante la sostituzione di un file in coda, il percorso può mancare.
        let errore =
            pagine_per_richiesta(&senza_pdfium, tiff.percorso(), Formato::Tiff, &lav, None)
                .err()
                .expect("la verifica fallita deve produrre un avviso");
        assert!(errore.contains("apertura del TIFF"), "{errore}");
    }

    #[test]
    fn tiff_multipagina_anteprima_e_zoom_rispettano_il_rifiuto_della_stampa() {
        use tiff::encoder::{TiffEncoder, colortype::RGB8};

        let senza_pdfium = Err(messaggio_pdfium_mancante());
        let cornice = Lavorazione {
            cornice: Some(lavorazione::Cornice::default()),
            ..Default::default()
        };
        let allineamento = Impaginazione {
            rotolo_mm: 100.0,
            margine_mm: 5.0,
            allineamento: impagina::Allineamento::Centro,
        };
        let rotolo_stretto = Impaginazione {
            rotolo_mm: 11.0,
            ..allineamento
        };
        let originale = Lavorazione::default();
        let scala = Lavorazione {
            scala: Scala::Percentuale { x: 200.0, y: 200.0 },
            ..Default::default()
        };
        let adatta = Lavorazione {
            area_foglio_mm: Some((100.0, 150.0)),
            ..cornice
        };
        let regione = Regione {
            pagina: 0,
            uv: Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            px: [100, 100],
        };

        for numero_pagine in [1, 2] {
            let tiff = file::FileTemporaneo::nuovo("tiff");
            let percorso = tiff.percorso();
            {
                let mut encoder =
                    TiffEncoder::new(std::fs::File::create(percorso).unwrap()).unwrap();
                for _ in 0..numero_pagine {
                    encoder
                        .write_image::<RGB8>(100, 50, &[0; 100 * 50 * 3])
                        .unwrap();
                }
            }

            let formato = Formato::Tiff;
            let mut sorgente = None;
            for (lavorazione, impaginazione, esclusa_se_multipagina) in [
                (originale, None, false),
                (cornice, None, true),
                (scala, None, false),
                (originale, Some(allineamento), true),
                (originale, Some(rotolo_stretto), false),
                (adatta, None, true),
                (originale, None, false),
            ] {
                let imp = impaginazione.as_ref();
                let stampa = lavorazione::prepara(percorso, formato, &lavorazione, imp);
                let anteprima =
                    pagine_per_richiesta(&senza_pdfium, percorso, formato, &lavorazione, imp);
                let richiesta = Richiesta {
                    id: 1,
                    percorso: percorso.to_owned(),
                    formato,
                    lavorazione,
                    impaginazione,
                };
                let zoom = dettaglio(&senza_pdfium, &mut sorgente, &richiesta, regione);
                if numero_pagine > 1 && esclusa_se_multipagina {
                    let motivo = anteprima
                        .err()
                        .expect("l'anteprima deve segnalare il rifiuto");
                    assert_eq!(
                        motivo,
                        stampa.err().expect("la stampa deve rifiutare").to_string()
                    );
                    assert!(zoom.is_none());
                } else {
                    assert!(stampa.is_ok());
                    assert_eq!(anteprima.unwrap().len(), 1);
                    assert!(zoom.is_some());
                }
            }
        }
    }

    #[test]
    fn immagine_grande_viene_ridotta_mantenendo_le_proporzioni() {
        let p = png_valido(2000, 1000);
        let img = immagine(&p, Formato::Png, &Lavorazione::default(), None).expect("PNG valido");
        std::fs::remove_file(&p).unwrap();
        let [l, a] = img.immagine.size;
        assert_eq!(l, LATO_MAX as usize);
        assert_eq!(a, LATO_MAX as usize / 2);
    }

    /// Verifica che scala libera e dimensioni fisiche producano la stessa
    /// deformazione nell’anteprima, rispettando il limite dei pixel.
    #[test]
    fn immagine_con_proporzioni_libere_esce_deformata() {
        // 600 × 300 px al 200 % × 50 %: in stampa 1200 × 150, cioè 8:1, non 2:1.
        let p = png_valido(600, 300);
        let lav = Lavorazione {
            scala: Scala::Percentuale { x: 200.0, y: 50.0 },
            ..Default::default()
        };
        let img = immagine(&p, Formato::Png, &lav, None).expect("PNG valido");
        std::fs::remove_file(&p).unwrap();
        let [l, a] = img.immagine.size;
        assert!(l.max(a) <= LATO_MAX as usize);
        assert!((l as f64 / a as f64 - 8.0).abs() < 0.1, "{l} × {a}");
        let (l_mm, a_mm) = img.mm.unwrap();
        assert!((l_mm / a_mm - 8.0).abs() < 0.01);
    }

    #[test]
    fn immagine_con_dpi_diversi_su_x_e_y() {
        // 600 × 300 px a 300 × 150 dpi: in stampa 50,8 × 50,8 mm, quadrata.
        let p = png_valido(600, 300);
        let dati = crate::png::test::con_phys_xy(&std::fs::read(&p).unwrap(), 11811, 5906);
        std::fs::write(&p, dati).unwrap();
        let img = immagine(&p, Formato::Png, &Lavorazione::default(), None).expect("PNG valido");
        std::fs::remove_file(&p).unwrap();
        let [l, a] = img.immagine.size;
        assert!((l as f64 / a as f64 - 1.0).abs() < 0.01, "{l} × {a}");
        let (l_mm, a_mm) = img.mm.unwrap();
        assert!(
            (l_mm - 50.8).abs() < 0.1 && (a_mm - 50.8).abs() < 0.1,
            "{l_mm} × {a_mm}"
        );
    }

    /// Verifica che il centraggio mantenga le proporzioni fisiche con DPI diversi
    /// sui due assi o con una scala che deforma il contenuto.
    #[test]
    fn immagine_impaginata_con_dpi_diversi_o_scala_libera() {
        // 600 × 300 px al centro di una pagina da 190 mm. Prima a 300 × 150 dpi
        // (50,8 × 50,8 mm), poi a 300 dpi al 100 % × 50 % (50,8 × 12,7 mm): in
        // tutti e due i casi i pixel composti hanno DPI diversi su x e y.
        let imp = Impaginazione {
            allineamento: Allineamento::Centro,
            rotolo_mm: 200.0,
            margine_mm: 5.0,
        };
        let libera = Lavorazione {
            scala: Scala::Percentuale { x: 100.0, y: 50.0 },
            ..Default::default()
        };
        for (phys, lav, alta) in [
            ((11811, 5906), Lavorazione::default(), 50.8),
            ((11811, 11811), libera, 12.7),
        ] {
            let p = png_valido(600, 300);
            let dati = crate::png::test::con_phys_xy(&std::fs::read(&p).unwrap(), phys.0, phys.1);
            std::fs::write(&p, dati).unwrap();
            let pagina = immagine(&p, Formato::Png, &lav, Some(&imp)).unwrap();
            std::fs::remove_file(&p).unwrap();
            let (l_mm, a_mm) = pagina.mm.unwrap();
            assert!(
                (l_mm - 190.0).abs() < 0.5 && (a_mm - alta).abs() < 0.5,
                "{l_mm} × {a_mm}"
            );
            let [lp, ap] = pagina.immagine.size;
            let (atteso, reale) = (l_mm / a_mm, lp as f64 / ap as f64);
            assert!(
                (reale / atteso - 1.0).abs() < 0.02,
                "{lp} × {ap} px per {l_mm} × {a_mm} mm"
            );
        }
    }

    /// Il thread anteprime consegna comunque le immagini (con o senza pdfium):
    /// l'app resta utilizzabile anche se la libreria manca.
    #[test]
    fn il_thread_consegna_le_immagini() {
        let png = png_valido(60, 40);
        let (tx, rx) = std::sync::mpsc::channel();
        let (anteprime, _) = Anteprime::avvia(
            move |id, _, pagine| {
                let _ = tx.send((id, pagine.unwrap().len()));
            },
            |_, _, _| {},
        );
        anteprime.richiedi(7, png.clone(), Formato::Png, Lavorazione::default(), None);
        let (id, n) = rx
            .recv_timeout(Duration::from_secs(10))
            .expect("consegna anteprima");
        std::fs::remove_file(&png).unwrap();
        assert_eq!((id, n), (7, 1));
    }

    /// Il dettaglio di un PDF è la stessa pagina disegnata intera alla stessa
    /// risoluzione, ritagliata: niente spostamenti né scale diverse.
    #[test]
    fn dettaglio_pdf_coincide_con_la_pagina_intera() {
        let Some(pdfium) = pdfium_o_salta() else {
            return;
        };
        // Rettangolo grigio non centrato, così uno spostamento si vedrebbe.
        let pdf = pdf_con_raster(4, 4, "200 0 0 300 100 400", 0);
        let dati = std::fs::read(&pdf).unwrap();
        std::fs::remove_file(&pdf).unwrap();
        let (fl, fa) = (1190, 1684);
        let intera = pdfium
            .load_pdf_from_byte_slice(&dati, None)
            .unwrap()
            .pages()
            .get(0)
            .unwrap()
            .render_with_config(&PdfRenderConfig::new().set_fixed_size(fl, fa))
            .unwrap()
            .as_image()
            .unwrap()
            .to_rgba8();
        let (x0, y0, l, a) = (119u32, 337u32, 595u32, 674u32);
        let uv = Rect::from_min_size(
            Pos2::new(x0 as f32 / fl as f32, y0 as f32 / fa as f32),
            eframe::egui::Vec2::new(l as f32 / fl as f32, a as f32 / fa as f32),
        );
        let g = Regione {
            pagina: 0,
            uv,
            px: [l, a],
        };
        let d = dettaglio_pdf(&pdfium, &dati, g).unwrap();
        assert_eq!(d.immagine.size, [l as usize, a as usize]);
        assert!((d.regione.uv.min - uv.min).length() < 1e-4);
        let atteso = image::imageops::crop_imm(&intera, x0, y0, l, a).to_image();
        let diverso = d
            .immagine
            .pixels
            .iter()
            .zip(atteso.pixels())
            .filter(|(c, p)| (c.r() as i32 - p.0[0] as i32).abs() > 8)
            .count();
        assert!(
            diverso < (l + a) as usize,
            "{diverso} pixel diversi su {}",
            l * a
        );
        // Il bordo sinistro del rettangolo grigio (x 100 pt = 200 px; in
        // verticale da 142 a 442 pt dall'alto) cade nel dettaglio.
        let px = |x: u32, y: u32| d.immagine.pixels[(y * l + x) as usize].r();
        assert!(
            px(200 - x0 - 6, 600 - y0) > 240,
            "bianco a sinistra del bordo"
        );
        assert!(
            px(200 - x0 + 6, 600 - y0) < 160,
            "grigio a destra del bordo"
        );
        // Pagina inesistente: niente dettaglio.
        assert!(dettaglio_pdf(&pdfium, &dati, Regione { pagina: 3, ..g }).is_none());
    }

    /// Il dettaglio di un'immagine si allarga ai pixel interi e non ne inventa:
    /// la regione restituita dice cosa contiene davvero.
    #[test]
    fn dettaglio_raster_ritaglia_ai_pixel_interi() {
        let mut img = image::RgbImage::from_pixel(100, 50, image::Rgb([255, 255, 255]));
        for y in 0..50 {
            for x in 0..50 {
                img.put_pixel(x, y, image::Rgb([0, 0, 0]));
            }
        }
        let g = Regione {
            pagina: 0,
            uv: Rect::from_min_max(Pos2::new(0.405, 0.0), Pos2::new(0.595, 1.0)),
            px: [400, 1000],
        };
        let d = dettaglio_raster(&Raster::Semplice(img), g);
        assert_eq!(d.regione.px, [20, 50]);
        assert_eq!(d.immagine.size, [20, 50]);
        assert!((d.regione.uv.min.x - 0.40).abs() < 1e-6);
        assert!((d.regione.uv.max.x - 0.60).abs() < 1e-6);
        let px = |x: usize| d.immagine.pixels[25 * 20 + x].r();
        assert_eq!((px(0), px(9), px(10), px(19)), (0, 0, 255, 255));
    }

    /// Il ritaglio composto riga per riga è uguale alla stessa zona della
    /// pagina composta intera (impaginata sul rotolo, con la cornice), e
    /// ridotto è la media dei blocchi di pixel.
    #[test]
    fn ritaglio_composto_uguale_alla_pagina_intera() {
        let mut img = image::RgbImage::from_pixel(300, 200, image::Rgb([255, 255, 255]));
        for (x, y, p) in img.enumerate_pixels_mut() {
            *p = image::Rgb([(x % 256) as u8, (y % 256) as u8, 128]);
        }
        let imp = Impaginazione {
            allineamento: Allineamento::Destra,
            rotolo_mm: 200.0,
            margine_mm: 5.0,
        };
        let lav = Lavorazione {
            cornice: Some(lavorazione::Cornice::default()),
            ..Lavorazione::default()
        };
        for imp in [None, Some(&imp)] {
            let c = componi_immagine(
                image::DynamicImage::ImageRgb8(img.clone()),
                (300, 200),
                (150.0, 150.0),
                &lav,
                imp,
            );
            assert!(matches!(c.img, Raster::Composto(_)));
            let (l, a) = c.img.dimensioni();
            let (x, y, rl, ra) = (l / 3, a / 4, l / 2, a / 2);
            let ritaglio = c.img.ritaglio_ridotto(x, y, rl, ra, rl, ra);
            // Ridotto a un quarto in larghezza e a metà in altezza: ogni pixel è
            // la media del blocco 4 × 2 corrispondente.
            let ridotto = c.img.ritaglio_ridotto(x, y, 40, 20, 10, 10);
            let intera = c.img.intera();
            for (j, i) in [(0u32, 0u32), (9, 9), (3, 7)] {
                for k in 0..3 {
                    let mut somma = 0u32;
                    for dy in 0..2 {
                        for dx in 0..4 {
                            somma += intera.get_pixel(x + i * 4 + dx, y + j * 2 + dy).0[k] as u32;
                        }
                    }
                    assert_eq!(
                        ridotto.get_pixel(i, j).0[k] as u32,
                        (somma + 4) / 8,
                        "pixel ({i}, {j}) canale {k}"
                    );
                }
            }
            assert_eq!((intera.width(), intera.height()), (l, a));
            assert_eq!(
                ritaglio,
                image::imageops::crop_imm(&intera, x, y, rl, ra).to_image()
            );
        }
    }

    /// Dal thread arriva il dettaglio dell'immagine composta come parte: con la
    /// cornice di taglio, la linea c'è (nella miniatura un pezzo così grande
    /// la perderebbe).
    #[test]
    fn il_thread_consegna_il_dettaglio_con_la_cornice() {
        let png = file_temp(".png");
        image::RgbImage::from_pixel(3000, 2000, image::Rgb([255, 255, 255]))
            .save(&png)
            .unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let (anteprime, _) = Anteprime::avvia(
            |_, _, _| {},
            move |id, _, d| {
                let _ = tx.send((id, d));
            },
        );
        let lav = Lavorazione {
            cornice: Some(lavorazione::Cornice::default()),
            ..Lavorazione::default()
        };
        // Angolo in alto a sinistra, dove passa la cornice.
        let g = Regione {
            pagina: 0,
            uv: Rect::from_min_max(Pos2::ZERO, Pos2::new(0.05, 0.05)),
            px: [600, 600],
        };
        anteprime.dettaglio(9, png.clone(), Formato::Png, (None, lav), g);
        let (id, d) = rx
            .recv_timeout(Duration::from_secs(20))
            .expect("consegna dettaglio");
        std::fs::remove_file(&png).unwrap();
        assert_eq!(id, 9);
        assert_eq!(d.regione.pagina, 0);
        let scuri = d.immagine.pixels.iter().filter(|c| c.r() < 128).count();
        assert!(scuri > 0, "la linea di taglio non c'è nel dettaglio");
        // E non è tutto scuro: il pezzo è bianco.
        assert!(scuri < d.immagine.pixels.len() / 2);
    }

    /// L'anteprima di un PDF impaginato è il file che parte: pagina larga
    /// quanto il rotolo e contenuto nero dove deve stare. Il rendering di pdfium
    /// verifica anche il verso di /Rotate.
    #[test]
    fn pdf_impaginato_al_centro_e_a_destra() {
        let Some(pdfium) = pdfium_o_salta() else {
            return;
        };
        let mm_pt = 72.0 / 25.4;
        // Rotolo da 400 mm, margine 10: un 100 × 50 mm orizzontale resta dritto,
        // un 50 × 100 verticale viene ruotato e diventa 100 × 50.
        for (l, a, ruotata) in [(100.0, 50.0, false), (50.0, 100.0, true)] {
            // Pagina da 380 mm (400 meno 10 per lato).
            for (allineamento, x_atteso) in
                [(Allineamento::Centro, 140.0), (Allineamento::Destra, 280.0)]
            {
                let imp = Impaginazione {
                    allineamento,
                    rotolo_mm: 400.0,
                    margine_mm: 10.0,
                };
                let pdf = file_temp(".pdf");
                std::fs::write(
                    &pdf,
                    crate::impagina::test::pdf(l * mm_pt, a * mm_pt, (20.0, 40.0), 0),
                )
                .unwrap();
                let pagine =
                    pagine_pdf(&pdfium, &pdf, &Lavorazione::default(), Some(&imp)).unwrap();
                std::fs::remove_file(&pdf).unwrap();
                assert!(pagine[0].impaginata);
                assert_eq!(pagine[0].ruotata, ruotata);
                let (l_mm, a_mm) = pagine[0].mm.unwrap();
                assert!(
                    (l_mm - 380.0).abs() < 0.5 && (a_mm - 50.0).abs() < 0.5,
                    "{l_mm} × {a_mm}"
                );
                // Colonne nere della riga centrale, in mm dal bordo sinistro.
                let img = &pagine[0].immagine;
                let [lp, ap] = img.size;
                let px_mm = lp as f64 / 380.0;
                let nere: Vec<usize> = (0..lp)
                    .filter(|&x| img.pixels[ap / 2 * lp + x].r() < 128)
                    .collect();
                let (prima, ultima) = (
                    nere[0] as f64 / px_mm,
                    (*nere.last().unwrap() + 1) as f64 / px_mm,
                );
                assert!(
                    (prima - x_atteso).abs() < 1.0,
                    "{allineamento:?} {l}×{a}: inizia a {prima} mm"
                );
                assert!(
                    (ultima - (x_atteso + 100.0)).abs() < 1.0,
                    "{allineamento:?} {l}×{a}: finisce a {ultima} mm"
                );
            }
        }
    }

    #[test]
    fn immagine_impaginata_larga_quanto_il_rotolo() {
        // 600 × 300 px senza DPI (300 presunti): 50,8 × 25,4 mm su rotolo da 200.
        let p = file_temp(".png");
        image::RgbImage::new(600, 300).save(&p).unwrap();
        let imp = Impaginazione {
            allineamento: Allineamento::Centro,
            rotolo_mm: 200.0,
            margine_mm: 5.0,
        };
        let pagina = immagine(&p, Formato::Png, &Lavorazione::default(), Some(&imp)).unwrap();
        std::fs::remove_file(&p).unwrap();
        let (l_mm, a_mm) = pagina.mm.unwrap();
        assert!(
            (l_mm - 190.0).abs() < 0.5 && (a_mm - 25.4).abs() < 0.5,
            "{l_mm} × {a_mm}"
        );
        let [lp, ap] = pagina.immagine.size;
        assert!(lp <= LATO_MAX as usize);
        let riga = &pagina.immagine.pixels[ap / 2 * lp..(ap / 2 + 1) * lp];
        let nere: Vec<usize> = (0..lp).filter(|&x| riga[x].r() < 128).collect();
        let centro = (nere[0] + nere.last().unwrap()) as f64 / 2.0 / lp as f64;
        assert!((centro - 0.5).abs() < 0.01, "centro a {centro}");
    }
}
