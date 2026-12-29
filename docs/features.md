# Features in detail

Choose your **game mode** at the top (Standard, Historic, Explorer, Alchemy,
Timeless, Brawl, Standard Brawl or Limited): the areas in the rail on the left
only show what fits it – decks, games and deck checks of that mode.

## Areas

| Area | What it does |
|---|---|
| **Start** | What you can play right now: the tournament deck closest to done, your wildcards and what holds you back, almost finished archetypes, your recent games and the mistake to work on. |
| **Decks › Tournament decks** | Archetypes and decklists from MTGTop8 per format. Shows what your collection is missing and whether your wildcards are enough; replacement cards from your collection, *Build budget version*, a **wildcard plan** (what you can craft now and in which order the rest follows), **sample hands** and export for the Arena import. |
| **Decks › Official events** | Decklists from magic.gg: World Championship, Arena Championship, Regional Championships and the weekly ranked decks. Archetypes are recognised from the MTGTop8 lists. |
| **Decks › From my collection** | Builds 60-card decks per colour or colour pair using only cards you own (mana curve, creatures, removal, matching lands). In Brawl: one-copy decks around an owned commander in its colours. |
| **Decks › Import** | Paste any decklist and check it against your collection; Brawl lists with a commander are also checked against the Brawl rules (size, one copy, colours, legality). |
| **My games** | Analysis of the Arena log in sub tabs: an **overview** with key figures and the most common mistakes with an example, **improve** (all typical mistakes: "land not played", "better play available", "safe attack skipped" …), your **play style** with matching tournament decks, **opponents**, the game list and **progress** (constructed and limited rank, win rate per deck). |
| **Improve deck** | Per deck in collapsible sections: land check and sample hands, swap suggestions, comparison with the matching tournament archetype and card usage. |

<table>
  <tr>
    <td><img src="screenshots/tournament-decks.png" alt="Tournament decks: what your collection is missing for a deck, wildcards and replacements"></td>
    <td><img src="screenshots/my-games.png" alt="My games: key figures and the most common mistakes with examples"></td>
  </tr>
  <tr>
    <td align="center"><em>Tournament decks</em> – what you are missing</td>
    <td align="center"><em>My games</em> – what to improve</td>
  </tr>
  <tr>
    <td><img src="screenshots/improve-deck.png" alt="Improve deck: land check, swap suggestions and card usage"></td>
    <td><img src="screenshots/from-my-collection.png" alt="From my collection: decks built only from cards you own"></td>
  </tr>
  <tr>
    <td align="center"><em>Improve deck</em> – how you use each card</td>
    <td align="center"><em>From my collection</em> – decks from cards you own</td>
  </tr>
  <tr>
    <td><img src="screenshots/official-events.png" alt="Official events: decklists from magic.gg"></td>
    <td></td>
  </tr>
  <tr>
    <td align="center"><em>Official events</em> – decklists from magic.gg</td>
    <td></td>
  </tr>
</table>

## Sample hands

Sample hands play a deck 1000 times up to turn 6 (mulligan, land drops,
spells following the turn suggestion) against a fast opponent and show how
often lands or colours are missing, how much mana is used and who is ahead
after turn 6. With enough recorded games you also get a personal comparison
up to turn 10 against *your* real opponents – once with the suggested plays
and once the way you actually play.

## Companion window

Switch it on at the bottom of the rail. It follows the Arena log live:
mulligan advice, turn suggestion (land and spells with colour check), safe
attacks, lethal damage, block suggestions and warnings about likely combat
tricks. Suggestions and warnings stand out in coloured boxes. It never acts
in the game.

## Where the data comes from

- **Collection:** read *read-only* from Arena's memory via
  [mtga-reader](https://github.com/mtgatool/mtga-reader), like other Arena
  trackers do. This is the only step that needs administrator rights. Arena
  itself is never modified.
- **Games and rank:** Arena's `Player.log`.
- **Card data:** Arena's local card database (`Raw_CardDatabase_*.mtga`).
- **Tournament decks and legality:** [MTGTop8](https://www.mtgtop8.com) (at
  most one request every 5 s), [magic.gg](https://magic.gg/decklists) and
  [Scryfall](https://scryfall.com); everything is cached.
