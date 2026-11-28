<p align="center">
  <img src="docs/assets/logo.png" width="112" alt="Ecco logo">
</p>

<h1 align="center">Ecco</h1>

<p align="center">
  <b>Your music, on your PC, in a player that actually looks good.</b><br>
  A fast, modern alternative to the Windows Media Player for your local music library.
  The companion app of <a href="https://github.com/JemaTHD/EccoDL">EccoDL</a>, To Download YouTube Playlist in different format.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D4?logo=windows&logoColor=white" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/version-1.0.0-7c5cff" alt="Version 1.0.0">
  <img src="https://img.shields.io/badge/languages-10-2ea44f" alt="10 languages">
  <img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT license">
  <img src="https://img.shields.io/badge/built%20with-Tauri%20%C2%B7%20Svelte%20%C2%B7%20Rust-orange" alt="Built with Tauri, Svelte and Rust">
</p>

<p align="center">
  <a href="#download">Download</a> ·
  <a href="#features">Features</a> ·
  <a href="#languages">Languages</a> ·
  <a href="#built-with">Built with</a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="CONTRIBUTING.md">Contributing</a>
</p>

<p align="center">
  <img src="docs/assets/screenshot-home.png" alt="Ecco home screen" width="900">
</p>

## About Ecco

Ecco plays the music you already own: MP3, FLAC, WAV, OGG, M4A/AAC and AIFF files stored on your computer. Point it at your music folders and it turns them into a clean library with covers, albums, artists, playlists and lyrics, wrapped in a translucent glass design inspired by Apple Music on visionOS.

No account, no subscription, no ads. Your files stay where they are.

## Download

1. Download the latest `Ecco_<version>_x64-setup.exe` from the [Releases](../../releases) page.
2. Run it. The installer lets you pick **your language**, the install folder, the app icon and the shortcuts. No administrator rights are needed.
3. Windows may show "Windows protected your PC" because the installer isn't signed yet: click **More info**, then **Run anyway**.

Requires Windows 10 or 11 (64-bit).

## Features

**Your whole library, instantly.**
Add as many music folders as you like. Ecco finds your albums, artists and covers on its own, stays smooth even with tens of thousands of tracks, and only rereads what changed the next time you open it.

**Playback that just works.**
Play, pause, skip, seek, shuffle and repeat, with a queue you can reorder. Tracks follow each other without any silence (gapless playback), and Ecco remembers where you left off.

**A 10-band equalizer.**
Tune the sound yourself or start from presets like Rock, Pop, Jazz, Bass or Vocal.

**Playlists your way.**
Create, rename and reorder playlists with drag and drop, give them your own photo, or turn a whole folder into a playlist that fills itself as you add music to it.

**Synced lyrics.**
Open the lyrics view and follow along: the current line lights up, and clicking any line jumps to it.

**Coverflow.**
Browse your queue as floating 3D cards that slide into place when the song changes.

**Your listening recap.**
A "Wrapped" style summary of your listening time, top tracks, top artists and listening habits, over the last 7 days, 30 days, 12 months, this year or all time.

**Clean up messy tags.**
Wrong album name, missing year, no cover? Ecco looks the album up in the MusicBrainz database, shows you a before/after preview and fetches the official cover. A "To review" page points out albums that look wrong. Your audio files are never modified, and you can always go back.

**Favorites and pins.**
Heart the songs you love and pin tracks or playlists so they're always one click away on the home screen.

**Feels at home on Windows.**
Keyboard media keys, the Windows media overlay, a mini player in the notification area and play/pause buttons in the taskbar preview.

**Make it yours.**
Choose between three app icons (Ocean, Mint and Black gold) and switch languages at any time from the settings.

**Light on your PC.**
Ecco is a small native app, not a full web browser in disguise. It starts quickly and keeps memory use low, even with a large library.

### Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| <kbd>Space</kbd> | Play / pause |
| <kbd>Ctrl</kbd> + <kbd>←</kbd> / <kbd>→</kbd> | Previous / next track |
| <kbd>Ctrl</kbd> + <kbd>F</kbd> | Search |
| <kbd>Alt</kbd> + <kbd>←</kbd> | Go back |

## Screenshots

<table>
  <tr>
    <td><img src="docs/assets/screenshot-lyrics.png" alt="Synced lyrics"></td>
    <td><img src="docs/assets/screenshot-coverflow.png" alt="Coverflow"></td>
  </tr>
  <tr>
    <td align="center">Synced lyrics</td>
    <td align="center">Coverflow</td>
  </tr>
  <tr>
    <td><img src="docs/assets/screenshot-stats.png" alt="Listening recap"></td>
    <td><img src="docs/assets/screenshot-equalizer.png" alt="Equalizer"></td>
  </tr>
  <tr>
    <td align="center">Listening recap</td>
    <td align="center">Equalizer</td>
  </tr>
</table>

## Languages

Ecco speaks the ten most spoken languages in the world. Pick yours in the installer, and change it any time in the settings.

| | | |
| --- | --- | --- |
| English | 中文 (Mandarin Chinese) | हिन्दी (Hindi) |
| Español (Spanish) | العربية (Arabic) | Français (French) |
| বাংলা (Bengali) | Português (Portuguese) | Русский (Russian) |
| اردو (Urdu) | | |

Arabic and Urdu are displayed right to left, with the whole interface mirrored.

<p align="center">
  <img src="docs/assets/screenshot-arabic.png" alt="Ecco in Arabic, with the interface mirrored right to left" width="720">
</p>

Spotted a clumsy translation? [Open an issue](../../issues/new/choose) or a pull request, it helps a lot.

## Built with

| | |
| --- | --- |
| **Languages** | Rust, TypeScript, Svelte, CSS |
| **App framework** | [Tauri 2](https://tauri.app) (native Windows app using WebView2) |
| **Interface** | [Svelte 5](https://svelte.dev), [Vite](https://vite.dev), [Lucide](https://lucide.dev) icons, Inter / SF Pro fonts |
| **Audio** | [rodio](https://github.com/RustAudio/rodio) and [Symphonia](https://github.com/pdeljanov/Symphonia) |
| **Tags and covers** | [lofty](https://github.com/Serial-ATA/lofty-rs), [image](https://github.com/image-rs/image) |
| **Library** | SQLite through [rusqlite](https://github.com/rusqlite/rusqlite) |
| **Online data** | [MusicBrainz](https://musicbrainz.org), [Cover Art Archive](https://coverartarchive.org), [LRCLIB](https://lrclib.net) |
| **Installer** | NSIS |

Want to build Ecco yourself? Everything you need is in [CONTRIBUTING.md](CONTRIBUTING.md).

## Related project

**[Ecco DL](https://github.com/JemaTHD/EccoDL)** downloads YouTube playlists as tagged MP3 or M4A files, ready to drop into your Ecco library.

## Contributing

Bug reports, ideas and translations are all welcome. Please read the [contributing guide](CONTRIBUTING.md) before opening a pull request, and follow the [code of conduct](CODE_OF_CONDUCT.md).

## Security

If you find a security issue, please don't open a public issue. See [SECURITY.md](SECURITY.md) for how to report it privately.

## How this project was made

I'm gatien, and Ecco is my personal project. I designed it, chose every feature and tested it on my own music, and I used AI ([Claude](https://claude.ai), by Anthropic) as a coding assistant to help me write the code, the translations and this documentation.

## License

Ecco is open source under the [MIT license](LICENSE).

Album covers, lyrics and metadata fetched online belong to their respective owners and are provided by MusicBrainz, the Cover Art Archive and LRCLIB.
