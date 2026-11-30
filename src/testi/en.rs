//! English texts. To add a language, copy this file, translate the strings and
//! follow the steps in the README ("Aggiungere una lingua").

use super::Testi;

pub static EN: Testi = Testi {
    // --- Command line ---
    errore_cli: "Error",
    uso: "\
Without arguments (or with some files) opens the window. From the command line:
  iqclock stampa FILE... [--host IP] [--copie N] [--rotolo 1|2|auto|foglio] [--grigi] [--prn OUT]
                 [--allinea sinistra|centro|destra] [--larghezza-rotolo MM] [--margine MM]
                 [--scala A3|50%|500x700|500x700!] [--cornice]
                 [--nesting] [--distanza MM] [--senza-rotazione]
      stampa = print, --copie = copies, --rotolo = roll (foglio = single sheet),
      --grigi = grayscale, --allinea = align (left|center|right), --larghezza-rotolo =
      roll width, --margine = margin, --scala = scale, --cornice = cut frame,
      --distanza = spacing, --senza-rotazione = don't rotate.
      With --allinea centro/destra, or with --nesting, the roll width is read from the
      printer (SNMP); --larghezza-rotolo sets it by hand.
      --scala 500x700 keeps the proportions, 500x700! stretches.
      --cornice adds the cut line (distance and thickness from the configuration).
      --nesting puts several files on the same sheet (PDF and images): one job per sheet,
      spacing between pieces in mm, pieces rotated to fit the roll (--senza-rotazione
      leaves them as they are). With --prn only the first sheet is written.
      --rotolo foglio prints on a single sheet from the manual feed: the file keeps
      its size, with no alignment and no nesting.
  iqclock stato [--host IP]         (printer status)
  iqclock snmp OID [--host IP]      (diagnostics: lists the entries under OID)",
    #[cfg(target_os = "linux")]
    cartella_dati_non_trovata: "user data directory not found",
    foto_non_salvata: |e| format!("screenshot could not be saved: {e}"),
    icona_non_installata: |e| format!("desktop icon not installed: {e}"),
    manca_valore: |nome| format!("missing value for {nome}"),
    rotolo_vuole: |a| format!("--rotolo takes 1, 2, auto or foglio (not {a})"),
    allinea_vuole: |a| format!("--allinea takes sinistra, centro or destra (not {a})"),
    scala_vuole: |s| format!("--scala takes A0..A4, 50% or 500x700 (not {s})"),
    distanza_vuole: "--distanza takes a number of mm greater than or equal to 0",
    foglio_senza_nesting: "warning: with --rotolo foglio nesting does not apply",
    foglio_senza_allineamento: "warning: with --rotolo foglio alignment does not apply",
    nessun_file: "no files to print",
    prn_un_file: "--prn takes a single file (with --nesting it writes the first sheet)",
    lettura_rotolo: "reading the roll from the printer",
    rotolo_non_dichiarato: "the printer does not report the roll width: set it with --larghezza-rotolo MM",
    nesting_senza_allineamento: "warning: with --nesting alignment does not apply",
    ps_senza_lavorazione: |f| {
        format!("warning: {f} is PostScript/HP-GL/2, scale and frame do not apply")
    },
    scala_fuori_limiti: |f, s| {
        format!("{f}: scale {s} is out of range (from 1% to 1000% of the original size)")
    },
    composizione_fogli: "composing the sheets",
    escluso_da_prn: |f| {
        format!("warning: {f} is left out of nesting and won't be written with --prn")
    },
    nessun_foglio_da_scrivere: "no sheet to write: no document fit in the nesting",
    primo_foglio: |n, out| {
        if n == 1 {
            format!("first sheet (1 document) → {out}")
        } else {
            format!("first sheet ({n} documents) → {out}")
        }
    },
    fogli_inviati: |fogli, pezzi, dest| {
        let fogli = if fogli == 1 {
            "1 sheet".to_string()
        } else {
            format!("{fogli} sheets")
        };
        let pezzi = if pezzi == 1 {
            "1 piece".to_string()
        } else {
            format!("{pezzi} pieces")
        };
        format!("{fogli}, {pezzi} → {dest}")
    },
    cli_modello: |m| format!("Model:    {m}"),
    cli_stato: |s| format!("Status:   {s}"),
    cli_inchiostro: |p, colore, nome| format!("Ink {p}  {colore} {nome}"),
    cli_carta: |nome, stato| format!("Paper:    {nome} — {stato}"),
    cli_rotolo: |mm, nome| format!("Roll:     {mm:.0} mm (detected from {nome})"),
    cli_rotolo_non_rilevato: "Roll:     not detected (the roll input does not report its width, or SNMP is unreachable)",

    // --- Settings panel ---
    impostazioni_di_stampa: "Print settings",
    sezione_stampante: "PRINTER",
    sezione_carta: "PAPER",
    sezione_allineamento: "ALIGNMENT",
    sezione_nesting: "NESTING",
    sezione_colore: "COLOR",
    sezione_taglierina: "CUTTER",
    sezione_finitura: "FINISHING",
    sezione_copie: "COPIES",
    sezione_scala: "SCALE",
    aggiorna_stato: "Refresh status",
    ingresso_rotolo: "Roll",
    dalla_stampante: "From the printer",
    personalizzato: "Custom",
    suggerimento_formato_foglio: "Size of the loaded sheet: the preview draws it and warns if the page does not fit",
    verticale: "Portrait",
    orizzontale: "Landscape",
    misure_lette_dalla_stampante: "Size read from the printer: update it with Refresh status",
    misure_foglio_non_dichiarate: "The printer does not report the sheet size: the preview uses the last known size",
    adatta_area_stampabile: "Fit to printable area",
    suggerimento_adatta: "Shrinks only the pages that are too large, keeping the proportions. Reserves 5 mm per side and 22 mm on the leading edge; the drawing scale changes",
    area_utile: |corto, lungo| format!("Printable area: {corto:.0} × {lungo:.0} mm"),
    adattamento_non_per_formati: "PostScript, HP-GL/2 and multi-page TIFF can't be fitted",
    suggerimento_rotolo_manuale: "Manual fallback: used only if the printer does not say which roll is loaded",
    rotolo_rilevato: |nome, mm| format!("Roll detected ({nome}): {mm:.0} mm — preview uses it"),
    rotolo_non_rilevato_ingresso: "Roll not detected (its input does not report the width): using the manual fallback",
    rotolo_non_rilevato: "Roll not detected: using the manual fallback",
    suggerimento_allineamento: "Position on the roll of content narrower than the paper. With Center and Right IQClock sends a page as wide as the roll minus the margins, and rotates it itself when that saves paper",
    allineamento_ps: "PostScript and HP-GL/2 are sent as they are: alignment does not apply",
    allineamento_con_nesting: "Nesting is on: alignment does not apply",
    allineamento_con_foglio: "Alignment does not apply to single sheets",
    margine: "Margin",
    suggerimento_margine: "Non-printable border per side: the page sent is as wide as the roll minus this margin on both sides",
    nesting: "Nesting",
    suggerimento_nesting: "Puts several files on the same sheet, one job per sheet; PostScript and HP-GL/2 print on their own",
    nesting_con_foglio: "Nesting does not apply to single sheets",
    ruota_pezzi: "Rotate pieces",
    suggerimento_ruota_pezzi: "Lying down, the long side runs along the roll: uses less paper",
    distanza: "Spacing",
    suggerimento_distanza_pezzi: "Space between pieces and between rows",
    copie_per_pezzo: "Copies per piece",
    suggerimento_copie_per_pezzo: "How many times each file goes on the sheets: the preview updates",
    nessun_pdf_o_immagine: "No PDF or image in the queue",
    nome_e_copie: |nome, n| {
        if n == 1 {
            format!("{nome}: 1 copy")
        } else {
            format!("{nome}: {n} copies")
        }
    },
    colore: "Color",
    scala_di_grigi: "Grayscale",
    taglierina_stampante: "Printer",
    si: "Yes",
    no: "No",
    suggerimento_taglierina: "CUTTER is not in the PJL manual: check that the T2600 honors it",
    cornice_di_taglio: "Cut frame",
    suggerimento_cornice: "Solid line around the content: the sheet grows by spacing plus thickness per side",
    suggerimento_distanza_cornice: "From the line to the edge of the content",
    spessore: "Thickness",
    suggerimento_spessore: "Thickness of the printed line",
    cornice_ps: "PostScript and HP-GL/2 are sent as they are: the frame does not apply",
    scala_ps: "PostScript and HP-GL/2 are sent as they are: scaling does not apply",
    originale: "Original",
    formato: "Paper size",
    percentuale: "Percentage",
    misura: "Size",
    blocca_proporzioni: "Lock proportions",
    esce: |l, a, iso| format!("Output: {l:.0} × {a:.0} mm{iso}"),
    esce_senza_misure: "Output: size unknown",
    avanzate: "Advanced",
    lingua: "Language",
    lingua_di_sistema: "System",
    avvisa_sotto: "Warn below",
    suggerimento_soglia_dpi: "Below this effective DPI the thumbnail and the preview warn; printing is not blocked",
    righe_pjl: "Extra @PJL lines:",
    intestazione_mandata: "Header that will be sent:",
    salva_prn: "Save as .prn…",
    filtro_prn: "Print files",
    salvataggio_non_riuscito: |e| format!("Save failed: {e}"),
    stampa: "Print",
    file_da_stampare: |n| {
        if n == 1 {
            "1 file to print".to_string()
        } else {
            format!("{n} files to print")
        }
    },
    totale: |formati| format!("Total: {formati}"),

    // --- Waiting for the single sheet ---
    foglio_troppo_piccolo: |l, a, min_corto, min_lungo| {
        format!(
            "Sheet too small: it is {l:.0} × {a:.0} mm, the printer wants at least \
             {min_corto:.0} × {min_lungo:.0} mm"
        )
    },
    foglio_caricato: "Sheet loaded",
    manuale_non_dichiarato: "manual feed not reported",
    in_attesa_del_foglio: |stato| format!("Waiting for the sheet — {stato}"),
    controllo_ancora: |testo, s| format!("{testo} (checking for {s} more s)"),

    // --- Thumbnails ---
    vettoriale: "vector",
    vettoriale_finora: |n| format!("vector so far (first {n} pages)"),
    inviato: "sent",
    errore_dettagli: "error (hover for details)",
    rimuovi: "Remove",
    aggiungi_file: "+ Add files…",
    apri_file: "Open files to print",
    filtro_stampabili: "Printable",

    // --- Preview ---
    trascina_qui: "Drop PDF, PNG, PostScript, TIFF, JPEG or HP-GL/2 files here",
    mostrate: |n| format!(" ({n} shown)"),
    pagina_fuori_rotolo: "Warning: a page does not fit the roll, the printer will shrink or crop it",
    ruota_per_entrare: "The printer will rotate the marked pages by 90° to fit them on the roll",
    ruota_per_risparmiare: "The printer will rotate the marked pages by 90° to save paper",
    ruotate_da_iqclock: "IQClock rotated the marked pages by 90° before aligning them, as the printer would",
    dpi_solo_prime_pagine: |n| format!("Resolution measured only on the first {n} pages"),
    dall_ingresso_manuale: |foglio| format!("{foglio} from the manual feed"),
    riduzione_pagina: |n, p| format!("p. {n}: {p:.1}%"),
    pagina_senza_misura: |n| format!("p. {n}: size unknown"),
    adattamento_rispetto_alla_scala: |p| format!("Fit relative to the chosen scale — {p}"),
    adattamento_non_supportato: "Fitting is not supported for this document",
    foglio_minimo: |l, a, min_l, min_a| {
        format!(
            "Warning: the {l:.0} × {a:.0} mm page needs a sheet of at least {min_l:.0} × {min_a:.0} mm \
             (22 mm on the leading edge and 5 mm at the sides): the printer will ask to load it"
        )
    },
    riduci: "Zoom out",
    suggerimento_zoom_adatta: "Back to «Fit» (also by double-clicking the preview)",
    suggerimento_ingrandisci: "Zoom in (also with the mouse wheel; drag to move around)",
    trascina_rilascia: "Drop to add",
    chiudi: "Close",

    // --- Nesting ---
    non_annidabili: |n| {
        if n == 1 {
            "1 document can't be nested: it prints on its own".to_string()
        } else {
            format!("{n} documents can't be nested: they print on their own")
        }
    },
    aggiungi_per_nesting: "Add PDFs or images to see the nesting",
    nessun_pezzo_entra: |mm, n| {
        let parte = if n == 1 {
            "1 document prints on its own".to_string()
        } else {
            format!("{n} documents print on their own")
        };
        format!("No piece fits the {mm:.0} mm roll\n{parte}")
    },
    riepilogo_nesting: |pezzi, con, senza| {
        let pezzi = if pezzi == 1 {
            "1 piece".to_string()
        } else {
            format!("{pezzi} pieces")
        };
        format!("{pezzi}, {con:.2} m of paper (instead of {senza:.2} m without nesting)")
    },
    non_entrano_nel_rotolo: |n| {
        if n == 1 {
            "1 document does not fit the roll: it prints on its own".to_string()
        } else {
            format!("{n} documents do not fit the roll: they print on their own")
        }
    },
    copia_di: |nome, n, di| format!("{nome} · copy {n} of {di}"),

    // --- Roll width confirmation ---
    larghezza_del_rotolo: "Roll width",
    conferma_rotolo_nesting: |mm| {
        format!(
            "The printer did not report the roll width: IQClock lays out the sheets \
             on {mm:.0} mm, chosen by hand. If that is wrong the pieces won't fit or the printer will crop them."
        )
    },
    conferma_rotolo_allineamento: |mm| {
        format!(
            "The printer did not report the roll width: IQClock aligns the pages on \
             {mm:.0} mm, chosen by hand. If that is wrong, the printer will shrink or crop them."
        )
    },
    stampa_su: |mm| format!("Print on {mm:.0} mm"),
    annulla: "Cancel",

    // --- Printer status ---
    ingresso_offline: "offline",
    ingresso_vuoto: "empty / needs loading",
    ingresso_pronto: "ready",
    ingresso_in_uso: "in use",
    ingresso_non_disponibile: "unavailable",
    restano_m: |m| format!("{m:.1} m left"),
    restano_mm: |mm| format!("{mm:.0} mm left"),
    stampante_pronta: "ready",
    stampante_in_stampa: "printing",
    stampante_in_riscaldamento: "warming up",
    stampante_ferma: "stopped (error)",
    stato_sconosciuto: "unknown status",
    con_avvisi: |s| format!("{s} — with warnings"),
    con_errore: |s| format!("{s} — error"),
    ciano: "Cyan",
    magenta: "Magenta",
    giallo: "Yellow",
    nero_opaco: "Matte black",
    grigio: "Gray",
    nero_fotografico: "Photo black",

    // --- Paper and alignment ---
    come_da_stampante: "As set on the printer",
    automatico: "Automatic",
    rotolo_1: "Roll 1",
    rotolo_2: "Roll 2",
    foglio_singolo: "Single sheet",
    sinistra: "Left",
    centro: "Center",
    destra: "Right",
    foglio_dalla_stampante: |l, a| format!("From the printer: {l:.0} × {a:.0} mm"),
    foglio_iso: |f, verticale| format!("{f} {}", if verticale { "portrait" } else { "landscape" }),

    // --- Files and resolution ---
    dpi_presunti: |dpi| format!("{dpi} dpi (assumed)"),
    dpi_del_file_presunti: |dpi| format!("≈ {dpi} (file DPI assumed)"),
    sotto_soglia: |soglia| format!(" — below {soglia}"),
    avviso_dpi: |dpi, soglia| {
        format!("Warning: resolution {dpi} dpi, below the threshold of {soglia}")
    },
    formato_non_supportato: "unsupported format (PDF, PNG, PS, TIFF, JPEG or HP-GL/2 needed)",
    pagine: |n| {
        if n == 1 {
            "1 page".to_string()
        } else {
            format!("{n} pages")
        }
    },
    pdf_illeggibile: |e| format!("unreadable PDF: {e}"),
    apertura: "opening",
    cifrato_serve_password: "encrypted (password needed)",
    misure_ignote: "size unknown",

    // --- Preparation and sending errors ---
    apertura_pdf: "opening the PDF",
    pdf_cifrato_impaginazione: "encrypted PDF: can't be laid out (choose left alignment)",
    scrittura_pdf_impaginato: "writing the laid-out PDF",
    scrittura_pdf_ridimensionato: "writing the resized PDF",
    pdf_cifrato_pagine_illeggibili: "encrypted PDF: can't be resized (pages unreadable); choose original",
    pdf_cifrato_cambierebbero: |n| {
        if n == 1 {
            "encrypted PDF: can't be resized (1 page would change size); choose original"
                .to_string()
        } else {
            format!(
                "encrypted PDF: can't be resized ({n} pages would change size); choose original"
            )
        }
    },
    scrittura_foglio_annidato: "writing the nested sheet",
    dimensioni_immagine: "image size",
    apertura_tiff: "opening the TIFF",
    lettura_pagine_tiff: "reading the TIFF pages",
    tiff_multipagina_adattamento: "multi-page TIFF: fitting to the sheet is not supported; split the pages or turn fitting off",
    tiff_multipagina_ricomposizione: "multi-page TIFF: frame and raster recomposition are not supported; no page processed",
    apertura_pdf_da_annidare: "opening the PDF to nest",
    pdf_cifrato_nesting: "encrypted PDF: can't be nested",
    pagina_ruotata_nesting: |gradi| format!("page rotated by {gradi}°: can't be nested"),
    pagina_senza_misure: "page without size",
    lettura_di: |f| format!("reading {f}"),
    scrittura_tiff: "writing the TIFF",
    indirizzo_non_valido: |host| format!("invalid address: {host}"),
    nessun_indirizzo: |host| format!("no address for {host}"),
    stampante_non_raggiungibile: |indirizzo| format!("printer unreachable at {indirizzo}"),
    preparazione_file: "preparing the file",
    invio_interrotto: "sending interrupted",
    documento_sconosciuto_nesting: |id| format!("document {id} is unknown to nesting"),
    pagina_nesting_senza_misure: |n| format!("page {n} has no dimensions"),
    pagina_assente_nel_pdf: |n| format!("page {n} is missing from the PDF"),
    jpeg_troncato: "truncated JPEG",
    non_jpeg: "not a JPEG",
    jpeg_senza_sof: "JPEG has no SOF header",
    sof_troncata: "truncated SOF header",
    jpeg_senza_dimensioni: "JPEG has no dimensions",
    tiff_oltre_4_gb: "TIFF exceeds 4 GB",
    snmp_troncata: "truncated SNMP response",
    ber_lunghezza_non_valida: "invalid BER length",
    ber_tag_inatteso: |t, tag| format!("unexpected BER tag: got {t:#04x}, expected {tag:#04x}"),
    snmp_altra_richiesta: "SNMP response belongs to a different request",
    snmp_errore: |e| format!("SNMP error {e}"),
    nessuna_risposta_snmp: "no SNMP response (printer off or SNMP disabled?)",

    // --- Previews and pdfium ---
    thread_anteprime_terminato: "preview thread terminated",
    verifica_tiff_non_riuscita: |e| format!("TIFF check failed: {e}"),
    estrazione_pdfium_non_riuscita: |e| format!("pdfium extraction failed: {e}"),
    #[cfg(feature = "pdfium-incluso")]
    cartella_cache_non_trovata: "cache directory not found",
    pdfium_mancante: |lib| {
        format!("{lib} not found next to the executable: PDF preview unavailable")
    },
};
