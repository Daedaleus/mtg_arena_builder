//! Reading decklists and checking them against the collection; `brawl`
//! checks the Brawl rules (commander, size, one copy, colours, legality).

use std::collections::{HashMap, HashSet};

use crate::carddb::{CardDb, GrpId, Rarity};

pub mod brawl;
pub use brawl::BrawlProblem;

#[derive(Clone, Debug, PartialEq)]
pub struct DeckEntry {
    pub qty: u32,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Deck {
    /// Main deck, including the commander (it needs wildcards too).
    pub main: Vec<DeckEntry>,
    pub side: Vec<DeckEntry>,
    /// Names of the main deck entries that are the commander (Brawl); empty
    /// for decks without a commander.
    pub commander: Vec<String>,
}

impl Deck {
    /// A Brawl deck: it has a commander.
    pub fn is_brawl(&self) -> bool {
        !self.commander.is_empty()
    }
}

/// Splits a line like `4 Watery Grave` or `4 Watery Grave (EOE) 261`.
fn parse_entry(line: &str) -> Option<DeckEntry> {
    let (qty, rest) = line.split_once(char::is_whitespace)?;
    let qty: u32 = qty.trim_end_matches(['x', 'X']).parse().ok()?;
    let mut name = rest.trim();
    // Remove the Arena suffix "(SET) number"
    if let Some(open) = name.rfind(" (") {
        let tail = &name[open + 2..];
        if let Some(close) = tail.find(')') {
            let set = &tail[..close];
            if !set.is_empty() && set.len() <= 6 && set.chars().all(|c| c.is_ascii_alphanumeric()) {
                name = name[..open].trim();
            }
        }
    }
    (qty > 0 && !name.is_empty()).then(|| DeckEntry {
        qty,
        name: name.to_string(),
    })
}

/// Reads lists in Arena and MTGO text format.
pub fn parse(text: &str) -> Deck {
    let mut deck = Deck::default();
    let mut in_side = false;
    let mut in_commander = false;
    let mut saw_blank_after_main = false;
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() {
            saw_blank_after_main = !deck.main.is_empty();
            continue;
        }
        match line.to_lowercase().trim_end_matches(':') {
            heading @ ("deck" | "commander" | "mainboard" | "main") => {
                in_side = false;
                in_commander = heading == "commander";
                saw_blank_after_main = false;
                continue;
            }
            "sideboard" | "companion" | "side" => {
                in_side = true;
                in_commander = false;
                continue;
            }
            _ => {}
        }
        let Some(entry) = parse_entry(line) else {
            continue;
        };
        if in_commander {
            deck.commander.push(entry.name.clone());
            deck.main.push(entry);
            continue;
        }
        // MTGO export without a heading: an empty line separates the sideboard.
        if saw_blank_after_main {
            in_side = true;
            saw_blank_after_main = false;
        }
        if in_side {
            deck.side.push(entry)
        } else {
            deck.main.push(entry)
        }
    }
    deck
}

#[derive(Clone, Debug)]
pub struct LineEval {
    pub qty: u32,
    pub name: String,
    /// Key in the card database; `None` = the card doesn't exist in Arena.
    pub key: Option<String>,
    pub side: bool,
    /// The commander of a Brawl deck.
    pub commander: bool,
    pub rarity: Rarity,
    /// Owned in total (all printings).
    pub owned: u32,
    pub missing: u32,
    pub basic: bool,
}

#[derive(Clone, Debug, Default)]
pub struct DeckEval {
    pub lines: Vec<LineEval>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Summary {
    pub total: u32,
    pub missing: u32,
    /// Missing cards per rarity (common, uncommon, rare, mythic).
    pub need: [u32; 4],
    /// Cards that don't exist in Arena at all.
    pub unavailable: u32,
}

impl Summary {
    pub fn percent(&self) -> f32 {
        if self.total == 0 {
            0.0
        } else {
            100.0 * (self.total - self.missing) as f32 / self.total as f32
        }
    }

    /// Rarity whose wildcards fall shortest for the missing cards, and by
    /// how many; `None` if the wildcards suffice.
    pub fn bottleneck(&self, wildcards: [u32; 4]) -> Option<(Rarity, u32)> {
        (0..4)
            .map(|i| (i, self.need[i].saturating_sub(wildcards[i])))
            .filter(|(_, short)| *short > 0)
            .max_by_key(|(i, short)| (*short, *i))
            .map(|(i, short)| (Rarity::WILDCARDS[i], short))
    }

    /// Do the available wildcards suffice to craft everything missing?
    pub fn craftable(&self, wildcards: [u32; 4]) -> bool {
        self.unavailable == 0 && (0..4).all(|i| self.need[i] <= wildcards[i])
    }

    pub fn complete(&self) -> bool {
        self.missing == 0
    }
}

pub fn evaluate(deck: &Deck, db: &CardDb, owned: &HashMap<String, u32>) -> DeckEval {
    let mut remaining: HashMap<String, u32> = HashMap::new();
    let mut lines = Vec::new();
    let entries = deck
        .main
        .iter()
        .map(|e| (e, false))
        .chain(deck.side.iter().map(|e| (e, true)));
    for (entry, side) in entries {
        let key = db.resolve(&entry.name);
        let mut line = LineEval {
            qty: entry.qty,
            name: entry.name.clone(),
            key: key.clone(),
            side,
            commander: !side && deck.commander.contains(&entry.name),
            rarity: Rarity::Token,
            owned: 0,
            missing: entry.qty,
            basic: false,
        };
        if let Some(key) = key {
            let rep = db.representative(&key);
            line.name = rep.map(|c| c.name.clone()).unwrap_or(line.name);
            line.basic = rep.is_some_and(|c| c.basic);
            line.rarity = db.craft_rarity(&key);
            line.owned = owned.get(&key).copied().unwrap_or(0);
            if line.basic {
                // Arena provides basic lands without limit.
                line.missing = 0;
            } else {
                let left = remaining.entry(key).or_insert(line.owned);
                let used = (*left).min(entry.qty);
                *left -= used;
                line.missing = entry.qty - used;
            }
        }
        lines.push(line);
    }
    DeckEval { lines }
}

impl DeckEval {
    /// Summary. `replaced` returns per line how many missing copies are
    /// covered by a replacement card.
    pub fn summary(&self, include_side: bool, replaced: impl Fn(&LineEval) -> u32) -> Summary {
        let mut s = Summary::default();
        for line in self.lines.iter().filter(|l| include_side || !l.side) {
            s.total += line.qty;
            let missing = line.missing.saturating_sub(replaced(line));
            s.missing += missing;
            if missing == 0 {
                continue;
            }
            if line.key.is_none() {
                s.unavailable += missing;
            } else if line.rarity.needs_wildcard() {
                s.need[line.rarity.wildcard_slot()] += missing;
            }
        }
        s
    }
}

/// Creates text for "Import" in Arena. `replacement` optionally returns the
/// replacement (name, count) for missing copies of a line.
pub fn export_arena(
    eval: &DeckEval,
    db: &CardDb,
    collection: Option<&HashMap<GrpId, u32>>,
    with_sets: bool,
    include_side: bool,
    replacement: impl Fn(&LineEval) -> Option<(String, u32)>,
) -> String {
    let fmt = |key: Option<&str>, name: &str, qty: u32| -> String {
        let card = key.and_then(|k| {
            // Prefer a printing you own.
            let owned_print = db
                .printings(k)
                .iter()
                .filter(|g| collection.is_some_and(|c| c.get(*g).copied().unwrap_or(0) > 0))
                .filter_map(|g| db.cards.get(g))
                .next_back();
            owned_print.or_else(|| db.representative(k))
        });
        match card {
            Some(c) if with_sets && !c.set.is_empty() && !c.collector.is_empty() => {
                format!("{qty} {} ({}) {}", c.name, c.set, c.collector)
            }
            Some(c) => format!("{qty} {}", c.name),
            None => format!("{qty} {name}"),
        }
    };
    let mut out = String::from("Deck\n");
    let mut side_started = false;
    for line in &eval.lines {
        if line.side {
            if !include_side {
                break;
            }
            if !side_started {
                out.push_str("\nSideboard\n");
                side_started = true;
            }
        }
        let (rep_qty, rep_name) = match replacement(line) {
            Some((name, n)) => (n.min(line.missing), Some(name)),
            None => (0, None),
        };
        let keep = line.qty - rep_qty;
        if keep > 0 {
            out.push_str(&fmt(line.key.as_deref(), &line.name, keep));
            out.push('\n');
        }
        if let Some(name) = rep_name.filter(|_| rep_qty > 0) {
            out.push_str(&fmt(db.resolve(&name).as_deref(), &name, rep_qty));
            out.push('\n');
        }
    }
    out
}

/// In how many lists does each card appear (card key -> number of lists)?
/// For deck building: cards from tournament lists count as stronger.
pub fn usage_counts<'a>(evals: impl IntoIterator<Item = &'a DeckEval>) -> HashMap<String, u32> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    for eval in evals {
        let keys: HashSet<&String> = eval.lines.iter().filter_map(|l| l.key.as_ref()).collect();
        for key in keys {
            *counts.entry(key.clone()).or_insert(0) += 1;
        }
    }
    counts
}

#[cfg(test)]
#[path = "../tests/deck.rs"]
mod tests;
