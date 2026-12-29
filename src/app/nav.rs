//! Navigation: the game mode at the top frames everything; the rail on the
//! left holds four areas (Start, Decks, My games, Improve deck); the Decks area has sub tabs
//! per source of decks. Only what fits the game mode is shown.

use super::*;

/// Main area of the interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Area {
    /// Start page: what you can play now.
    Home,
    /// Decks from tournaments, events, the collection or an import.
    Decks,
    Games,
    Improve,
}

impl Area {
    const ALL: [Area; 4] = [Area::Home, Area::Decks, Area::Games, Area::Improve];

    /// The pages of the area in display order.
    fn tabs(self) -> &'static [Tab] {
        match self {
            Area::Home => &[Tab::Home],
            Area::Decks => &[Tab::Meta, Tab::Events, Tab::Built, Tab::Paste],
            Area::Games => &[Tab::Games],
            Area::Improve => &[Tab::DeckCheck],
        }
    }

    /// First page of the area that fits the game mode.
    pub(super) fn first_tab(self, mode: GameFormat) -> Option<Tab> {
        self.tabs().iter().copied().find(|t| t.fits(mode))
    }

    fn label(self) -> String {
        match self {
            Area::Home => tr!("nav.home"),
            Area::Decks => tr!("nav.decks"),
            Area::Games => tr!("chrome.my_games"),
            Area::Improve => tr!("chrome.improve_deck"),
        }
    }

    fn hint(self) -> String {
        match self {
            Area::Home => tr!("nav.home_hint"),
            Area::Decks => tr!("nav.decks_hint"),
            Area::Games => tr!("chrome.record_tips_games_played"),
            Area::Improve => tr!("chrome.which_cards_deck_should"),
        }
    }
}

impl Tab {
    pub(super) fn area(self) -> Area {
        match self {
            Tab::Home => Area::Home,
            Tab::Meta | Tab::Events | Tab::Built | Tab::Paste => Area::Decks,
            Tab::Games => Area::Games,
            Tab::DeckCheck => Area::Improve,
        }
    }

    /// Label and hint of a sub tab in the Decks area.
    fn sub_label(self) -> (String, String) {
        match self {
            Tab::Meta => (
                tr!("chrome.tournament_decks"),
                tr!("chrome.current_tournament_decks_what"),
            ),
            Tab::Events => (
                tr!("chrome.official_events"),
                tr!("chrome.decklists_magic_gg_championships"),
            ),
            Tab::Built => (
                tr!("chrome.my_collection"),
                tr!("chrome.decks_made_only_cards"),
            ),
            Tab::Paste => (
                tr!("chrome.own_list"),
                tr!("chrome.paste_decklist_check_against"),
            ),
            Tab::Home | Tab::Games | Tab::DeckCheck => (String::new(), String::new()),
        }
    }
}

impl App {
    /// Navigation rail on the left: app name, the areas with the sub pages
    /// of the open area, and at the bottom companion and settings.
    pub(super) fn nav_rail(&mut self, root: &mut egui::Ui) {
        let frame = egui::Frame::side_top_panel(&root.ctx().global_style())
            .fill(theme::rail_fill(root.ctx()))
            .inner_margin(theme::CARD_PADDING);
        egui::Panel::left("nav")
            .resizable(false)
            .exact_size(theme::RAIL_WIDTH)
            .frame(frame)
            .show(root, |ui| {
                ui.add_space(theme::NAV_PADDING);
                ui.label(
                    RichText::new(tr!("chrome.mtg_arena_builder"))
                        .size(theme::BRAND_TEXT)
                        .strong()
                        .color(theme::gold(ui.ctx())),
                );
                ui.add_space(theme::SECTION_GAP * 2.0);
                ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
                    self.rail_areas(ui);
                });
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.add_space(theme::NAV_PADDING);
                    self.rail_footer(ui);
                });
            });
    }

    /// The areas; the open one shows its sub pages indented below it.
    fn rail_areas(&mut self, ui: &mut egui::Ui) {
        let mode = self.settings.mode;
        for area in Area::ALL {
            let Some(first) = area.first_tab(mode) else {
                continue;
            };
            let open = self.tab.area() == area;
            let text = RichText::new(area.label()).size(theme::AREA_TEXT);
            if rail_item(ui, open, text, area.hint()).clicked() && !open {
                self.tab = match area {
                    Area::Decks if self.deck_tab.fits(mode) => self.deck_tab,
                    _ => first,
                };
            }
            if open && area.tabs().len() > 1 {
                self.rail_sub_pages(ui, area);
            }
        }
    }

    /// Sub pages of an area, indented.
    fn rail_sub_pages(&mut self, ui: &mut egui::Ui, area: Area) {
        let mode = self.settings.mode;
        ui.indent("sub_pages", |ui| {
            ui.spacing_mut().indent = theme::RAIL_INDENT;
            for tab in area.tabs().iter().copied().filter(|t| t.fits(mode)) {
                let (label, hint) = tab.sub_label();
                let on = self.tab == tab;
                let mut text = RichText::new(label);
                if on {
                    text = text.color(theme::gold(ui.ctx())).strong();
                }
                let button = egui::Button::new(text)
                    .right_text("")
                    .frame_when_inactive(false);
                if ui.add(button).on_hover_text(hint).clicked() {
                    self.tab = tab;
                }
            }
        });
        if area == Area::Decks {
            self.deck_tab = self.tab;
        }
    }

    /// Bottom of the rail: companion on/off with its status, settings.
    fn rail_footer(&mut self, ui: &mut egui::Ui) {
        if ui
            .add(egui::Button::new(tr!("chrome.settings")).frame_when_inactive(false))
            .clicked()
        {
            self.show_settings = !self.show_settings;
        }
        let on = self.settings.companion;
        let dot = RichText::new("●").color(theme::dot(ui.ctx(), on));
        let button = egui::Button::selectable(on, (dot, tr!("chrome.companion")));
        if ui
            .add(button)
            .on_hover_text(tr!("chrome.small_window_gives_live"))
            .clicked()
        {
            self.settings.companion = !on;
            self.save_settings();
        }
    }
}

/// Game mode as a segmented switch: everything below applies to it.
/// Returns the mode clicked.
pub(super) fn mode_switch(ui: &mut egui::Ui, mode: GameFormat) -> Option<GameFormat> {
    let mut picked = None;
    egui::Frame::NONE
        .fill(theme::tile_fill(ui.ctx()))
        .stroke(theme::card_stroke(ui.ctx()))
        .corner_radius(theme::NAV_ROUNDING)
        .inner_margin(theme::NAV_PADDING)
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = theme::NAV_PADDING;
                for m in GameFormat::SELECTABLE {
                    let on = m == mode;
                    let mut text = RichText::new(m.label());
                    if on {
                        text = text.strong().color(theme::on_gold());
                    }
                    let fill = if on {
                        theme::gold(ui.ctx())
                    } else {
                        egui::Color32::TRANSPARENT
                    };
                    let button = egui::Button::new(text).fill(fill).frame_when_inactive(on);
                    if ui
                        .add(button)
                        .on_hover_text(tr!("chrome.format_tournament_decks_legality"))
                        .clicked()
                        && !on
                    {
                        picked = Some(m);
                    }
                }
            });
        });
    picked
}

/// One entry of the rail: full width, text on the left, highlighted when open.
fn rail_item(ui: &mut egui::Ui, open: bool, text: RichText, hint: String) -> egui::Response {
    let text = if open { text.strong() } else { text };
    let button = egui::Button::selectable(open, text)
        .right_text("")
        .min_size(egui::vec2(0.0, theme::RAIL_ITEM_HEIGHT));
    ui.add(button).on_hover_text(hint)
}
