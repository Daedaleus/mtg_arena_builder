<div align="center">

<img src="assets/icon.png" alt="" width="96">

# MTG Arena Builder

**A companion for MTG Arena: which decks you can build from your collection, what to craft next and how to play better.**

[![Release](https://img.shields.io/github/v/release/Daedaleus/mtg_arena_builder)](https://github.com/Daedaleus/mtg_arena_builder/releases/latest)
[![CI](https://github.com/Daedaleus/mtg_arena_builder/actions/workflows/ci.yml/badge.svg)](https://github.com/Daedaleus/mtg_arena_builder/actions/workflows/ci.yml)
[![Audit](https://github.com/Daedaleus/mtg_arena_builder/actions/workflows/audit.yml/badge.svg)](https://github.com/Daedaleus/mtg_arena_builder/actions/workflows/audit.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)](#license)

[Download](https://github.com/Daedaleus/mtg_arena_builder/releases/latest) ·
[Quick start](#quick-start) ·
[Documentation](#documentation) ·
[Report a bug](https://github.com/Daedaleus/mtg_arena_builder/issues)

</div>

![Start page: the deck you can play now, your wildcards, almost finished decks and your recent games](docs/screenshots/start.png)

A desktop app for **Magic: The Gathering Arena** players who would rather not
build decks themselves. It compares current tournament decks with your own
collection, builds decks from the cards you own, analyses your games and gives
hints during a match in a small companion window.

## Features

- **What you can play now:** the start page shows the tournament deck closest
  to done, your wildcards and what holds you back
- **Tournament decks** from MTGTop8 and magic.gg with what your collection is
  missing, replacement cards you own and a *budget version*
- **Wildcard plan:** what you can craft now and in which order the rest follows
- **Decks from your collection:** 60-card decks per colour, or Brawl decks
  around a commander you own
- **Sample hands:** every deck played 1000 times – are lands or colours
  missing, who is ahead after turn 6?
- **Your games analysed:** typical mistakes with examples, your play style,
  opponents, rank and win rate per deck
- **Improve deck:** land check, swap suggestions and how you actually use each
  card
- **Companion window** during a match: turn suggestion, safe attacks, lethal
  damage, blocks and warnings – it never acts in the game
- **Every game mode:** Standard, Historic, Explorer, Alchemy, Timeless, Brawl,
  Standard Brawl and Limited
- **In English and German**, card names and images included

## Installation

Download the file for your system from the
[latest release](https://github.com/Daedaleus/mtg_arena_builder/releases/latest)
and start it. Nothing has to be installed.

| System | File | Note |
|---|---|---|
| Windows (x64) | `mtg_arena_builder-windows-x64.exe` | Not code-signed. If SmartScreen warns: *More info* > *Run anyway* |
| Linux (x64) | `mtg_arena_builder-linux-x64` | Make it executable with `chmod +x`. Compiled and tested in CI, not yet tried in real use |

macOS is only checked in CI; build it from source, see
[CONTRIBUTING.md](CONTRIBUTING.md).

<details>
<summary>Verify the download</summary>

Every release file is built by GitHub Actions from the tagged commit, scanned
for malware (ClamAV, plus Microsoft Defender for Windows) and comes with
checksums (`SHA256SUMS.txt`) and a signed build provenance attestation. With
the [GitHub CLI](https://cli.github.com):

```
gh attestation verify <file> --repo Daedaleus/mtg_arena_builder
```

</details>

## Quick start

1. **Enable detailed logs in Arena:** *Options* > *Account* > *Detailed Logs
   (Plugin Support)*, then restart Arena. Without them there are no game
   analyses and no companion.
2. **Start the app** and choose your game mode at the top.
3. **Read your collection:** start Arena, go to the main menu and click
   *Update collection*. Windows asks for administrator rights for this one
   step.
4. **Find a deck:** the start page shows what you can play right now; under
   *Decks* you find all tournament decks with what you are missing.
5. **Play** – with the *Companion* switched on at the bottom left if you like.
   Afterwards *My games* shows what went well and what to work on.

Language and colours follow your system; *Settings* changes the language.

## Documentation

| Page | Content |
|---|---|
| [Features in detail](docs/features.md) | All areas, screenshots, sample hands, companion, where the data comes from |
| [Contributing](CONTRIBUTING.md) | Building, tests, command line, commit format, releases |

## Privacy

Everything stays on your computer in `%APPDATA%\mtg_arena_builder\data`
(Linux: the corresponding data directory): settings, the last read collection,
all analysed games and the cache. The app reads your collection *read-only*
from Arena's memory via [mtga-reader](https://github.com/mtgatool/mtga-reader)
and your games from Arena's log; Arena itself is never modified. Use at your
own risk.

On the internet it only fetches public pages – MTGTop8, magic.gg and Scryfall –
and caches them. Nothing about you or your games is sent anywhere.

## Contributing

Bug reports and ideas are welcome as
[issues](https://github.com/Daedaleus/mtg_arena_builder/issues), see
[CONTRIBUTING.md](CONTRIBUTING.md). Please report security problems privately,
see [SECURITY.md](SECURITY.md).

## License

[GPL-3.0-or-later](LICENSE) (required by mtga-reader).

MTG Arena Builder is unofficial Fan Content permitted under the
[Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy).
Not approved/endorsed by Wizards. Portions of the materials used are property
of Wizards of the Coast. ©Wizards of the Coast LLC.
