<h1 align="center">Harrison Mixbus - Analog Console DAW on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-7e57c2?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Harrison Mixbus - analog mixing console, channel strip processing, 32C bus compression, Windows DAW</i></p>

<p align="center"><img src="./assets/cover.png" alt="Harrison Mixbus on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Windows Installer</h2>

<p align="center">
  <a href="https://akashteam923.github.io/harrison-mixbus/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Harrison Mixbus

Harrison Mixbus is a digital audio workstation from Harrison Audio that models an analog mixing console on Windows. It combines multitrack recording and editing with built-in channel strip processing and bus compression modeled on Harrison's 32C series consoles.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Intel Core i3 or AMD equivalent | Intel Core i5 / Ryzen 5 or faster |
| RAM | 8 GB | 16 GB or more |
| GPU | OpenGL 2.0 capable display | Dedicated GPU, 1920x1080 |
| Storage | 20 GB free for program and sessions | SSD with 50 GB free for audio |
| Audio | ASIO-compatible interface | Low-latency ASIO interface with MIDI |

## Recipes

### Recipe 1: Route a vocal take into the 32C bus compressor

Set up a vocal so it feeds the mix bus and gets console-style glue.

1. Open the Audio Connections window from the Window menu and patch your vocal track output to a Mixbus.
2. Select that Mixbus strip in the Mixer view and enable the Compressor section.
3. Set the compressor Ratio and Threshold, then adjust Makeup Gain to taste.
4. Trim the vocal fader so peaks sit a few dB under the bus threshold.

**Gotcha:** The bus compressor reacts to the summed level of everything routed to it, so later fader moves on other tracks change its behavior.

### Recipe 2: Record a multitrack drum session

Capture a full drum kit across several inputs in one pass.

1. Create a new session from the Session menu and set the sample rate to match your interface.
2. Add one track per microphone and assign each track's input in the Mixer view.
3. Arm all tracks, enable global record, and set a count-in from the Transport settings.
4. Press Record and stop with the spacebar when the take ends.
​
**Gotcha:** Input monitoring and software monitoring both add latency, so use your interface's direct monitoring for the players where possible.

### Recipe 3: Save and recall a channel strip preset

Reuse a favorite EQ and compression setting across sessions.

1. Open a track's channel strip in the Mixer view and dial in your EQ and dynamics.
2. Right-click the strip's processor area and choose to save the settings as a preset.
3. Name the preset in the dialog and confirm.
4. On another track, load the saved preset from the same processor menu.

**Gotcha:** A preset stores the strip's own settings, not its routing or fader level, so re-check gain staging after loading.

### Recipe 4: Edit drum timing with the grid and nudge

Tighten a slightly loose kick and snare without a separate editor.

1. Enable the grid with the Grid button and set the snap value to your session tempo division.
2. Select the Slip or Grid edit mode from the toolbar.
3. Click the region and drag its start to align the transient with the grid line.
4. Use the Nudge commands to shift selected regions by small increments.
​
**Gotcha:** Grid snapping can move an entire region by its start point rather than its transient, so zoom in and confirm alignment by ear.
​
### Recipe 5: Set up a headphone cue mix for a vocalist

Give a performer their own monitor mix while you track.

1. Create a new Mixbus and route the tracks the vocalist needs into it.
2. Assign that Mixbus output to the headphone outputs on your interface in Audio Connections.
3. Set the cue mix levels independently of your main mix faders.
4. Add a reverb send from the vocal track to the cue bus if the singer asks for it.

**Gotcha:** The cue Mixbus still passes through the master processing unless you bypass it, so check whether the vocalist hears your bus compressor.

### Recipe 6: Export a finished mix to WAV

Render the session to a stereo file for delivery or mastering.

1. Set the master output range with the session start and end markers in the Editor.
2. Choose Export from the Session menu and open the Export dialog.
3. Pick WAV as the format, set bit depth and sample rate, and choose the master output as the source.
4. Click Export and confirm the destination folder.

**Gotcha:** Export honors the start and end markers, so a stray marker past the song tail will add silence to the file.

## FAQ

### Can Mixbus open sessions from other DAWs?

Mixbus imports and exports standard audio files and supports common interchange, but project files from other DAWs are not directly compatible, so stems and AAF-style transfers are the usual path.

### Does Mixbus support VST plugins on Windows?

Yes, Mixbus loads VST plugins alongside its built-in channel strip processors, and both can be used on the same track.

### What is the difference between Mixbus and Mixbus32C?

Mixbus32C models the full Harrison 32C console with per-band EQ and additional processing detail, while standard Mixbus offers a simplified console strip at a lower price.

### Can I use Mixbus with a control surface?

Mixbus supports generic MIDI control surfaces and Mackie-style protocols, configured from the Preferences window under Control Surfaces.

## Notes

Harrison Mixbus and 32C are products and trademarks of Harrison Audio. Windows is a trademark of Microsoft Corporation. Feature names, menus, and system requirements may change between releases, so consult Harrison's official documentation for the version you install.

<!-- m:f8158a67a0 -->
