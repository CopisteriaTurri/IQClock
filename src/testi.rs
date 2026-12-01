//! Testi mostrati all'utente, in italiano e in inglese (#22).
//!
//! Ogni lingua è un valore della struct [`Testi`] (`testi/it.rs`, `testi/en.rs`).
//! Niente file di traduzione letti a runtime né dipendenze come `rust-i18n`: una
//! chiave mancante in una lingua è un campo mancante nella struct, cioè un
//! **errore di compilazione**, e la CI fallisce prima di qualsiasi test.
//!
//! - Testi fissi: `&'static str`.
//! - Testi con parametri o plurali: `fn(…) -> String`, con la regola della lingua
//!   (italiano e inglese: 1 / altri). Le misure arrivano già come numeri, così
//!   ogni lingua decide l'ordine delle parole.
//! - Non si traducono le righe PJL, gli OID SNMP, i nomi dei formati (A4, PDF…)
//!   né i comandi e le opzioni della riga di comando (`stampa`, `--rotolo`…).
//!
//! La lingua attiva è un atomico: la GUI si ridisegna a ogni fotogramma e legge
//! i testi da [`t`], quindi cambiarla ha effetto subito, senza riavviare. Restano
//! nella lingua di prima solo i testi già calcolati e conservati (per esempio gli
//! errori di stampa già registrati).

mod en;
mod it;

use std::sync::atomic::{AtomicU8, Ordering};

pub use en::EN;
pub use it::IT;

/// Lingue disponibili. Per aggiungerne una: una variante qui, un file in
/// `testi/` copiato da `en.rs` e una riga in [`Lingua::testi`] e in
/// [`Lingua::da_locale`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lingua {
    Italiano,
    Inglese,
}

impl Lingua {
    pub const TUTTE: [Lingua; 2] = [Lingua::Italiano, Lingua::Inglese];

    pub fn testi(self) -> &'static Testi {
        match self {
            Lingua::Italiano => &IT,
            Lingua::Inglese => &EN,
        }
    }

    /// Nome della lingua scritto in quella lingua, come nei menù di sistema.
    pub fn nome(self) -> &'static str {
        match self {
            Lingua::Italiano => "Italiano",
            Lingua::Inglese => "English",
        }
    }

    /// Codice usato nel file di configurazione.
    pub fn codice(self) -> &'static str {
        match self {
            Lingua::Italiano => "it",
            Lingua::Inglese => "en",
        }
    }

    /// Lingua per un locale di sistema (`it-IT`, `it_CH.UTF-8`, `en-US`…):
    /// l'italiano per `it*`, l'inglese per tutto il resto.
    pub fn da_locale(locale: &str) -> Lingua {
        let lingua = locale
            .split(['-', '_', '.', '@'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        match lingua.as_str() {
            "it" => Lingua::Italiano,
            _ => Lingua::Inglese,
        }
    }

    /// Lingua del sistema; senza un locale leggibile, l'inglese.
    pub fn di_sistema() -> Lingua {
        sys_locale::get_locale()
            .map(|l| Lingua::da_locale(&l))
            .unwrap_or(Lingua::Inglese)
    }
}

/// Scelta salvata nella configurazione: la lingua del sistema o una fissa.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SceltaLingua {
    #[default]
    Auto,
    Fissa(Lingua),
}

impl SceltaLingua {
    pub fn lingua(self) -> Lingua {
        match self {
            SceltaLingua::Auto => Lingua::di_sistema(),
            SceltaLingua::Fissa(l) => l,
        }
    }

    pub fn codice(self) -> &'static str {
        match self {
            SceltaLingua::Auto => "auto",
            SceltaLingua::Fissa(l) => l.codice(),
        }
    }

    /// `auto`, `it`, `en`; altro → `None` (la configurazione tiene il default).
    pub fn da_codice(codice: &str) -> Option<SceltaLingua> {
        let codice = codice.trim();
        if codice.eq_ignore_ascii_case("auto") {
            return Some(SceltaLingua::Auto);
        }
        Lingua::TUTTE
            .into_iter()
            .find(|l| l.codice().eq_ignore_ascii_case(codice))
            .map(SceltaLingua::Fissa)
    }
}

/// Lingua attiva. Parte dall'italiano, la lingua in cui è scritto il codice:
/// i test, che non la cambiano mai, confrontano i testi italiani.
static ATTIVA: AtomicU8 = AtomicU8::new(0);

pub fn imposta_lingua(lingua: Lingua) {
    let indice = Lingua::TUTTE.iter().position(|l| *l == lingua).unwrap_or(0);
    ATTIVA.store(indice as u8, Ordering::Relaxed);
}

pub fn lingua() -> Lingua {
    Lingua::TUTTE
        .get(ATTIVA.load(Ordering::Relaxed) as usize)
        .copied()
        .unwrap_or(Lingua::Italiano)
}

/// I testi nella lingua attiva.
pub fn t() -> &'static Testi {
    lingua().testi()
}

/// Tutti i testi dell'interfaccia, della riga di comando e dei messaggi d'errore.
pub struct Testi {
    // --- Riga di comando (main.rs) ---
    pub errore_cli: &'static str,
    pub uso: &'static str,
    #[cfg(target_os = "linux")]
    pub cartella_dati_non_trovata: &'static str,
    pub foto_non_salvata: fn(&str) -> String,
    pub icona_non_installata: fn(&str) -> String,
    pub manca_valore: fn(&str) -> String,
    pub rotolo_vuole: fn(&str) -> String,
    pub allinea_vuole: fn(&str) -> String,
    pub scala_vuole: fn(&str) -> String,
    pub distanza_vuole: &'static str,
    pub foglio_senza_nesting: &'static str,
    pub foglio_senza_allineamento: &'static str,
    pub nessun_file: &'static str,
    pub prn_un_file: &'static str,
    pub lettura_rotolo: &'static str,
    pub rotolo_non_dichiarato: &'static str,
    pub nesting_senza_allineamento: &'static str,
    pub ps_senza_lavorazione: fn(&str) -> String,
    pub scala_fuori_limiti: fn(&str, &str) -> String,
    pub composizione_fogli: &'static str,
    pub escluso_da_prn: fn(&str) -> String,
    pub nessun_foglio_da_scrivere: &'static str,
    pub primo_foglio: fn(usize, &str) -> String,
    pub fogli_inviati: fn(usize, usize, &str) -> String,
    pub cli_modello: fn(&str) -> String,
    pub cli_stato: fn(&str) -> String,
    pub cli_inchiostro: fn(&str, &str, &str) -> String,
    pub cli_carta: fn(&str, &str) -> String,
    pub cli_rotolo: fn(f64, &str) -> String,
    pub cli_rotolo_non_rilevato: &'static str,

    // --- Pannello delle impostazioni (gui.rs) ---
    pub impostazioni_di_stampa: &'static str,
    pub sezione_stampante: &'static str,
    pub sezione_carta: &'static str,
    pub sezione_allineamento: &'static str,
    pub sezione_nesting: &'static str,
    pub sezione_colore: &'static str,
    pub sezione_taglierina: &'static str,
    pub sezione_finitura: &'static str,
    pub sezione_copie: &'static str,
    pub sezione_scala: &'static str,
    pub aggiorna_stato: &'static str,
    pub ingresso_rotolo: &'static str,
    pub dalla_stampante: &'static str,
    pub personalizzato: &'static str,
    pub suggerimento_formato_foglio: &'static str,
    pub verticale: &'static str,
    pub orizzontale: &'static str,
    pub misure_lette_dalla_stampante: &'static str,
    pub misure_foglio_non_dichiarate: &'static str,
    pub adatta_area_stampabile: &'static str,
    pub suggerimento_adatta: &'static str,
    pub area_utile: fn(f64, f64) -> String,
    pub adattamento_non_per_formati: &'static str,
    pub suggerimento_rotolo_manuale: &'static str,
    pub rotolo_rilevato: fn(&str, f64) -> String,
    pub rotolo_non_rilevato_ingresso: &'static str,
    pub rotolo_non_rilevato: &'static str,
    pub suggerimento_allineamento: &'static str,
    pub allineamento_ps: &'static str,
    pub allineamento_con_nesting: &'static str,
    pub allineamento_con_foglio: &'static str,
    pub margine: &'static str,
    pub suggerimento_margine: &'static str,
    pub nesting: &'static str,
    pub suggerimento_nesting: &'static str,
    pub nesting_con_foglio: &'static str,
    pub ruota_pezzi: &'static str,
    pub suggerimento_ruota_pezzi: &'static str,
    pub distanza: &'static str,
    pub suggerimento_distanza_pezzi: &'static str,
    pub copie_per_pezzo: &'static str,
    pub suggerimento_copie_per_pezzo: &'static str,
    pub nessun_pdf_o_immagine: &'static str,
    pub nome_e_copie: fn(&str, u32) -> String,
    pub colore: &'static str,
    pub scala_di_grigi: &'static str,
    pub taglierina_stampante: &'static str,
    pub si: &'static str,
    pub no: &'static str,
    pub suggerimento_taglierina: &'static str,
    pub cornice_di_taglio: &'static str,
    pub suggerimento_cornice: &'static str,
    pub suggerimento_distanza_cornice: &'static str,
    pub spessore: &'static str,
    pub suggerimento_spessore: &'static str,
    pub cornice_ps: &'static str,
    pub scala_ps: &'static str,
    pub originale: &'static str,
    pub formato: &'static str,
    pub percentuale: &'static str,
    pub misura: &'static str,
    pub blocca_proporzioni: &'static str,
    pub esce: fn(f64, f64, &str) -> String,
    pub esce_senza_misure: &'static str,
    pub avanzate: &'static str,
    pub lingua: &'static str,
    pub lingua_di_sistema: &'static str,
    pub avvisa_sotto: &'static str,
    pub suggerimento_soglia_dpi: &'static str,
    pub righe_pjl: &'static str,
    pub intestazione_mandata: &'static str,
    pub salva_prn: &'static str,
    pub filtro_prn: &'static str,
    pub salvataggio_non_riuscito: fn(&str) -> String,
    pub stampa: &'static str,
    pub file_da_stampare: fn(usize) -> String,
    pub totale: fn(&str) -> String,

    // --- Attesa del foglio singolo (gui.rs) ---
    pub foglio_troppo_piccolo: fn(f64, f64, f64, f64) -> String,
    pub foglio_caricato: &'static str,
    pub manuale_non_dichiarato: &'static str,
    pub in_attesa_del_foglio: fn(&str) -> String,
    pub controllo_ancora: fn(&str, u64) -> String,

    // --- Miniature (gui.rs) ---
    pub vettoriale: &'static str,
    pub vettoriale_finora: fn(usize) -> String,
    pub inviato: &'static str,
    pub errore_dettagli: &'static str,
    pub rimuovi: &'static str,
    pub aggiungi_file: &'static str,
    pub apri_file: &'static str,
    pub filtro_stampabili: &'static str,

    // --- Anteprima (gui.rs, vista.rs) ---
    pub trascina_qui: &'static str,
    pub mostrate: fn(usize) -> String,
    pub pagina_fuori_rotolo: &'static str,
    pub ruota_per_entrare: &'static str,
    pub ruota_per_risparmiare: &'static str,
    pub ruotate_da_iqclock: &'static str,
    pub dpi_solo_prime_pagine: fn(usize) -> String,
    pub dall_ingresso_manuale: fn(&str) -> String,
    pub riduzione_pagina: fn(usize, f64) -> String,
    pub pagina_senza_misura: fn(usize) -> String,
    pub adattamento_rispetto_alla_scala: fn(&str) -> String,
    pub adattamento_non_supportato: &'static str,
    pub foglio_minimo: fn(f64, f64, f64, f64) -> String,
    pub riduci: &'static str,
    pub suggerimento_zoom_adatta: &'static str,
    pub suggerimento_ingrandisci: &'static str,
    pub trascina_rilascia: &'static str,
    pub chiudi: &'static str,

    // --- Nesting (gui.rs) ---
    pub non_annidabili: fn(usize) -> String,
    pub aggiungi_per_nesting: &'static str,
    pub nessun_pezzo_entra: fn(f64, usize) -> String,
    pub riepilogo_nesting: fn(usize, f64, f64) -> String,
    pub non_entrano_nel_rotolo: fn(usize) -> String,
    pub copia_di: fn(&str, u32, u32) -> String,

    // --- Conferma della larghezza del rotolo (gui.rs) ---
    pub larghezza_del_rotolo: &'static str,
    pub conferma_rotolo_nesting: fn(f64) -> String,
    pub conferma_rotolo_allineamento: fn(f64) -> String,
    pub stampa_su: fn(f64) -> String,
    pub annulla: &'static str,

    // --- Stato della stampante (stato.rs) ---
    pub ingresso_offline: &'static str,
    pub ingresso_vuoto: &'static str,
    pub ingresso_pronto: &'static str,
    pub ingresso_in_uso: &'static str,
    pub ingresso_non_disponibile: &'static str,
    pub restano_m: fn(f64) -> String,
    pub restano_mm: fn(f64) -> String,
    pub stampante_pronta: &'static str,
    pub stampante_in_stampa: &'static str,
    pub stampante_in_riscaldamento: &'static str,
    pub stampante_ferma: &'static str,
    pub stato_sconosciuto: &'static str,
    pub con_avvisi: fn(&str) -> String,
    pub con_errore: fn(&str) -> String,
    pub ciano: &'static str,
    pub magenta: &'static str,
    pub giallo: &'static str,
    pub nero_opaco: &'static str,
    pub grigio: &'static str,
    pub nero_fotografico: &'static str,

    // --- Carta e allineamento (pjl.rs, impagina.rs, foglio.rs) ---
    pub come_da_stampante: &'static str,
    pub automatico: &'static str,
    pub rotolo_1: &'static str,
    pub rotolo_2: &'static str,
    pub foglio_singolo: &'static str,
    pub sinistra: &'static str,
    pub centro: &'static str,
    pub destra: &'static str,
    pub foglio_dalla_stampante: fn(f64, f64) -> String,
    pub foglio_iso: fn(&str, bool) -> String,

    // --- File e risoluzione (file.rs) ---
    pub dpi_presunti: fn(&str) -> String,
    pub dpi_del_file_presunti: fn(&str) -> String,
    pub sotto_soglia: fn(f64) -> String,
    pub avviso_dpi: fn(&str, f64) -> String,
    pub formato_non_supportato: &'static str,
    pub pagine: fn(usize) -> String,
    pub pdf_illeggibile: fn(&str) -> String,
    pub apertura: &'static str,
    pub cifrato_serve_password: &'static str,
    pub misure_ignote: &'static str,

    // --- Errori della preparazione e dell'invio ---
    pub apertura_pdf: &'static str,
    pub pdf_cifrato_impaginazione: &'static str,
    pub scrittura_pdf_impaginato: &'static str,
    pub scrittura_pdf_ridimensionato: &'static str,
    pub pdf_cifrato_pagine_illeggibili: &'static str,
    pub pdf_cifrato_cambierebbero: fn(usize) -> String,
    pub scrittura_foglio_annidato: &'static str,
    pub dimensioni_immagine: &'static str,
    pub apertura_tiff: &'static str,
    pub lettura_pagine_tiff: &'static str,
    pub tiff_multipagina_adattamento: &'static str,
    pub tiff_multipagina_ricomposizione: &'static str,
    pub apertura_pdf_da_annidare: &'static str,
    pub pdf_cifrato_nesting: &'static str,
    pub pagina_ruotata_nesting: fn(i64) -> String,
    pub pagina_senza_misure: &'static str,
    pub lettura_di: fn(&str) -> String,
    pub scrittura_tiff: &'static str,
    pub indirizzo_non_valido: fn(&str) -> String,
    pub nessun_indirizzo: fn(&str) -> String,
    pub stampante_non_raggiungibile: fn(&str) -> String,
    pub preparazione_file: &'static str,
    pub invio_interrotto: &'static str,
    pub documento_sconosciuto_nesting: fn(u64) -> String,
    pub pagina_nesting_senza_misure: fn(usize) -> String,
    pub pagina_assente_nel_pdf: fn(usize) -> String,
    pub jpeg_troncato: &'static str,
    pub non_jpeg: &'static str,
    pub jpeg_senza_sof: &'static str,
    pub sof_troncata: &'static str,
    pub jpeg_senza_dimensioni: &'static str,
    pub tiff_oltre_4_gb: &'static str,
    pub snmp_troncata: &'static str,
    pub ber_lunghezza_non_valida: &'static str,
    pub ber_tag_inatteso: fn(u8, u8) -> String,
    pub snmp_altra_richiesta: &'static str,
    pub snmp_errore: fn(i64) -> String,
    pub nessuna_risposta_snmp: &'static str,

    // --- Anteprime e pdfium (anteprima.rs) ---
    pub thread_anteprime_terminato: &'static str,
    pub verifica_tiff_non_riuscita: fn(&str) -> String,
    #[cfg_attr(not(feature = "pdfium-incluso"), allow(dead_code))]
    pub estrazione_pdfium_non_riuscita: fn(&str) -> String,
    #[cfg(feature = "pdfium-incluso")]
    pub cartella_cache_non_trovata: &'static str,
    pub pdfium_mancante: fn(&str) -> String,
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn lingua_dal_locale() {
        assert_eq!(Lingua::da_locale("it-IT"), Lingua::Italiano);
        assert_eq!(Lingua::da_locale("it_CH.UTF-8"), Lingua::Italiano);
        assert_eq!(Lingua::da_locale("IT"), Lingua::Italiano);
        assert_eq!(Lingua::da_locale("en-US"), Lingua::Inglese);
        assert_eq!(Lingua::da_locale("de-DE"), Lingua::Inglese);
        assert_eq!(Lingua::da_locale(""), Lingua::Inglese);
        // Solo il codice della lingua conta: "itx" non è italiano.
        assert_eq!(Lingua::da_locale("itx-IT"), Lingua::Inglese);
    }

    #[test]
    fn scelta_lingua_dal_codice() {
        assert_eq!(SceltaLingua::da_codice("auto"), Some(SceltaLingua::Auto));
        assert_eq!(
            SceltaLingua::da_codice(" EN "),
            Some(SceltaLingua::Fissa(Lingua::Inglese))
        );
        assert_eq!(
            SceltaLingua::da_codice("it"),
            Some(SceltaLingua::Fissa(Lingua::Italiano))
        );
        assert_eq!(SceltaLingua::da_codice("klingon"), None);
        for s in [
            SceltaLingua::Auto,
            SceltaLingua::Fissa(Lingua::Italiano),
            SceltaLingua::Fissa(Lingua::Inglese),
        ] {
            assert_eq!(SceltaLingua::da_codice(s.codice()), Some(s));
        }
    }

    /// La lingua attiva parte dall'italiano: gli altri test ci contano.
    #[test]
    fn italiano_di_partenza() {
        assert!(std::ptr::eq(t(), &IT));
    }

    #[test]
    fn plurali() {
        for (testi, uno, due) in [(&IT, "1 pagina", "2 pagine"), (&EN, "1 page", "2 pages")] {
            assert_eq!((testi.pagine)(1), uno);
            assert_eq!((testi.pagine)(2), due);
        }
        assert_eq!((IT.file_da_stampare)(3), "3 file da stampare");
        assert_eq!((EN.file_da_stampare)(3), "3 files to print");
        assert_eq!((EN.nome_e_copie)("a.pdf", 1), "a.pdf: 1 copy");
        assert_eq!((EN.nome_e_copie)("a.pdf", 2), "a.pdf: 2 copies");
        assert_eq!((IT.nome_e_copie)("a.pdf", 1), "a.pdf: 1 copia");
        assert_eq!(
            (IT.non_annidabili)(1),
            "1 documento non annidabile: parte da solo"
        );
        assert_eq!(
            (EN.non_annidabili)(2),
            "2 documents can't be nested: they print on their own"
        );
        assert_eq!(
            (IT.pdf_cifrato_cambierebbero)(1),
            "PDF cifrato: non si può ridimensionare (1 pagina cambierebbe misura); scegli originale"
        );
        assert_eq!(
            (IT.pdf_cifrato_cambierebbero)(2),
            "PDF cifrato: non si può ridimensionare (2 pagine cambierebbero misura); scegli originale"
        );
    }

    /// Ogni testo con parametri produce qualcosa in tutte e due le lingue e usa
    /// i parametri ricevuti.
    #[test]
    fn testi_con_parametri_non_vuoti() {
        for testi in [&IT, &EN] {
            let tutti: Vec<String> = vec![
                (testi.icona_non_installata)("X1"),
                (testi.manca_valore)("X1"),
                (testi.rotolo_vuole)("X1"),
                (testi.allinea_vuole)("X1"),
                (testi.scala_vuole)("X1"),
                (testi.ps_senza_lavorazione)("X1"),
                (testi.scala_fuori_limiti)("X1", "X1"),
                (testi.escluso_da_prn)("X1"),
                (testi.primo_foglio)(1, "X1"),
                (testi.fogli_inviati)(1, 1, "X1"),
                (testi.cli_modello)("X1"),
                (testi.cli_stato)("X1"),
                (testi.cli_inchiostro)("X1", "X1", "X1"),
                (testi.cli_carta)("X1", "X1"),
                (testi.cli_rotolo)(1.0, "X1"),
                (testi.area_utile)(1.0, 1.0),
                (testi.rotolo_rilevato)("X1", 1.0),
                (testi.nome_e_copie)("X1", 1),
                (testi.esce)(1.0, 1.0, " (X1)"),
                (testi.salvataggio_non_riuscito)("X1"),
                (testi.file_da_stampare)(1),
                (testi.totale)("X1"),
                (testi.foglio_troppo_piccolo)(1.0, 1.0, 1.0, 1.0),
                (testi.in_attesa_del_foglio)("X1"),
                (testi.controllo_ancora)("X1", 1),
                (testi.vettoriale_finora)(1),
                (testi.mostrate)(1),
                (testi.dpi_solo_prime_pagine)(1),
                (testi.dall_ingresso_manuale)("X1"),
                (testi.riduzione_pagina)(1, 1.0),
                (testi.pagina_senza_misura)(1),
                (testi.adattamento_rispetto_alla_scala)("X1"),
                (testi.foglio_minimo)(1.0, 1.0, 1.0, 1.0),
                (testi.non_annidabili)(1),
                (testi.nessun_pezzo_entra)(1.0, 1),
                (testi.riepilogo_nesting)(1, 1.0, 1.0),
                (testi.non_entrano_nel_rotolo)(1),
                (testi.copia_di)("X1", 1, 1),
                (testi.conferma_rotolo_nesting)(1.0),
                (testi.conferma_rotolo_allineamento)(1.0),
                (testi.stampa_su)(1.0),
                (testi.restano_m)(1.0),
                (testi.restano_mm)(1.0),
                (testi.con_avvisi)("X1"),
                (testi.con_errore)("X1"),
                (testi.foglio_dalla_stampante)(1.0, 1.0),
                (testi.foglio_iso)("X1", true),
                (testi.foglio_iso)("X1", false),
                (testi.dpi_presunti)("X1"),
                (testi.dpi_del_file_presunti)("X1"),
                (testi.sotto_soglia)(1.0),
                (testi.avviso_dpi)("X1", 1.0),
                (testi.pagine)(1),
                (testi.pdf_illeggibile)("X1"),
                (testi.pdf_cifrato_cambierebbero)(1),
                (testi.pagina_ruotata_nesting)(1),
                (testi.lettura_di)("X1"),
                (testi.indirizzo_non_valido)("X1"),
                (testi.nessun_indirizzo)("X1"),
                (testi.stampante_non_raggiungibile)("X1"),
                (testi.verifica_tiff_non_riuscita)("X1"),
                (testi.estrazione_pdfium_non_riuscita)("X1"),
                (testi.pdfium_mancante)("X1"),
            ];
            for testo in tutti {
                assert!(
                    testo.contains("X1") || testo.contains('1'),
                    "parametro perso: {testo:?}"
                );
                assert!(testo.trim().len() > 2, "testo vuoto: {testo:?}");
            }
        }
    }

    /// I testi fissi non sono vuoti e le due lingue non sono la stessa copia.
    #[test]
    fn lingue_diverse() {
        assert_ne!(IT.stampa, EN.stampa);
        assert_ne!(IT.uso, EN.uso);
        assert!(!EN.uso.is_empty() && !IT.uso.is_empty());
        // I comandi della riga di comando non si traducono.
        for testi in [&IT, &EN] {
            for comando in ["iqclock stampa", "--rotolo", "--allinea", "iqclock stato"] {
                assert!(testi.uso.contains(comando), "{comando} manca in USO");
            }
        }
    }
}
