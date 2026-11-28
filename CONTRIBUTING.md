# Contributing to Ecco

Thanks for wanting to help! Bug reports, ideas, translations and code are all welcome.

## Reporting a bug or suggesting a feature

Use the [issue forms](../../issues/new/choose). For a bug, please include your Ecco version (Settings → About), your Windows version and the steps to reproduce it. A screenshot helps a lot.

## Improving a translation

All interface texts live in one file per language, in `src/lib/i18n/locales/<code>.ts` (`en`, `zh`, `hi`, `es`, `ar`, `fr`, `bn`, `pt`, `ru`, `ur`). French is the reference language: a missing text falls back to French.

- Fix the sentence, and keep placeholders in braces (such as `{n}`, `{name}` or `{version}`) exactly as they are.
- Plurals use keys ending in `.one` and `.other` (plus `.few` and `.many` in Russian, `.zero` and `.two` in Arabic).
- For Arabic and Urdu, please check the result in the app, since the layout is mirrored.

Then open a pull request. To see your change, pick the language in Settings → Language.

## Working on the code

### Requirements

1. [Rust](https://rustup.rs) (MSVC toolchain) and the Build Tools for Visual Studio with "Desktop development with C++".
2. [Node.js](https://nodejs.org) 20 or newer.
3. WebView2, which ships with Windows 10 and 11.

### Running Ecco

```powershell
npm install
npm run tauri dev      # dev mode with hot reload
npm run tauri build    # builds the installer in src-tauri\target\release\bundle\
```

To work on the interface without Rust, run `npm run dev` and open http://localhost:1420. The app then runs in your browser with sample data.

You can also build the Windows installer from Linux: `npm run tauri build -- --target x86_64-pc-windows-gnu` (needs the `mingw-w64` and `nsis` packages).

### Tests and checks

```bash
npm run check                 # TypeScript and Svelte
cd src-tauri && cargo test    # Rust
```

Some Rust tests need real audio files. Point `SONORA_FIXTURES` to a folder containing a `music/` subfolder to run them too.

### Project layout

```
src/                  Interface (Svelte)
  lib/components/     Shared components: sidebar, player bar, lists, menus
  lib/views/          One view per screen
  lib/settings/       Settings sections
  mini/               Mini player window
src-tauri/src/        Native side (Rust): library, audio engine, tags,
                      lyrics, stats, equalizer, Windows integration
```

### Guidelines

- Keep the app light: lists must stay smooth with 50,000 tracks, and memory use low.
- Never modify the user's audio files. Metadata fixes are stored by Ecco.
- Every visible text goes through the translation files, never hard-coded.
- Write commit messages in English, in the imperative ("Add…", "Fix…").
- One topic per pull request, with a short description and a screenshot for visual changes.

By contributing, you agree that your work is released under the [MIT license](LICENSE) of the project.
