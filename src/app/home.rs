//! Start page: what you can play now in the game mode – the closest
//! tournament deck, your wildcards, almost finished archetypes and your
//! recent games with the most common mistake.

use super::*;

/// Archetypes listed under "Almost done".
const ALMOST_DONE: usize = 6;
/// Games in the win/loss strip.
const RECENT_GAMES: usize = 10;

/// What a click on the start page asks for.
enum HomeClick {
    Archetype(Archetype),
    Tab(Tab),
    Games(GamesView),
}

impl App {
    pub(super) fn home_tab(&mut self, ui: &mut egui::Ui) {
        let ranked = self.ranked_archetypes();
        // Cached; taken out while drawing and put back afterwards.
        let analysis = self.games_analysis();
        let mut click = None;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(theme::SECTION_GAP);
                note(ui, self.settings.mode.label());
                ui.label(
                    RichText::new(tr!("home.title"))
                        .size(theme::PAGE_TITLE)
                        .strong(),
                );
                ui.add_space(theme::SECTION_GAP);
                ui.columns(2, |cols| {
                    click = self.hero(&mut cols[0], ranked.first());
                    self.wildcard_card(&mut cols[1], ranked.first().map(|(_, s)| s));
                });
                ui.add_space(theme::SECTION_GAP);
                ui.columns(2, |cols| {
                    let rest = ranked.get(1..).unwrap_or_default();
                    click = click.take().or(self.almost_done(&mut cols[0], rest));
                    click = click
                        .take()
                        .or(recent_games(&mut cols[1], analysis.as_ref()));
                });
            });
        if analysis.is_some() {
            self.games.cache = analysis;
        }
        match click {
            Some(HomeClick::Archetype(arch)) => self.select_archetype(arch),
            Some(HomeClick::Tab(tab)) => self.tab = tab,
            Some(HomeClick::Games(view)) => {
                self.tab = Tab::Games;
                self.games.view = view;
            }
            None => {}
        }
    }

    /// Rated archetypes with their cheapest list, cheapest first.
    fn ranked_archetypes(&self) -> Vec<(Archetype, Summary)> {
        let wc = self.wildcards();
        let mut rows: Vec<(Archetype, Summary)> = self
            .tour
            .archetypes
            .iter()
            .filter_map(|a| Some((a.clone(), self.best_of_arch(a.id)?)))
            .collect();
        rows.sort_by_key(|(a, s)| (cost_key(s, wc), std::cmp::Reverse(a.share)));
        rows
    }

    /// The deck closest to playable: ready, craftable or the cheapest.
    fn hero(&self, ui: &mut egui::Ui, best: Option<&(Archetype, Summary)>) -> Option<HomeClick> {
        card(ui, tr!("home.next_deck"), |ui| {
            let Some((arch, s)) = best else {
                return self.no_rated_decks(ui);
            };
            let (fit, _) = present::fit(s, self.collection.is_some(), self.wildcards());
            let (tone, badge) = match fit {
                Fit::Complete => (Tone::Good, tr!("home.ready")),
                Fit::Craftable => (Tone::Warn, tr!("home.craftable")),
                Fit::TooExpensive | Fit::Unknown => (Tone::Muted, tr!("home.closest")),
            };
            toned(ui, tone, badge);
            ui.label(RichText::new(&arch.name).size(theme::HERO_TITLE).strong());
            ui.horizontal(|ui| {
                note(ui, tr!("home.share", share = arch.share));
                if fit != Fit::Complete {
                    let (color, text) = self.fit_text(s);
                    ui.label(RichText::new(text).color(color));
                }
            });
            note(
                ui,
                tr!("home.owned", owned = s.total - s.missing, total = s.total),
            );
            ui.add_space(theme::SECTION_GAP);
            ui.horizontal(|ui| ui.button(tr!("home.open_deck")).clicked())
                .inner
                .then(|| HomeClick::Archetype(arch.clone()))
        })
    }

    /// No rated tournament deck yet: why, and where to go.
    fn no_rated_decks(&self, ui: &mut egui::Ui) -> Option<HomeClick> {
        let Some(first) = nav::Area::Decks.first_tab(self.settings.mode) else {
            note(ui, tr!("home.no_decks_in_mode"));
            return None;
        };
        if first == Tab::Meta {
            note(ui, tr!("home.no_rated_decks"));
        } else {
            note(ui, tr!("home.no_tournament_decks"));
        }
        ui.horizontal(|ui| ui.button(tr!("home.to_decks")).clicked())
            .inner
            .then_some(HomeClick::Tab(first))
    }

    /// Wildcards as bars and what holds back the best deck.
    fn wildcard_card(&self, ui: &mut egui::Ui, best: Option<&Summary>) {
        card(ui, tr!("home.wildcards"), |ui| {
            let Some(c) = &self.collection else {
                toned(ui, Tone::Warn, tr!("chrome.collection_read_yet"));
                return;
            };
            let have = c.wildcards.as_array();
            let most = have.iter().copied().max().unwrap_or(0).max(1);
            egui::Grid::new("home_wildcards")
                .num_columns(3)
                .spacing(egui::vec2(theme::SECTION_GAP, theme::SECTION_GAP))
                .show(ui, |ui| {
                    for (i, n) in have.iter().enumerate() {
                        let r = Rarity::WILDCARDS[i];
                        rarity_label(ui, r);
                        let bar = egui::ProgressBar::new(*n as f32 / most as f32)
                            .fill(theme::rarity(ui.ctx(), r))
                            .desired_width(theme::BAR_WIDTH)
                            .desired_height(theme::BAR_HEIGHT);
                        ui.add(bar);
                        ui.strong(n.to_string());
                        ui.end_row();
                    }
                });
            if let Some(s) = best.filter(|s| !s.complete()) {
                ui.add_space(theme::SECTION_GAP);
                match s.bottleneck(have) {
                    Some((r, n)) => toned(
                        ui,
                        Tone::Warn,
                        tr!("home.bottleneck", n = n, rarity = r.label()),
                    ),
                    None => toned(ui, Tone::Good, tr!("home.enough_wildcards")),
                };
            }
        });
    }

    /// Further archetypes, cheapest first.
    fn almost_done(&self, ui: &mut egui::Ui, rows: &[(Archetype, Summary)]) -> Option<HomeClick> {
        card(ui, tr!("home.almost_done"), |ui| {
            let mut click = None;
            egui::Grid::new("home_almost_done")
                .num_columns(4)
                .striped(true)
                .spacing(egui::vec2(theme::SECTION_GAP * 2.0, theme::SECTION_GAP))
                .show(ui, |ui| {
                    for (arch, s) in rows.iter().take(ALMOST_DONE) {
                        if ui.link(&arch.name).clicked() {
                            click = Some(HomeClick::Archetype(arch.clone()));
                        }
                        note(ui, format!("{} %", arch.share));
                        let (color, text) = self.fit_text(s);
                        ui.label(RichText::new(text).color(color));
                        ui.label(format!("{:.0} %", s.percent().floor()));
                        ui.end_row();
                    }
                });
            let (rated, all) = (self.tour.decks.len(), self.tour.archetypes.len());
            if rated < all {
                ui.add_space(theme::SECTION_GAP);
                note(ui, tr!("home.rated", rated = rated, all = all));
                if ui.link(tr!("home.rate_more")).clicked() {
                    click = Some(HomeClick::Tab(Tab::Meta));
                }
            }
            click
        })
    }
}

/// Win/loss strip of the last games and the most common mistake.
fn recent_games(ui: &mut egui::Ui, a: Option<&GamesAnalysis>) -> Option<HomeClick> {
    card(ui, tr!("home.recent_games"), |ui| {
        let Some(a) = a.filter(|a| !a.games.is_empty()) else {
            note(ui, tr!("games_tab.no_games_yet_play"));
            return None;
        };
        let mut games: Vec<&GameRecord> = a.games.iter().collect();
        games.sort_by_key(|g| std::cmp::Reverse(g.started_ms));
        ui.horizontal(|ui| {
            for g in games.iter().take(RECENT_GAMES) {
                result_square(ui, g.won);
            }
        });
        let r = &a.report;
        note(
            ui,
            tr!(
                "home.record",
                wins = r.wins,
                losses = r.losses,
                games = r.games
            ),
        );
        ui.add_space(theme::SECTION_GAP);
        let Some(top) = r.categories.iter().find(|c| !c.items.is_empty()) else {
            toned(
                ui,
                Tone::Good,
                tr!("games_overview.no_typical_mistakes_found"),
            );
            return None;
        };
        note(ui, tr!("home.work_on"));
        ui.strong(format!("{} ({}×)", top.title(), top.items.len()));
        let example = &top.items[0];
        ui.label(tr!(
            "home.example",
            turn = example.turn,
            text = example.text
        ));
        ui.link(tr!("games_overview.all_findings"))
            .clicked()
            .then_some(HomeClick::Games(GamesView::Improve))
    })
}

/// One game in the strip: won, lost or unknown.
fn result_square(ui: &mut egui::Ui, won: Option<bool>) {
    let (rect, response) = ui.allocate_exact_size(
        egui::Vec2::splat(theme::RESULT_SQUARE),
        egui::Sense::hover(),
    );
    let tone = match won {
        Some(true) => Tone::Good,
        _ => Tone::Muted,
    };
    let color = theme::tone(ui.ctx(), tone);
    let color = if won.is_none() {
        color.gamma_multiply(0.4)
    } else {
        color
    };
    ui.painter()
        .rect_filled(rect, theme::RESULT_ROUNDING, color);
    response.on_hover_text(match won {
        Some(true) => tr!("home.won"),
        Some(false) => tr!("home.lost"),
        None => tr!("home.unknown_result"),
    });
}
