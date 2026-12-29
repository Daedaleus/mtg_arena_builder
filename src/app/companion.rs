//! Companion as its own, always visible window.

use super::*;

impl App {
    /// Opens or maintains the companion (own window, always on top).
    pub(super) fn companion(&mut self, ctx: &egui::Context) {
        if !self.settings.companion {
            // Window off: stop following.
            if let Some(shared) = self.live.take() {
                shared
                    .stop
                    .store(true, std::sync::atomic::Ordering::Relaxed);
            }
            return;
        }
        let id = egui::ViewportId::from_hash_of("companion");
        if self.live.is_none()
            && let Some(db) = &self.db
        {
            let shared = std::sync::Arc::new(live::Shared::default());
            let ctx = ctx.clone();
            live::spawn(db.clone(), shared.clone(), move || {
                ctx.request_repaint_of(id)
            });
            self.live = Some(shared);
        }
        let Some(shared) = self.live.clone() else {
            return;
        };
        // Pass on tournament lists for opponent recognition when new ones were loaded.
        if self.lists.len() != self.live_meta_lists
            && let Some(db) = &self.db
        {
            self.live_meta_lists = self.lists.len();
            let shares = opponents::arch_shares(&self.meta_archetypes(), db);
            *shared.meta.write().unwrap_or_else(|e| e.into_inner()) = shares;
        }
        if shared
            .close_requested
            .swap(false, std::sync::atomic::Ordering::Relaxed)
        {
            self.settings.companion = false;
            self.save_settings();
            return;
        }
        let mut builder = egui::ViewportBuilder::default()
            .with_title(tr!("companion.mtg_companion"))
            .with_inner_size([380.0, 420.0])
            .with_min_inner_size([260.0, 180.0])
            .with_always_on_top();
        if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../../assets/icon.png"))
        {
            builder = builder.with_icon(icon);
        }
        ctx.show_viewport_deferred(id, builder, move |ctx, _class| {
            if ctx.input(|i| i.viewport().close_requested()) {
                shared
                    .close_requested
                    .store(true, std::sync::atomic::Ordering::Relaxed);
            }
            egui::CentralPanel::default().show(ctx, |ui| {
                let view = shared
                    .view
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .clone();
                draw(ui, &view);
            });
        });
    }
}

/// Draws the companion window: status, life totals as tiles, the hints
/// (suggestions and warnings in tinted boxes) and the opponent.
pub(super) fn draw(ui: &mut egui::Ui, view: &live::CompanionView) {
    ui.label(
        egui::RichText::new(&view.status)
            .strong()
            .size(theme::AREA_TEXT),
    );
    if let Some((me, opp)) = view.life {
        ui.add_space(theme::NAV_PADDING);
        ui.columns(2, |cols| {
            life_tile(&mut cols[0], tr!("live_draw.you_label"), me, None);
            life_tile(
                &mut cols[1],
                tr!("live_draw.opponent_label"),
                opp,
                Some(Tone::Bad),
            );
        });
    }
    if !view.board.is_empty() {
        note(ui, &view.board);
    }
    ui.add_space(theme::NAV_PADDING);
    hint_box(ui, view, live::Level::Good, Tone::Good);
    hint_box(ui, view, live::Level::Warn, Tone::Warn);
    for (_, text) in view.hints.iter().filter(|(l, _)| *l == live::Level::Info) {
        ui.label(text);
    }
    if !view.opponent.is_empty() {
        ui.add_space(theme::NAV_PADDING);
        card(
            ui,
            tr!("live_draw.opponent_2", opponent = view.opponent),
            |ui| {
                if !view.opp_cards.is_empty() {
                    note(ui, view.opp_cards.join(", "));
                }
            },
        );
    }
}

/// Life total as a tile: small label, big number.
fn life_tile(ui: &mut egui::Ui, label: String, life: i32, tone: Option<Tone>) {
    egui::Frame::NONE
        .fill(theme::tile_fill(ui.ctx()))
        .corner_radius(theme::CARD_ROUNDING)
        .inner_margin(theme::TILE_PADDING)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            note(ui, label);
            let mut text = egui::RichText::new(life.to_string())
                .size(theme::LIFE_TEXT)
                .strong();
            if let Some(t) = tone {
                text = text.color(theme::tone(ui.ctx(), t));
            }
            ui.label(text);
        });
}

/// Hints of one level in a box tinted in the color of its meaning.
fn hint_box(ui: &mut egui::Ui, view: &live::CompanionView, level: live::Level, tone: Tone) {
    let hints: Vec<&String> = view
        .hints
        .iter()
        .filter(|(l, _)| *l == level)
        .map(|(_, t)| t)
        .collect();
    if hints.is_empty() {
        return;
    }
    let color = theme::tone(ui.ctx(), tone);
    egui::Frame::NONE
        .fill(theme::tinted(color))
        .corner_radius(theme::CARD_ROUNDING)
        .inner_margin(theme::CARD_PADDING)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            for text in hints {
                ui.label(egui::RichText::new(text).color(color).strong());
            }
        });
    ui.add_space(theme::NAV_PADDING);
}
