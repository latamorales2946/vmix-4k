<h1 align="center">Vmix 4K - Live Video Mixing and Streaming on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-3fb950?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Vmix 4K - live production software, video mixer, streaming encoder, broadcast output, 4K capture</i></p>

<p align="center"><img src="./assets/cover.png" alt="Vmix 4K on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Setup and Launch</h2>
​
<p align="center">
  <a href="https://latamorales2946.github.io/vmix-4k/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a 12-source multiview layout option in Settings > Multiview, with per-input border and tally colors.
* Improved hardware encoder initialization so NVENC and QSV sessions start without blocking the first output frame.
* Fixed an audio sync drift that appeared after 90 minutes of continuous recording to MP4 and MKV.
* Removed the legacy DirectShow capture fallback, leaving Media Foundation as the default capture API on Windows 11.
* Updated the bundled NDI runtime to the current release and refreshed SRT library dependencies.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | 12-source multiview, NVENC startup fix, NDI runtime update |
| 2026.1 | 2026-01-14 | SRT caller mode, replay buffer length control, audio meter fixes |
| 2025.4.2 | 2025-11-19 | MKV recording crash fix, input rename shortcut, GPU memory tuning |
| 2025.4.1 | 2025-10-07 | Instant replay trim, virtual output audio, XML preset fixes |
| 2025.4 | 2025-09-23 | 4K60 capture profile, stream failover targets, PTZ preset recall |

## Core features

* Mix live cameras, video files, and screen captures into a single program output with transitions.
* Encode to RTMP, SRT, and NDI simultaneously from one project.
* Record program and individual inputs to MP4, MKV, or MOV at up to 4K resolution.
* Assign up to 16 inputs to a fullscreen or windowed multiview with tally indicators.
* Control PTZ cameras and recall stored presets from the camera input panel.
* Run instant replay with a configurable buffer and clip marking from any input.
* Drive the mix from MIDI controllers, keyboard shortcuts, or a web control interface.
* Export and import full project presets as XML for repeatable multi-camera setups.

## Migration from previous versions

Projects saved in 2025.x open in 2026.2 with the same XML preset format, but the legacy DirectShow capture path is gone, so inputs that relied on DirectShow-only capture devices must be reconfigured under Media Foundation. Multiview layouts are now stored per project rather than per machine, so an existing global layout will be applied once on first launch and then saved with each project.

Before upgrading, export your current project presets to XML and copy the Presets folder from `%APPDATA%\vMix` to a backup location. Install 2026.2 over the existing installation, then reimport the saved XML presets and confirm each camera input under Settings > Inputs. Machines that shared a global multiview layout should verify the new per-project layout before going live.

## FAQ

### Does the 2026.2 release change the minimum Windows build?

No. The release still targets Windows 10 version 2004 or later and Windows 11, with Media Foundation capture available on both.

### Why did my capture card input disappear after upgrading?

The legacy DirectShow capture fallback was removed in 2026.2. Re-add the device as a Camera input, which now uses Media Foundation, and confirm the format in the input properties panel.

### Can I keep running 2025.4 projects that use a shared multiview layout?

Yes. The global layout is applied once on first launch and written into the project, after which each project keeps its own multiview arrangement.

### Where are stream and recording settings stored after the upgrade?

Stream destinations, recording paths, and encoder preferences remain under Settings > Outputs and are preserved in place during the 2026.2 update.

## Notes

vMix is a trademark of StudioCoast Pty Ltd. Vmix 4K is an independent informational page and is not affiliated with, endorsed by, or sponsored by StudioCoast. Windows, Windows 10, and Windows 11 are trademarks of Microsoft Corporation.

<!-- m:b17cef31a6 -->

