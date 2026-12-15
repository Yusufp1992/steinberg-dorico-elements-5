<h1 align="center">Steinberg Dorico Elements 5 - Score Notation and Playback Software on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-4c9a2a?style=flat&labelColor=161b22" alt="Release v1.0"></p>

<p align="center"><i>Steinberg Dorico Elements 5 - score notation, music engraving, playback engine, MIDI import, layout tools</i></p>

<p align="center"><img src="./assets/cover.png" alt="Steinberg Dorico Elements 5 on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ Get Started on Windows</h2>

<p align="center">
  <a href="https://yusufp1992.github.io/steinberg-dorico-elements-5/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added per-layout part formatting so condensed and full-score layouts can keep independent staff spacing and page margins.
* Improved playback of tied and slurred articulations in HALion Sonic SE so sustained notes no longer retrigger at bar boundaries.
* Fixed a crash when importing MusicXML 4.0 files containing nested tuplets and cross-staff slurs.
* Added a new Condensing Changes lane in Engrave mode for placing manual condensing breaks on specific bar ranges.
* Removed the legacy VST2 plug-in path from the audio engine; hosted instrument slots now load VST3 binaries only.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 5.2.1 | 2025-11-18 | Condensing changes lane, VST3-only audio engine, MusicXML crash fix |
| 5.2.0 | 2025-09-30 | Per-layout part formatting, tied articulation playback, new page templates |
| 5.1.2 | 2025-07-15 | MIDI tempo map import fix, improved drum notation beaming, mixer meter scaling |
| 5.1.0 | 2025-05-06 | Playback engine rework, expressive dynamics curves, faster condensing |
| 5.0.4 | 2025-03-11 | Score export to PDF/A, text frame editing fix, keyboard shortcut remap |

## Core features
​
* Engraves scores in real time with a layout engine that reflows pages as notation is entered.
* Hosts VST3 instrument libraries and applies dynamics, articulations, and tempo maps during playback.
* Imports MusicXML, MIDI, and Dorico Project files with tuplets, slurs, and staff assignments preserved.
* Provides setup, write, engrave, and play modes with keyboard-first note entry and a caret grid.
* Condenses multi-part staves into shared layouts and expands them per part or per layout.
* Exports full scores and individual parts to PDF, PNG, SVG, and MusicXML.
* Supports drum and percussion notation with unpitched staff sets and playback instrument mapping.
* Ships with HALion Sonic SE and bundled sound libraries for piano, strings, brass, and percussion.

## Migration from previous versions

Dorico Elements 5 projects cannot be opened by Dorico Elements 4, so keep a Dorico Elements 4 install on hand if you need to reopen older sessions. The audio engine now hosts VST3 plug-ins only, and any VST2 instrument slots in existing projects load empty until replaced. Preferences moved from the per-user Steinberg folder to the current user's AppData Roaming path, and the old location is read only for first-run migration.

Before upgrading, export each open project to a Dorico Project archive and copy your custom page templates and expression maps out of the Dorico Elements 4 preferences folder. Run the Dorico Elements 5 installer from the previous installation's Steinberg Download Manager entry, then let the first launch import preferences from the detected earlier version. If the import prompt does not appear, use File, Import, Preferences in Dorico Elements 5 to point at the backup folder.

## FAQ

### Can Dorico Elements 5 open projects saved in Dorico Pro 5?

Yes. Dorico Elements 5 opens Dorico Pro 5 projects directly, and elements outside the Elements feature set are kept in the file for later editing in Pro.

### Which VST plug-ins can I load into the Dorico Elements 5 audio engine?

The audio engine loads 64-bit VST3 plug-ins registered in the standard Windows Steinberg VST3 path. VST2 binaries are not scanned and do not appear in the instrument slot list.

### Does Dorico Elements 5 still support printing individual parts from condensed layouts?

Condensed layouts expand automatically per part when you print or export, and per-layout formatting added in 5.2 keeps staff spacing intact for each part output.
​
### How do I move custom expression maps from Dorico Elements 4 into version 5?
​
Copy the expression map files from the Dorico Elements 4 preferences folder into the Dorico Elements 5 preferences folder, then relaunch so the maps appear in the Expressions list.

## Notes

Steinberg and Dorico are trademarks of Steinberg Media Technologies GmbH. Windows is a trademark of Microsoft Corporation. Feature availability and module counts vary by license tier; see the Steinberg product page for the current Dorico Elements 5 specification.

<!-- m:dec1cd73f8 -->

