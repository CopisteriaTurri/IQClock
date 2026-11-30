//! Zoom e spostamento dell'anteprima (#53): rotellina e pulsanti per
//! ingrandire, trascinamento per spostarsi, doppio clic per tornare ad «Adatta».
//!
//! L'anteprima si disegna in una «scena» grande quanto lo spazio che ha a
//! zoom 1 (tutto il rotolo o tutti i fogli nella finestra); la vista è la parte
//! della scena che si vede. Lo zoom cambia solo quello che si guarda: il file
//! che parte verso la stampante non dipende da qui.

use eframe::egui::{self, Align2, Color32, Pos2, Rect, Vec2};

/// Lato di un millimetro di carta, in punti dello schermo, allo zoom massimo:
/// circa quattro volte la misura reale su uno schermo a 96 DPI, abbastanza per
/// vedere la cornice di taglio da 0,25 mm e i 3 mm che la separano dal pezzo.
const PT_PER_MM_MAX: f32 = 16.0;
/// Zoom massimo se ancora non si sa quanto è grande un mm (primo disegno).
const ZOOM_MAX_PREDEFINITO: f32 = 8.0;
/// Fattore di ogni clic su + o −.
const PASSO: f32 = 1.5;

#[derive(Clone, Copy, Debug, Default)]
pub struct Vista {
    /// Parte visibile della scena, in frazioni della scena (da 0 a 1): così
    /// zoom e posizione restano se la finestra cambia misura. `None` =
    /// «Adatta», tutta la scena.
    rettangolo: Option<Rect>,
    /// Documento e modo (rotolo o foglio) per cui vale: cambiandoli si torna
    /// ad «Adatta», perché la scena è un'altra.
    chiave: Option<(u64, bool)>,
    /// Punti per mm della carta a zoom 1, dall'ultimo disegno: serve a
    /// calcolare lo zoom massimo.
    pt_per_mm: Option<f32>,
}

impl Vista {
    /// Torna ad «Adatta» se il documento o il modo sono cambiati.
    pub fn per(&mut self, chiave: (u64, bool)) {
        if self.chiave != Some(chiave) {
            *self = Self {
                chiave: Some(chiave),
                ..Self::default()
            };
        }
    }

    fn zoom_max(&self) -> f32 {
        self.pt_per_mm
            .map_or(ZOOM_MAX_PREDEFINITO, |pt| PT_PER_MM_MAX / pt)
            .max(1.0)
    }

    /// Mostra la scena in `spazio` con zoom e spostamento. `disegna` riceve la
    /// `Ui` della scena e il rettangolo da riempire (in coordinate della scena,
    /// come se fosse lo spazio a zoom 1) e restituisce i punti per mm della carta.
    pub fn mostra(
        &mut self,
        ui: &mut egui::Ui,
        spazio: Rect,
        disegna: impl FnOnce(&mut egui::Ui, Rect) -> Option<f32>,
    ) {
        if spazio.width() <= 1.0 || spazio.height() <= 1.0 {
            return;
        }
        let scena = Rect::from_min_size(Pos2::ZERO, spazio.size());
        let zoom_max = self.zoom_max();
        let mut r = self.in_scena(scena, zoom_max).unwrap_or(scena);
        let mut figlio = ui.new_child(egui::UiBuilder::new().max_rect(spazio));
        let risposta = egui::Scene::new()
            .zoom_range(1.0..=zoom_max)
            .scroll_zooms(true)
            .max_inner_size(scena.size())
            .show(&mut figlio, &mut r, |ui| {
                if let Some(pt) = disegna(ui, scena) {
                    self.pt_per_mm = Some(pt);
                }
            })
            .response;
        // Si salva solo quello che l'utente ha cambiato: allargando la finestra
        // lo zoom massimo scende e la vista si disegna più larga, ma lo zoom
        // scelto torna quando la finestra si restringe.
        if risposta.double_clicked() {
            self.rettangolo = None;
        } else if risposta.changed() {
            self.rettangolo = limita(r, scena, zoom_max).map(|r| frazioni(r, scena));
        }
        if self.rettangolo.is_some() && risposta.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if self.rettangolo.is_some() && risposta.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
        self.pulsanti(ui, spazio, scena, zoom_max);
    }

    /// − , percentuale e + nell'angolo in alto a destra. Stanno in un'area
    /// propria: la scena si disegna su un livello sopra l'anteprima e li
    /// coprirebbe.
    fn pulsanti(&mut self, ui: &egui::Ui, spazio: Rect, scena: Rect, zoom_max: f32) {
        let zoom = self
            .in_scena(scena, zoom_max)
            .map_or(1.0, |r| scena.width() / r.width());
        egui::Area::new(egui::Id::unique("zoom_anteprima"))
            .order(egui::Order::Middle)
            .pivot(Align2::RIGHT_TOP)
            .fixed_pos(spazio.right_top() + Vec2::new(-8.0, 8.0))
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style())
                    .inner_margin(4.0)
                    .fill(Color32::from_white_alpha(230))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let meno = ui
                                .add_enabled(zoom > 1.0, egui::Button::new("−"))
                                .on_hover_text("Riduci");
                            if meno.clicked() {
                                self.ingrandisci(scena, 1.0 / PASSO, zoom_max);
                            }
                            let percentuale = ui
                                .add_enabled(
                                    zoom > 1.0,
                                    egui::Button::new(format!("{:.0}%", zoom * 100.0))
                                        .min_size(Vec2::new(52.0, 0.0)),
                                )
                                .on_hover_text(
                                    "Torna ad «Adatta» (anche con doppio clic sull'anteprima)",
                                );
                            if percentuale.clicked() {
                                self.rettangolo = None;
                            }
                            let piu = ui
                                .add_enabled(zoom < zoom_max * 0.999, egui::Button::new("+"))
                                .on_hover_text(
                                    "Ingrandisci (anche con la rotellina; trascina per spostarti)",
                                );
                            if piu.clicked() {
                                self.ingrandisci(scena, PASSO, zoom_max);
                            }
                        });
                    });
            });
    }

    /// La vista nella scena di adesso: ingrandita, resta allo stesso zoom e
    /// sullo stesso punto anche se la finestra cambia; ad «Adatta» (`None`)
    /// segue la finestra.
    fn in_scena(&self, scena: Rect, zoom_max: f32) -> Option<Rect> {
        let f = self.rettangolo?;
        let r = Rect::from_min_max(
            scena.min + f.min.to_vec2() * scena.size(),
            scena.min + f.max.to_vec2() * scena.size(),
        );
        limita(r, scena, zoom_max)
    }

    /// Ingrandisce (fattore > 1) o riduce attorno al centro della vista.
    fn ingrandisci(&mut self, scena: Rect, fattore: f32, zoom_max: f32) {
        let r = self.in_scena(scena, zoom_max).unwrap_or(scena);
        self.rettangolo = limita(
            Rect::from_center_size(r.center(), r.size() / fattore),
            scena,
            zoom_max,
        )
        .map(|r| frazioni(r, scena));
    }
}

/// `r` in frazioni della scena.
fn frazioni(r: Rect, scena: Rect) -> Rect {
    Rect::from_min_max(
        ((r.min - scena.min) / scena.size()).to_pos2(),
        ((r.max - scena.min) / scena.size()).to_pos2(),
    )
}

/// Riporta la vista `r` dentro la scena e nello zoom consentito (da 1 a
/// `zoom_max`), mantenendo le proporzioni della scena. `None` = zoom 1, cioè
/// «Adatta»: a zoom 1 c'è un solo posto dove la vista sta tutta nella scena.
fn limita(r: Rect, scena: Rect, zoom_max: f32) -> Option<Rect> {
    if !r.is_finite() || r.width() <= 0.0 {
        return None;
    }
    let zoom = (scena.width() / r.width()).min(zoom_max);
    if zoom <= 1.0 + 1e-3 {
        return None;
    }
    let dim = scena.size() / zoom;
    let min = scena.min.to_vec2();
    let max = (scena.max - dim).to_vec2();
    let angolo = (r.center() - dim / 2.0).to_vec2();
    let angolo = Vec2::new(angolo.x.clamp(min.x, max.x), angolo.y.clamp(min.y, max.y));
    Some(Rect::from_min_size(angolo.to_pos2(), dim))
}

/// Da un rettangolo sullo schermo, dentro la `pagina` disegnata, alle
/// coordinate da 0 a 1 della pagina dritta. Con `ruotata` la pagina è girata di
/// 90° in senso orario (vedi `disegna_texture` in `gui.rs`): il punto (u, v)
/// della pagina dritta va sullo schermo in (1 − v, u).
pub fn schermo_a_uv(r: Rect, pagina: Rect, ruotata: bool) -> Rect {
    let norm = |p: Pos2| ((p - pagina.min) / pagina.size()).to_pos2();
    let (a, b) = (norm(r.min), norm(r.max));
    if ruotata {
        Rect::from_two_pos(Pos2::new(a.y, 1.0 - a.x), Pos2::new(b.y, 1.0 - b.x))
    } else {
        Rect::from_min_max(a, b)
    }
}

/// Inverso di [`schermo_a_uv`].
pub fn uv_a_schermo(uv: Rect, pagina: Rect, ruotata: bool) -> Rect {
    let schermo = |p: Pos2| pagina.min + p.to_vec2() * pagina.size();
    if ruotata {
        Rect::from_two_pos(
            schermo(Pos2::new(1.0 - uv.min.y, uv.min.x)),
            schermo(Pos2::new(1.0 - uv.max.y, uv.max.x)),
        )
    } else {
        Rect::from_min_max(schermo(uv.min), schermo(uv.max))
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn scena() -> Rect {
        Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0))
    }

    fn vicini(a: Rect, b: Rect) -> bool {
        (a.min - b.min).length() < 1e-3 && (a.max - b.max).length() < 1e-3
    }

    #[test]
    fn zoom_uno_e_adatta() {
        assert_eq!(limita(scena(), scena(), 8.0), None);
        // Più piccola della scena = zoom sotto 1: non si riduce oltre «Adatta».
        let grande = Rect::from_center_size(scena().center(), scena().size() * 2.0);
        assert_eq!(limita(grande, scena(), 8.0), None);
        assert_eq!(limita(Rect::NOTHING, scena(), 8.0), None);
    }

    #[test]
    fn la_vista_resta_dentro_la_scena() {
        // Zoom 2 spostato oltre l'angolo in basso a destra.
        let r = Rect::from_min_size(Pos2::new(700.0, 500.0), Vec2::new(400.0, 300.0));
        let atteso = Rect::from_min_size(Pos2::new(400.0, 300.0), Vec2::new(400.0, 300.0));
        assert!(vicini(limita(r, scena(), 8.0).unwrap(), atteso));
        // E oltre quello in alto a sinistra.
        let r = Rect::from_min_size(Pos2::new(-50.0, -20.0), Vec2::new(400.0, 300.0));
        let atteso = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 300.0));
        assert!(vicini(limita(r, scena(), 8.0).unwrap(), atteso));
    }

    #[test]
    fn zoom_oltre_il_massimo_si_ferma_al_massimo() {
        let r = Rect::from_center_size(Pos2::new(400.0, 300.0), Vec2::new(10.0, 7.5));
        let limitata = limita(r, scena(), 4.0).unwrap();
        assert!((limitata.width() - 200.0).abs() < 1e-3);
        assert!((limitata.height() - 150.0).abs() < 1e-3);
        assert!((limitata.center() - r.center()).length() < 1e-3);
    }

    #[test]
    fn pulsanti_ingrandiscono_attorno_al_centro_e_tornano_ad_adatta() {
        let mut v = Vista::default();
        v.ingrandisci(scena(), PASSO, 8.0);
        let r = v.in_scena(scena(), 8.0).unwrap();
        assert!((scena().width() / r.width() - PASSO).abs() < 1e-3);
        assert!((r.center() - scena().center()).length() < 1e-3);
        v.ingrandisci(scena(), 1.0 / PASSO, 8.0);
        assert_eq!(v.rettangolo, None);
    }

    #[test]
    fn la_finestra_che_cambia_non_toglie_lo_zoom() {
        let mut v = Vista::default();
        v.ingrandisci(scena(), 2.0, 8.0);
        // Scena dimezzata in larghezza e più alta: stesso zoom, stesso punto.
        let nuova = Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 700.0));
        let r = v.in_scena(nuova, 8.0).unwrap();
        assert!((nuova.width() / r.width() - 2.0).abs() < 1e-3);
        assert!((r.center() - nuova.center()).length() < 1e-3);
    }

    #[test]
    fn zoom_massimo_dal_millimetro() {
        let mut v = Vista::default();
        assert_eq!(v.zoom_max(), ZOOM_MAX_PREDEFINITO);
        // Rotolo da 914 mm su ~700 pt: 0,77 pt per mm, zoom fino a ~21×.
        v.pt_per_mm = Some(0.77);
        assert!((v.zoom_max() - 16.0 / 0.77).abs() < 1e-3);
        // Pagina già più grande del massimo: niente zoom, ma mai sotto 1.
        v.pt_per_mm = Some(20.0);
        assert_eq!(v.zoom_max(), 1.0);
    }

    #[test]
    fn cambiando_documento_si_torna_ad_adatta() {
        let mut v = Vista::default();
        v.per((1, false));
        v.ingrandisci(scena(), PASSO, 8.0);
        v.per((1, false));
        assert!(v.rettangolo.is_some());
        v.per((1, true));
        assert_eq!(v.rettangolo, None);
        v.ingrandisci(scena(), PASSO, 8.0);
        v.per((2, true));
        assert_eq!(v.rettangolo, None);
    }

    #[test]
    fn uv_della_pagina_dritta_e_ruotata() {
        let pagina = Rect::from_min_size(Pos2::new(100.0, 50.0), Vec2::new(200.0, 400.0));
        // Quarto in alto a sinistra della pagina dritta.
        let r = Rect::from_min_size(pagina.min, Vec2::new(100.0, 200.0));
        let uv = schermo_a_uv(r, pagina, false);
        assert!(vicini(
            uv,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(0.5, 0.5))
        ));
        // Girata in senso orario, l'angolo in alto a sinistra della pagina
        // dritta finisce in alto a destra sullo schermo, e il quarto in alto
        // a sinistra dello schermo viene dal quarto in basso a sinistra.
        let uv = schermo_a_uv(r, pagina, true);
        assert!(vicini(
            uv,
            Rect::from_min_max(Pos2::new(0.0, 0.5), Pos2::new(0.5, 1.0))
        ));
        let alto_destra = Rect::from_min_size(Pos2::new(200.0, 50.0), Vec2::new(100.0, 200.0));
        assert!(vicini(
            schermo_a_uv(alto_destra, pagina, true),
            Rect::from_min_max(Pos2::ZERO, Pos2::new(0.5, 0.5))
        ));
        // Andata e ritorno, con una regione qualunque.
        let r = Rect::from_min_max(Pos2::new(130.0, 70.0), Pos2::new(210.0, 333.0));
        for ruotata in [false, true] {
            let ritorno = uv_a_schermo(schermo_a_uv(r, pagina, ruotata), pagina, ruotata);
            assert!(vicini(ritorno, r), "ruotata = {ruotata}: {ritorno:?}");
        }
    }

    #[test]
    fn lo_zoom_oltre_il_massimo_di_adesso_resta_salvato() {
        let mut v = Vista::default();
        v.ingrandisci(scena(), 10.0, 16.0);
        let salvata = v.rettangolo;
        // Finestra più larga: il massimo scende a 8, la vista si disegna a 8
        // ma quella scelta non cambia.
        let r = v.in_scena(scena(), 8.0).unwrap();
        assert!((scena().width() / r.width() - 8.0).abs() < 1e-3);
        assert_eq!(v.rettangolo, salvata);
        let r = v.in_scena(scena(), 16.0).unwrap();
        assert!((scena().width() / r.width() - 10.0).abs() < 1e-3);
    }
}
