<h1 align="center">Foundry Hieroplayer 15 - Media Review and Playback Tool on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-166534?style=flat" alt="Version 2026"></p>

<p align="center"><i>Foundry Hieroplayer 15 - media playback, asset review, proxy transcoding, audio sync</i></p>

<p align="center"><img src="./assets/cover.png" alt="Foundry Hieroplayer 15 on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ One-Click Setup</h2>

<p align="center">
  <a href="https://souzaalan41.github.io/foundry-hieroplayer-15/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added frame-accurate A/B compare mode to the Playback menu for side-by-side review of two clips on the same timeline position.
* Fixed a scrub stall that occurred on ProRes 4444 XQ files longer than 90 minutes when the timeline cache was set below 8 GB.
* Improved proxy transcoding throughput by roughly 30 percent on multi-core systems by parallelizing DNxHR and H.264 proxy generation.
* Added support for reading ARRIRAW 1.4 and Blackmagic RAW 4.6 clips without a prior conversion pass.
* Removed the legacy 32-bit audio mixer panel; all audio routing now runs through the unified Sync panel.

## Recent releases

| Version | Date | Highlights |
|---|---|---|
| 15.4.2 | 2026-02-18 | A/B compare mode, ARRIRAW 1.4 and BRAW 4.6 reading |
| 15.4.1 | 2026-01-27 | Proxy transcode speedup, scrub stall fix for long ProRes |
| 15.4.0 | 2025-12-09 | Unified audio Sync panel, timeline cache rework |
| 15.3.4 | 2025-10-21 | SRT and VTT subtitle import, marker color filters |
| 15.3.3 | 2025-09-02 | QuickTime timecode offset fix, GPU decode fallback |

## Core features

* Plays back multi-clip timelines with frame-accurate scrubbing and per-frame stepping.
* Generates DNxHR, ProRes, and H.264 proxies in the background while review continues.
* Checks audio sync against timecode references and flags drift beyond a configurable threshold.
* Reads camera originals from ARRI, RED, Blackmagic, and Sony raw formats plus common delivery codecs.
* Exports review notes and markers as CSV or XML for round-tripping into editorial and VFX tools.
* Compares two versions of a clip in an A/B layout with a shared playhead and synced audio.
* Imports SRT and VTT subtitle files and renders them over the viewer for dialogue review.
* Supports per-project timeline cache sizing and manual cache purge from the Settings panel.

## Migration from previous versions

Version 15 moves project data out of the per-user Documents folder into `%LOCALAPPDATA%\Hieroplayer15\Projects`, so existing version 14 project files will not open until they are imported. The legacy 32-bit audio mixer panel has been removed and its routing presets are no longer read; rebuild any custom routing in the Sync panel after upgrading. Proxy cache from version 14 is ignored and regenerated on first open.

Before running the version 15 installer, back up your version 14 projects folder. After install, use File > Import Legacy Projects to migrate each `.hproj` file; the importer converts timelines, markers, and sync offsets automatically. Keep the version 14 backup until you have confirmed playback of your migrated projects.

## FAQ

### Can I open a project saved in Hieroplayer 14 directly in version 15?
No. Version 15 requires the legacy import step under File > Import Legacy Projects, which converts the project into the new format and copies it into the updated project location.

### Does proxy transcoding still run while I am scrubbing a timeline?
Yes. Proxy jobs run in the background and pause briefly when you scrub or step frames, then resume once playback stops or the viewer is idle.

### How does the audio sync check measure drift?
It compares clip audio against the timeline timecode reference and reports offset per clip in milliseconds, flagging anything beyond the threshold you set in the Sync panel.
​
### Can exported review notes include my custom marker colors?
Yes. CSV and XML exports carry marker color and label fields, and version 15.3.4 added color filters so you can export a subset of markers by color.

## Notes
​
Foundry and Hieroplayer are trademarks of Foundry Software Ltd. This page describes the Windows desktop release and is maintained independently of Foundry. Feature availability may differ between minor versions; check the release table above for the version you are running.

<!-- m:77d63c4c94 -->

