<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="website/assets/brand/thoixao-lockup-dark.svg">
    <img src="website/assets/brand/thoixao-lockup.svg" alt="Thôi Xao" height="72">
  </picture>
</p>

English | [Tiếng Việt](README.vi.md)

# Thôi Xao

A desktop workspace for people who translate English and Chinese into Vietnamese. Dictionary lookup, editing, terminology, translation memory and export all work offline on macOS and Windows.

![Workspace with the Chinese source, the Vietnamese translation and the AI panel side by side](website/assets/screenshots/workspace.png)

The interface is in Vietnamese. More screenshots are in [`website/assets/screenshots`](website/assets/screenshots).

## Features

**Look up**

- Select text in the source to search the bundled dictionaries: Chinese–Vietnamese, English–Vietnamese, Hán Việt readings and Pinyin. Each result keeps the name of its source.
- Switch the Chinese source to its Hán Việt reading.

**Translate and edit**

- Source and translation are shown side by side, sentence by sentence. Sentences can be merged or split.
- Each confirmed sentence is saved as a version that can be compared and restored.
- Works are organized by chapter, with search across the whole library.
- Reading mode shows a chapter as continuous text, with an optional bilingual column and marks for places to fix.

**Stay consistent**

- Glossary for names and terms, per work or shared, with CSV/TSV import and export.
- Translation memory built from confirmed sentences, with exact and fuzzy matches, concordance search and TMX import and export.
- Vietnamese wording rules (phrases to avoid and their replacements) that are checked without AI.

**Use AI if you want it**

- Translate a sentence, a selection or a whole chapter. Suggestions appear in a separate panel, and you choose what goes into the translation.
- Prompts can include glossary terms and similar sentences from the translation memory. The prompt that was sent can be inspected.
- AI proofreading for spelling, grammar and meaning.
- Presets for Anthropic, OpenAI, Gemini, OpenRouter, Mistral, xAI, Ollama and LM Studio, plus a custom endpoint. Online providers need your own API key, which is stored in the system keychain.

**Import and export**

| Task | Formats |
| --- | --- |
| Import source text | TXT, Markdown, DOCX, pasted text, list of URLs |
| Import bilingual text | CSV, TSV, two-column table in DOCX |
| Send to a reviewer and import the edits | Two-column DOCX, Markdown |
| Export for publishing | DOCX, Markdown, TXT |

## Network use

Works are stored on your computer, and no account is needed. The app connects to the network only when you:

- import from a URL,
- use an AI provider or load its model list and prices,
- check for or install an update.

With an online AI provider, the text and context of each request are sent to the endpoint you configured.

## Requirements

- macOS, on Apple Silicon or Intel, or
- Windows, 64-bit (x64). The installer includes the WebView2 runtime.

## Installation

Download the `.dmg` (macOS) or `.msi` (Windows) from [Releases](https://github.com/vannamhh/ThoiXao/releases/latest). The dictionaries are included.

The installers are not code-signed, so the system shows a warning the first time. Compare the file with `SHA256SUMS.txt` from the same release before opening it.

- **macOS 15 or later:** drag the app to Applications and open it once. Then go to System Settings → Privacy & Security and choose **Open Anyway**.
- **Windows:** in the SmartScreen window, choose **More info**, then **Run anyway**.

[INSTALL.md](INSTALL.md) has the full steps with screenshots (in Vietnamese).

## Usage

1. In the library (**Thư viện**), create a work from files, pasted text or a list of URLs, and check the chapter preview.
2. In the workspace (**Dịch**), translate each sentence. Select source text to look it up.
3. Press `Enter` in the translation to confirm a sentence and move to the next unconfirmed one. `Shift+Enter` adds a line break. Shortcuts can be changed in the settings.
4. Read the chapter in reading mode (**Đọc**), then export it.

Each work is a folder ending in `.atproj`, which you can copy to back it up or move it to another computer.

## Building from source

The app uses Tauri 2, Rust, Vue 3 and TypeScript. CI builds with Node.js 22 and Rust 1.97.1; you also need the [Tauri system dependencies](https://v2.tauri.app/start/prerequisites/).

```sh
npm ci
node scripts/fetch-dicts.mjs   # downloads the dictionaries and checks their SHA-256
npm run tauri -- dev
```

Tests:

```sh
npm test
npm run build                  # needed before cargo test
cargo test --locked --manifest-path src-tauri/Cargo.toml
```

## Changelog

See [Releases](https://github.com/vannamhh/ThoiXao/releases) (in Vietnamese).

## Author

Hoang Nam ([@vannamhh](https://github.com/vannamhh))

## License

The source code is licensed under [GPL-3.0-or-later](COPYING).

The dictionary data is not covered by the GPL. Each source keeps its own terms, and some are still under copyright. See [NOTICE.txt](NOTICE.txt) for the sources and for the font licenses.
