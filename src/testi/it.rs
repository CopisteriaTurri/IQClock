//! Testi in italiano, la lingua in cui IQClock è nato.

use super::Testi;

pub static IT: Testi = Testi {
    // --- Riga di comando ---
    errore_cli: "Errore",
    uso: "\
Senza argomenti (o con dei file) apre l'interfaccia. Da riga di comando:
  iqclock stampa FILE... [--host IP] [--copie N] [--rotolo 1|2|auto|foglio] [--grigi] [--prn OUT]
                 [--allinea sinistra|centro|destra] [--larghezza-rotolo MM] [--margine MM]
                 [--scala A3|50%|500x700|500x700!] [--cornice]
                 [--nesting] [--distanza MM] [--senza-rotazione]
      Con --allinea centro/destra, o con --nesting, la larghezza del rotolo si legge dalla
      stampante (SNMP); --larghezza-rotolo la indica a mano.
      --scala 500x700 tiene le proporzioni, 500x700! deforma.
      --cornice aggiunge la linea di taglio (distanza e spessore dalla configurazione).
      --nesting mette più file sullo stesso foglio (PDF e immagini): un job per foglio,
      distanza tra i pezzi in mm e ruota i pezzi per stare nel rotolo (--senza-rotazione
      li lascia come sono). Con --prn scrive solo il primo foglio.
      --rotolo foglio stampa su foglio singolo dall'ingresso manuale: il file parte
      della sua misura, senza allineamento né nesting.
  iqclock stato [--host IP]
  iqclock snmp OID [--host IP]      (diagnostica: elenca le voci sotto OID)",
    #[cfg(target_os = "linux")]
    cartella_dati_non_trovata: "cartella dati utente non trovata",
    foto_non_salvata: |e| format!("foto non salvata: {e}"),
    icona_non_installata: |e| format!("icona per il desktop non installata: {e}"),
    manca_valore: |nome| format!("manca il valore di {nome}"),
    rotolo_vuole: |a| format!("--rotolo vuole 1, 2, auto o foglio (non {a})"),
    allinea_vuole: |a| format!("--allinea vuole sinistra, centro o destra (non {a})"),
    scala_vuole: |s| format!("--scala vuole A0..A4, 50% o 500x700 (non {s})"),
    distanza_vuole: "--distanza vuole un numero di mm maggiore o uguale a 0",
    foglio_senza_nesting: "attenzione: con --rotolo foglio il nesting non si applica",
    foglio_senza_allineamento: "attenzione: con --rotolo foglio l'allineamento non si applica",
    nessun_file: "nessun file da stampare",
    prn_un_file: "--prn accetta un solo file (con --nesting scrive il primo foglio)",
    lettura_rotolo: "lettura del rotolo dalla stampante",
    rotolo_non_dichiarato: "la stampante non dichiara la larghezza del rotolo: indicala con --larghezza-rotolo MM",
    nesting_senza_allineamento: "attenzione: con --nesting l'allineamento non si applica",
    ps_senza_lavorazione: |f| {
        format!("attenzione: {f} è PostScript/HP-GL/2, scala e cornice non si applicano")
    },
    scala_fuori_limiti: |f, s| {
        format!("{f}: la scala {s} supera i limiti (da 1% a 1000% della misura originale)")
    },
    composizione_fogli: "composizione dei fogli",
    escluso_da_prn: |f| {
        format!("attenzione: {f} è escluso dal nesting e non verrà scritto con --prn")
    },
    nessun_foglio_da_scrivere: "nessun foglio da scrivere: nessun documento è entrato nel nesting",
    primo_foglio: |n, out| {
        if n == 1 {
            format!("primo foglio (1 documento) → {out}")
        } else {
            format!("primo foglio ({n} documenti) → {out}")
        }
    },
    fogli_inviati: |fogli, pezzi, dest| {
        let fogli = if fogli == 1 {
            "1 foglio".to_string()
        } else {
            format!("{fogli} fogli")
        };
        let pezzi = if pezzi == 1 {
            "1 pezzo".to_string()
        } else {
            format!("{pezzi} pezzi")
        };
        format!("{fogli}, {pezzi} → {dest}")
    },
    cli_modello: |m| format!("Modello:  {m}"),
    cli_stato: |s| format!("Stato:    {s}"),
    cli_inchiostro: |p, colore, nome| format!("Inchiostro {p}  {colore} {nome}"),
    cli_carta: |nome, stato| format!("Carta:    {nome} — {stato}"),
    cli_rotolo: |mm, nome| format!("Rotolo:   {mm:.0} mm (rilevato da {nome})"),
    cli_rotolo_non_rilevato: "Rotolo:   non rilevato (l'ingresso del rotolo non dichiara la larghezza, o SNMP non raggiungibile)",

    // --- Pannello delle impostazioni ---
    impostazioni_di_stampa: "Impostazioni di stampa",
    sezione_stampante: "STAMPANTE",
    sezione_carta: "CARTA",
    sezione_allineamento: "ALLINEAMENTO",
    sezione_nesting: "NESTING",
    sezione_colore: "COLORE",
    sezione_taglierina: "TAGLIERINA",
    sezione_finitura: "FINITURA",
    sezione_copie: "COPIE",
    sezione_scala: "SCALA",
    aggiorna_stato: "Aggiorna stato",
    ingresso_rotolo: "Rotolo",
    dalla_stampante: "Dalla stampante",
    personalizzato: "Personalizzato",
    suggerimento_formato_foglio: "Formato del foglio caricato: l'anteprima lo disegna e avvisa se la pagina non entra",
    verticale: "Verticale",
    orizzontale: "Orizzontale",
    misure_lette_dalla_stampante: "Misure lette dalla stampante: aggiorna con Aggiorna stato",
    misure_foglio_non_dichiarate: "La stampante non dichiara le misure del foglio: l'anteprima usa l'ultimo formato noto",
    adatta_area_stampabile: "Adatta all'area stampabile",
    suggerimento_adatta: "Riduce solo le pagine troppo grandi, mantenendo le proporzioni. Riserva 5 mm per lato e 22 mm sul lato d'entrata; la scala del disegno cambia",
    area_utile: |corto, lungo| format!("Area utile: {corto:.0} × {lungo:.0} mm"),
    adattamento_non_per_formati: "PostScript, HP-GL/2 e TIFF multipagina non supportano l'adattamento",
    suggerimento_rotolo_manuale: "Fallback manuale: vale solo se la stampante non dice che rotolo ha caricato",
    rotolo_rilevato: |nome, mm| {
        format!("Rotolo rilevato ({nome}): {mm:.0} mm — anteprima su questo")
    },
    rotolo_non_rilevato_ingresso: "Rotolo non rilevato (il suo ingresso non dichiara la larghezza): uso il fallback manuale",
    rotolo_non_rilevato: "Rotolo non rilevato: uso il fallback manuale",
    suggerimento_allineamento: "Posizione sul rotolo del contenuto più stretto della carta. Con Centro e Destra IQClock manda una pagina larga quanto il rotolo meno i margini e la ruota da sé quando conviene",
    allineamento_ps: "PostScript e HP-GL/2 partono così come sono: l'allineamento non si applica",
    allineamento_con_nesting: "Nesting attivo: l'allineamento non si applica",
    allineamento_con_foglio: "Con il foglio singolo l'allineamento non si applica",
    margine: "Margine",
    suggerimento_margine: "Bordo non stampabile per lato: la pagina mandata è larga quanto il rotolo meno questo margine sui due lati",
    nesting: "Nesting",
    suggerimento_nesting: "Mette più file sullo stesso foglio, un job per foglio; PostScript e HP-GL/2 partono da soli",
    nesting_con_foglio: "Con il foglio singolo il nesting non si applica",
    ruota_pezzi: "Ruota i pezzi",
    suggerimento_ruota_pezzi: "Sdraiato il lato lungo va lungo il rotolo: consuma meno carta",
    distanza: "Distanza",
    suggerimento_distanza_pezzi: "Spazio tra i pezzi e tra le file",
    copie_per_pezzo: "Copie per pezzo",
    suggerimento_copie_per_pezzo: "Quante volte ogni file entra nei fogli: l'anteprima si aggiorna",
    nessun_pdf_o_immagine: "Nessun PDF o immagine in coda",
    nome_e_copie: |nome, n| {
        if n == 1 {
            format!("{nome}: 1 copia")
        } else {
            format!("{nome}: {n} copie")
        }
    },
    colore: "Colore",
    scala_di_grigi: "Scala di grigi",
    taglierina_stampante: "Stampante",
    si: "Sì",
    no: "No",
    suggerimento_taglierina: "CUTTER non è nel manuale PJL: verificare che la T2600 lo rispetti",
    cornice_di_taglio: "Cornice di taglio",
    suggerimento_cornice: "Linea continua attorno al contenuto: il foglio cresce di distanza più spessore per lato",
    suggerimento_distanza_cornice: "Dalla linea al bordo del contenuto",
    spessore: "Spessore",
    suggerimento_spessore: "Spessore della linea stampata",
    cornice_ps: "PostScript e HP-GL/2 partono così come sono: la cornice non si applica",
    scala_ps: "PostScript e HP-GL/2 partono così come sono: la scala non si applica",
    originale: "Originale",
    formato: "Formato",
    percentuale: "Percentuale",
    misura: "Misura",
    blocca_proporzioni: "Blocca proporzioni",
    esce: |l, a, iso| format!("Esce: {l:.0} × {a:.0} mm{iso}"),
    esce_senza_misure: "Esce: misure non note",
    avanzate: "Avanzate",
    lingua: "Lingua",
    lingua_di_sistema: "Del sistema",
    avvisa_sotto: "Avvisa sotto",
    suggerimento_soglia_dpi: "Sotto questi DPI effettivi la miniatura e l'anteprima avvisano; la stampa non viene bloccata",
    righe_pjl: "Righe @PJL aggiuntive:",
    intestazione_mandata: "Intestazione che verrà mandata:",
    salva_prn: "Salva come .prn…",
    filtro_prn: "File di stampa",
    salvataggio_non_riuscito: |e| format!("Salvataggio non riuscito: {e}"),
    stampa: "Stampa",
    file_da_stampare: |n| {
        if n == 1 {
            "1 file da stampare".to_string()
        } else {
            format!("{n} file da stampare")
        }
    },
    totale: |formati| format!("Totale: {formati}"),

    // --- Attesa del foglio singolo ---
    foglio_troppo_piccolo: |l, a, min_corto, min_lungo| {
        format!(
            "Foglio troppo piccolo: è {l:.0} × {a:.0} mm, la stampante ne vuole almeno \
             {min_corto:.0} × {min_lungo:.0} mm"
        )
    },
    foglio_caricato: "Foglio caricato",
    manuale_non_dichiarato: "ingresso manuale non dichiarato",
    in_attesa_del_foglio: |stato| format!("In attesa del foglio — {stato}"),
    controllo_ancora: |testo, s| format!("{testo} (controllo per altri {s} s)"),

    // --- Miniature ---
    vettoriale: "vettoriale",
    vettoriale_finora: |n| format!("vettoriale finora (prime {n} pagine)"),
    inviato: "inviato",
    errore_dettagli: "errore (dettagli col mouse)",
    rimuovi: "Rimuovi",
    aggiungi_file: "+ Aggiungi file…",
    apri_file: "Apri file da stampare",
    filtro_stampabili: "Stampabili",

    // --- Anteprima ---
    trascina_qui: "Trascina qui PDF, PNG, PostScript, TIFF, JPEG o HP-GL/2",
    mostrate: |n| format!(" (mostrate {n})"),
    pagina_fuori_rotolo: "Attenzione: una pagina non entra nel rotolo, la stampante la ridimensionerà o taglierà",
    ruota_per_entrare: "La stampante ruoterà di 90° le pagine segnate, per farle entrare nel rotolo",
    ruota_per_risparmiare: "La stampante ruoterà di 90° le pagine segnate, per risparmiare carta",
    ruotate_da_iqclock: "IQClock ha ruotato di 90° le pagine segnate prima di allinearle, come farebbe la stampante",
    dpi_solo_prime_pagine: |n| format!("Risoluzione misurata solo sulle prime {n} pagine"),
    dall_ingresso_manuale: |foglio| format!("{foglio} dall'ingresso manuale"),
    riduzione_pagina: |n, p| format!("p. {n}: {p:.1}%"),
    pagina_senza_misura: |n| format!("p. {n}: misura ignota"),
    adattamento_rispetto_alla_scala: |p| format!("Adattamento rispetto alla scala scelta — {p}"),
    adattamento_non_supportato: "Adattamento non supportato per questo documento",
    foglio_minimo: |l, a, min_l, min_a| {
        format!(
            "Attenzione: la pagina {l:.0} × {a:.0} mm vuole un foglio di almeno {min_l:.0} × {min_a:.0} mm \
             (22 mm sul lato d'entrata e 5 mm ai lati): la stampante chiederà di caricarlo"
        )
    },
    riduci: "Riduci",
    suggerimento_zoom_adatta: "Torna ad «Adatta» (anche con doppio clic sull'anteprima)",
    suggerimento_ingrandisci: "Ingrandisci (anche con la rotellina; trascina per spostarti)",
    trascina_rilascia: "Rilascia per aggiungere",
    chiudi: "Chiudi",

    // --- Nesting ---
    non_annidabili: |n| {
        if n == 1 {
            "1 documento non annidabile: parte da solo".to_string()
        } else {
            format!("{n} documenti non annidabili: partono da soli")
        }
    },
    aggiungi_per_nesting: "Aggiungi PDF o immagini per vedere il nesting",
    nessun_pezzo_entra: |mm, n| {
        let parte = if n == 1 {
            "1 documento parte da solo".to_string()
        } else {
            format!("{n} documenti partono da soli")
        };
        format!("Nessun pezzo entra nel rotolo da {mm:.0} mm\n{parte}")
    },
    riepilogo_nesting: |pezzi, con, senza| {
        let pezzi = if pezzi == 1 {
            "1 pezzo".to_string()
        } else {
            format!("{pezzi} pezzi")
        };
        format!("{pezzi}, {con:.2} m di carta (invece di {senza:.2} m senza nesting)")
    },
    non_entrano_nel_rotolo: |n| {
        if n == 1 {
            "1 documento non entra nel rotolo: parte da solo".to_string()
        } else {
            format!("{n} documenti non entrano nel rotolo: partono da soli")
        }
    },
    copia_di: |nome, n, di| format!("{nome} · copia {n} di {di}"),

    // --- Conferma della larghezza del rotolo ---
    larghezza_del_rotolo: "Larghezza del rotolo",
    conferma_rotolo_nesting: |mm| {
        format!(
            "La stampante non ha comunicato la larghezza del rotolo: IQClock compone i fogli \
             su {mm:.0} mm, scelti a mano. Se è sbagliata i pezzi non entrano o la stampante li taglia."
        )
    },
    conferma_rotolo_allineamento: |mm| {
        format!(
            "La stampante non ha comunicato la larghezza del rotolo: IQClock allinea le pagine su \
             {mm:.0} mm, scelti a mano. Se è sbagliata, la stampante le ridurrà o le taglierà."
        )
    },
    stampa_su: |mm| format!("Stampa su {mm:.0} mm"),
    annulla: "Annulla",

    // --- Stato della stampante ---
    ingresso_offline: "offline",
    ingresso_vuoto: "vuoto / da caricare",
    ingresso_pronto: "pronto",
    ingresso_in_uso: "in uso",
    ingresso_non_disponibile: "non disponibile",
    restano_m: |m| format!("restano {m:.1} m"),
    restano_mm: |mm| format!("restano {mm:.0} mm"),
    stampante_pronta: "pronta",
    stampante_in_stampa: "sta stampando",
    stampante_in_riscaldamento: "in riscaldamento",
    stampante_ferma: "ferma (errore)",
    stato_sconosciuto: "stato sconosciuto",
    con_avvisi: |s| format!("{s} — con avvisi"),
    con_errore: |s| format!("{s} — errore"),
    ciano: "Ciano",
    magenta: "Magenta",
    giallo: "Giallo",
    nero_opaco: "Nero opaco",
    grigio: "Grigio",
    nero_fotografico: "Nero fotografico",

    // --- Carta e allineamento ---
    come_da_stampante: "Come da stampante",
    automatico: "Automatico",
    rotolo_1: "Rotolo 1",
    rotolo_2: "Rotolo 2",
    foglio_singolo: "Foglio singolo",
    sinistra: "Sinistra",
    centro: "Centro",
    destra: "Destra",
    foglio_dalla_stampante: |l, a| format!("Dalla stampante: {l:.0} × {a:.0} mm"),
    foglio_iso: |f, verticale| {
        format!(
            "{f} {}",
            if verticale {
                "verticale"
            } else {
                "orizzontale"
            }
        )
    },

    // --- File e risoluzione ---
    dpi_presunti: |dpi| format!("{dpi} dpi (presunti)"),
    dpi_del_file_presunti: |dpi| format!("≈ {dpi} (DPI del file presunti)"),
    sotto_soglia: |soglia| format!(" — sotto {soglia}"),
    avviso_dpi: |dpi, soglia| {
        format!("Attenzione: risoluzione {dpi} dpi, sotto la soglia di {soglia}")
    },
    formato_non_supportato: "formato non supportato (servono PDF, PNG, PS, TIFF, JPEG o HP-GL/2)",
    pagine: |n| {
        if n == 1 {
            "1 pagina".to_string()
        } else {
            format!("{n} pagine")
        }
    },
    pdf_illeggibile: |e| format!("PDF illeggibile: {e}"),
    apertura: "apertura",
    cifrato_serve_password: "cifrato (serve la password)",
    misure_ignote: "misure ignote",

    // --- Errori della preparazione e dell'invio ---
    apertura_pdf: "apertura del PDF",
    pdf_cifrato_impaginazione: "PDF cifrato: non si può impaginare (scegli l'allineamento a sinistra)",
    scrittura_pdf_impaginato: "scrittura del PDF impaginato",
    scrittura_pdf_ridimensionato: "scrittura del PDF ridimensionato",
    pdf_cifrato_pagine_illeggibili: "PDF cifrato: non si può ridimensionare (pagine non leggibili); scegli originale",
    pdf_cifrato_cambierebbero: |n| {
        if n == 1 {
            "PDF cifrato: non si può ridimensionare (1 pagina cambierebbe misura); scegli originale"
                .to_string()
        } else {
            format!(
                "PDF cifrato: non si può ridimensionare ({n} pagine cambierebbero misura); scegli originale"
            )
        }
    },
    scrittura_foglio_annidato: "scrittura del foglio annidato",
    dimensioni_immagine: "dimensioni dell'immagine",
    apertura_tiff: "apertura del TIFF",
    lettura_pagine_tiff: "lettura delle pagine del TIFF",
    tiff_multipagina_adattamento: "TIFF multipagina: adattamento al foglio non supportato; separa le pagine o disattiva l'adattamento",
    tiff_multipagina_ricomposizione: "TIFF multipagina: cornice e ricomposizione raster non supportate; nessuna pagina elaborata",
    apertura_pdf_da_annidare: "apertura del PDF da annidare",
    pdf_cifrato_nesting: "PDF cifrato: non si può annidare",
    pagina_ruotata_nesting: |gradi| format!("pagina ruotata di {gradi}°: non si può annidare"),
    pagina_senza_misure: "pagina senza misure",
    lettura_di: |f| format!("lettura di {f}"),
    scrittura_tiff: "scrittura del TIFF",
    indirizzo_non_valido: |host| format!("indirizzo non valido: {host}"),
    nessun_indirizzo: |host| format!("nessun indirizzo per {host}"),
    stampante_non_raggiungibile: |indirizzo| format!("stampante non raggiungibile su {indirizzo}"),
    preparazione_file: "preparazione del file",
    invio_interrotto: "invio interrotto",
    documento_sconosciuto_nesting: |id| format!("documento {id} sconosciuto al nesting"),
    pagina_nesting_senza_misure: |n| format!("pagina {n} senza misure"),
    pagina_assente_nel_pdf: |n| format!("pagina {n} assente nel PDF"),
    jpeg_troncato: "JPEG troncato",
    non_jpeg: "non è un JPEG",
    jpeg_senza_sof: "JPEG senza intestazione SOF",
    sof_troncata: "intestazione SOF troncata",
    jpeg_senza_dimensioni: "JPEG senza dimensioni",
    tiff_oltre_4_gb: "TIFF oltre 4 GB",
    snmp_troncata: "risposta SNMP troncata",
    ber_lunghezza_non_valida: "lunghezza BER non valida",
    ber_tag_inatteso: |t, tag| format!("tag BER inatteso: {t:#04x} invece di {tag:#04x}"),
    snmp_altra_richiesta: "risposta SNMP a un'altra richiesta",
    snmp_errore: |e| format!("errore SNMP {e}"),
    nessuna_risposta_snmp: "nessuna risposta SNMP (stampante spenta o SNMP disattivato?)",

    // --- Anteprime e pdfium ---
    thread_anteprime_terminato: "thread anteprime terminato",
    verifica_tiff_non_riuscita: |e| format!("Verifica del TIFF non riuscita: {e}"),
    estrazione_pdfium_non_riuscita: |e| format!("estrazione di pdfium non riuscita: {e}"),
    #[cfg(feature = "pdfium-incluso")]
    cartella_cache_non_trovata: "cartella di cache non trovata",
    pdfium_mancante: |lib| {
        format!("{lib} non trovata accanto all'eseguibile: anteprima dei PDF non disponibile")
    },
};
