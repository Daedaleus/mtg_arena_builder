//! Design tokens: all design values of the interface in one place – colors
//! (for dark and light mode), spacing and image sizes. The building blocks in
//! `atoms` and all views take their values only from here.

use eframe::egui::{self, Color32};

use crate::carddb::Rarity;

/// Text size of the heading of a collapsible section.
pub(super) const FOLD_TITLE: f32 = 17.0;
/// Space between sections of a page.
pub(super) const SECTION_GAP: f32 = 10.0;
/// Key figure tiles: minimum width and inner padding.
pub(super) const TILE_WIDTH: f32 = 150.0;
pub(super) const TILE_PADDING: f32 = 10.0;
/// Text size of the value in a key figure tile.
pub(super) const TILE_VALUE: f32 = 22.0;
/// Cards: inner padding and corner rounding.
pub(super) const CARD_PADDING: f32 = 12.0;
pub(super) const CARD_ROUNDING: f32 = 8.0;

/// Background of key figure tiles.
pub(super) fn tile_fill(ctx: &egui::Context) -> Color32 {
    ctx.global_style().visuals.faint_bg_color
}

/// Background of boxes inside a card: a shade darker than the card.
pub(super) fn sunken_fill(ctx: &egui::Context) -> Color32 {
    ctx.global_style().visuals.extreme_bg_color
}

/// Frame line of cards.
pub(super) fn card_stroke(ctx: &egui::Context) -> egui::Stroke {
    ctx.global_style().visuals.widgets.noninteractive.bg_stroke
}

/// Text size of a page title and of the deck name on the start page.
pub(super) const PAGE_TITLE: f32 = 26.0;
pub(super) const HERO_TITLE: f32 = 24.0;
/// Wildcard bars on the start page.
pub(super) const BAR_WIDTH: f32 = 180.0;
pub(super) const BAR_HEIGHT: f32 = 8.0;
/// One game in the win/loss strip.
pub(super) const RESULT_SQUARE: f32 = 18.0;
pub(super) const RESULT_ROUNDING: f32 = 4.0;

/// Text size of the main areas in the navigation.
pub(super) const AREA_TEXT: f32 = 15.0;
/// Corner rounding and inner padding of the game mode box.
pub(super) const NAV_ROUNDING: f32 = 10.0;
pub(super) const NAV_PADDING: f32 = 4.0;
/// Width of the navigation rail on the left and height of its entries.
pub(super) const RAIL_WIDTH: f32 = 200.0;
pub(super) const RAIL_ITEM_HEIGHT: f32 = 34.0;
/// Indent of the sub pages below an area in the rail.
pub(super) const RAIL_INDENT: f32 = 14.0;
/// Text size of the app name at the top of the rail.
pub(super) const BRAND_TEXT: f32 = 18.0;

/// Meaning of a color; the color itself depends on the design.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tone {
    /// Good, done, won.
    Good,
    /// Attention, craftable, close.
    Warn,
    /// Error, missing, lost.
    Bad,
    /// Unimportant or unknown.
    Muted,
}

struct Palette {
    good: Color32,
    warn: Color32,
    bad: Color32,
    muted: Color32,
    uncommon: Color32,
    rare: Color32,
    mythic: Color32,
}

/// Light tones on a dark background.
const DARK: Palette = Palette {
    good: Color32::from_rgb(110, 200, 120),
    warn: Color32::from_rgb(235, 195, 80),
    bad: Color32::from_rgb(235, 115, 105),
    muted: Color32::from_rgb(150, 150, 150),
    uncommon: Color32::from_rgb(170, 200, 220),
    rare: Color32::from_rgb(230, 195, 100),
    mythic: Color32::from_rgb(240, 130, 60),
};

/// Darker tones on a light background, so the contrast is enough.
const LIGHT: Palette = Palette {
    good: Color32::from_rgb(25, 120, 45),
    warn: Color32::from_rgb(150, 100, 0),
    bad: Color32::from_rgb(185, 35, 35),
    muted: Color32::from_rgb(105, 105, 105),
    uncommon: Color32::from_rgb(40, 90, 130),
    rare: Color32::from_rgb(140, 100, 0),
    mythic: Color32::from_rgb(180, 70, 0),
};

fn palette(ctx: &egui::Context) -> &'static Palette {
    if ctx.global_style().visuals.dark_mode {
        &DARK
    } else {
        &LIGHT
    }
}

/// Color of a meaning in the current design.
pub(super) fn tone(ctx: &egui::Context, tone: Tone) -> Color32 {
    let p = palette(ctx);
    match tone {
        Tone::Good => p.good,
        Tone::Warn => p.warn,
        Tone::Bad => p.bad,
        Tone::Muted => p.muted,
    }
}

/// Color of a rarity in the current design.
pub(super) fn rarity(ctx: &egui::Context, r: Rarity) -> Color32 {
    let p = palette(ctx);
    match r {
        Rarity::Uncommon => p.uncommon,
        Rarity::Rare => p.rare,
        Rarity::Mythic => p.mythic,
        _ => p.muted,
    }
}

/// Background of the navigation rail: a shade off the page.
pub(super) fn rail_fill(ctx: &egui::Context) -> Color32 {
    if ctx.global_style().visuals.dark_mode {
        INK.rail
    } else {
        Color32::from_rgb(236, 238, 242)
    }
}

/// Life totals in the companion.
pub(super) const LIFE_TEXT: f32 = 28.0;

/// Faint background in the color of a meaning (hint boxes).
pub(super) fn tinted(color: Color32) -> Color32 {
    color.gamma_multiply(0.14)
}

/// Text on a gold background.
pub(super) fn on_gold() -> Color32 {
    Color32::from_rgb(26, 20, 5)
}

/// Status dot of the companion: on or off.
pub(super) fn dot(ctx: &egui::Context, on: bool) -> Color32 {
    tone(ctx, if on { Tone::Good } else { Tone::Muted })
}

/// The dark "card table" design: ink ground, panel cards and gold as the
/// only accent.
struct Ink {
    page: Color32,
    rail: Color32,
    card: Color32,
    sunken: Color32,
    line: Color32,
    text: Color32,
    widget: Color32,
    hover: Color32,
    pressed: Color32,
    gold: Color32,
    gold_dim: Color32,
    gold_text: Color32,
}

const INK: Ink = Ink {
    page: Color32::from_rgb(15, 18, 24),
    rail: Color32::from_rgb(20, 24, 33),
    card: Color32::from_rgb(26, 31, 41),
    sunken: Color32::from_rgb(11, 14, 19),
    line: Color32::from_rgb(42, 49, 64),
    text: Color32::from_rgb(214, 219, 228),
    widget: Color32::from_rgb(34, 40, 54),
    hover: Color32::from_rgb(44, 51, 66),
    pressed: Color32::from_rgb(52, 60, 77),
    gold: Color32::from_rgb(242, 181, 68),
    gold_dim: Color32::from_rgb(120, 92, 30),
    gold_text: Color32::from_rgb(255, 243, 214),
};

/// Corner rounding of buttons and fields, and of windows and menus.
const WIDGET_ROUNDING: u8 = 7;
const WINDOW_ROUNDING: u8 = 12;

fn dark_visuals() -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    v.panel_fill = INK.page;
    v.window_fill = INK.card;
    v.faint_bg_color = INK.card;
    v.extreme_bg_color = INK.sunken;
    v.window_stroke = egui::Stroke::new(1.0, INK.line);
    v.hyperlink_color = INK.gold;
    v.selection.bg_fill = INK.gold_dim;
    v.selection.stroke = egui::Stroke::new(1.0, INK.gold_text);
    let w = &mut v.widgets;
    w.noninteractive.bg_stroke = egui::Stroke::new(1.0, INK.line);
    w.noninteractive.fg_stroke = egui::Stroke::new(1.0, INK.text);
    for (state, fill) in [
        (&mut w.inactive, INK.widget),
        (&mut w.hovered, INK.hover),
        (&mut w.active, INK.pressed),
        (&mut w.open, INK.hover),
    ] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
    }
    w.hovered.bg_stroke = egui::Stroke::new(1.0, INK.gold_dim);
    rounded(v)
}

fn light_visuals() -> egui::Visuals {
    let mut v = egui::Visuals::light();
    v.hyperlink_color = Color32::from_rgb(138, 90, 0);
    v.selection.bg_fill = Color32::from_rgb(245, 213, 138);
    v.selection.stroke = egui::Stroke::new(1.0, Color32::from_rgb(58, 42, 0));
    rounded(v)
}

fn rounded(mut v: egui::Visuals) -> egui::Visuals {
    let r = egui::CornerRadius::same(WIDGET_ROUNDING);
    let w = &mut v.widgets;
    for state in [
        &mut w.noninteractive,
        &mut w.inactive,
        &mut w.hovered,
        &mut w.active,
        &mut w.open,
    ] {
        state.corner_radius = r;
    }
    v.window_corner_radius = egui::CornerRadius::same(WINDOW_ROUNDING);
    v.menu_corner_radius = r;
    v
}

/// Gold of the active game mode and the selected page.
pub(super) fn gold(ctx: &egui::Context) -> Color32 {
    if ctx.global_style().visuals.dark_mode {
        INK.gold
    } else {
        Color32::from_rgb(138, 90, 0)
    }
}

/// Spacing between elements and inner padding of buttons.
const ITEM_SPACING: egui::Vec2 = egui::vec2(8.0, 6.0);
const BUTTON_PADDING: egui::Vec2 = egui::vec2(10.0, 5.0);
/// Size of a card image on hover.
pub(super) const CARD_IMAGE: egui::Vec2 = egui::vec2(244.0, 340.0);

/// Set spacing and text size for the whole interface.
pub(super) fn apply(ctx: &egui::Context, zoom: f32) {
    ctx.set_visuals_of(egui::Theme::Dark, dark_visuals());
    ctx.set_visuals_of(egui::Theme::Light, light_visuals());
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        ctx.style_mut_of(theme, |style| {
            style.spacing.item_spacing = ITEM_SPACING;
            style.spacing.button_padding = BUTTON_PADDING;
        });
    }
    ctx.set_zoom_factor(zoom);
}
