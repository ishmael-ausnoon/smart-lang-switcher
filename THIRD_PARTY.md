# Third-Party Notices & Attributions

Smart Lang Switcher (`sls`) is licensed under the [MIT License](LICENSE).  
This project incorporates dictionary data and builds upon ideas and open-source crates listed below.

---

## Embedded Dictionaries

1. **PyThaiNLP Thai Word List (`dict/source_th.txt`)**
   - Source: [PyThaiNLP/pythainlp](https://github.com/PyThaiNLP/pythainlp) (`pythainlp/corpus/words_th.txt`)
   - License: **Apache License 2.0**
   - Supplemented with curated everyday Thai words from the Smart Lang Switcher prototype.

2. **English Word List (`dict/source_en.txt`)**
   - Source: [first20hours/google-10000-english](https://github.com/first20hours/google-10000-english) (`20k.txt`), cross-checked against [dwyl/english-words](https://github.com/dwyl/english-words) (`words_alpha.txt`, Unlicense), and supplemented with curated developer/office terms.
   - License: **MIT License** (Google 10000 English data derived from Google Web Trillion Word Corpus; `words_alpha.txt` under Unlicense).

---

## Rust Crates

- [`windows-sys`](https://github.com/microsoft/windows-rs) — MIT OR Apache-2.0
- [`serde`](https://github.com/serde-rs/serde) — MIT OR Apache-2.0
- [`toml`](https://github.com/toml-rs/toml) — MIT OR Apache-2.0
- [`winresource`](https://github.com/mxre/winres) (build-time only) — MIT

---

## Open-Source Inspirations

- **[k-affan-th/RightType](https://github.com/k-affan-th/RightType)** — Atomic `SendInput`, `Shift+Backspace` undo, per-app rules, Sleep/Resume hook watchdog, static CRT.
- **[chillx2/pimpid](https://github.com/chillx2/pimpid)** — Non-activating Mini OSD, barcode burst guard, smart guards (terminal/password/fullscreen).
- **[kittipongint/cursor-lingo](https://github.com/kittipongint/cursor-lingo)** — Near-caret language feedback design.
- **[kertser/KeyboardSwitcher](https://github.com/kertser/KeyboardSwitcher)** — Per-window language memory.
- **[stokrattt/EN-UA_Switcher](https://github.com/stokrattt/EN-UA_Switcher)** & **RightLang** — Built-in accuracy benchmarking and `Shift+CapsLock` selection switching.
