# Biblical

A terminal-based reader for sacred and ancient texts with deep vim-like navigation and scholarly features.

## Features

- **Vim-style navigation** - `j/k` verses, `{/}` chapters, `[[/]]` books, `gg/G` first/last
- **Multiple display modes** - Hebrew, English glosses, or interlinear (`yot` to toggle)
- **Word study** - Select words with `v`, view morphology, Strong's numbers
- **Concordance** - `*` on a word to see all occurrences, `yoc` to toggle panel
- **Personal notes** - Annotate verses and words, `yon` to toggle notes panel
- **Unimpaired-style toggles** - `[x` on, `]x` off, `yox` toggle

## Installation

```bash
cargo build --release
./target/release/biblical download all
./target/release/biblical
```

## Keybindings

| Keys | Action |
|------|--------|
| `j/k` | Next/previous verse |
| `{/}` | Next/previous chapter |
| `[[/]]` | Next/previous book |
| `gg/G` | First/last verse |
| `v` | Word select mode |
| `/` | Search |
| `:e Gen 1:1` | Go to reference |
| `yot` | Toggle display mode (Hebrew/English/Interlinear) |
| `yon` | Toggle notes panel |
| `yoc` | Toggle concordance |
| `yos` | Toggle Strong's numbers |
| `q` | Quit |

## Notes

Add personal annotations in `notes/`:

```
notes/
├── verses/gen-6-2.md      # Notes on specific verses
├── words/H1121.md         # Notes on Hebrew words (by Strong's)
└── concepts/polarity.md   # Thematic studies
```

## License

MIT

---

## Acknowledgments & Data Sources

This project is made possible by the generous work of scholars and open-source contributors who have made biblical texts and data freely available.

### Primary Texts

**Open Scriptures Hebrew Bible (OSHB)**
- Source: https://github.com/openscriptures/morphhb
- License: CC-BY 4.0 (morphology), Public Domain (WLC base text)
- The Westminster Leningrad Codex with morphological analysis
- Thanks to the Open Scriptures community

**Open Hebrew Bible Project**
- Source: https://github.com/eliranwong/OpenHebrewBible
- License: CC-BY 4.0
- English glosses and interlinear alignment data (BHSA/ETCBC)
- Thanks to Eliran Wong and the ETCBC team at VU Amsterdam

**Byzantine Majority Text**
- Source: https://github.com/byztxt/byzantine-majority-text
- License: Public Domain
- The Robinson-Pierpont Byzantine Greek New Testament
- Thanks to Maurice A. Robinson and William G. Pierpont

**Swete's Septuagint (LXX)**
- Source: https://github.com/jtauber/swete-lxx
- License: Public Domain
- Henry Barclay Swete's edition of the Greek Old Testament
- Thanks to James Tauber for digitization

### Supplementary Data

**Moseley Bible Timeline**
- Source: https://zenodo.org/records/17331418
- License: CC-BY 4.0
- "Just in Time: The Definitive Reconstruction of Biblical Chronology"
- Thanks to the author for making this chronological research freely available

### Tools & Infrastructure

- [Ratatui](https://github.com/ratatui-org/ratatui) - Terminal UI framework
- [Crossterm](https://github.com/crossterm-rs/crossterm) - Terminal manipulation

---

*If you use this software in your research or projects, please consider citing the original data sources listed above.*
