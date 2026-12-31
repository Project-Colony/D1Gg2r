# Digger

**Digger** is the system monitor for [Colony](https://github.com/Project-Colony/Colony). Built with Rust and [Iced](https://iced.rs), it provides real-time visibility into your machine's health - CPU, memory, network, disk, GPU, and processes - with a clean, themeable interface.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/screenshots/processes.webp">
  <img src="assets/screenshots/processes-light.webp" width="880" alt="Digger's list of processes: one line for each program with its icon, how many processes it runs, its share of the CPU and its memory, and what it reads and writes">
</picture>

## What it does

The first page lists one line for each program, with its icon and its name from the menus. Firefox takes one line even with twenty-six processes, and a click opens it to show each of them. The list sorts by CPU, memory, disk reads or writes. The search takes a name, a PID or a piece of the command line. One button ends the program you picked.

Performance shows the last minutes of the CPU, the memory, the disks and the network, the use of each core, every sensor and the graphics card (see [GPU support by platform](#gpu-support-by-platform)).

History goes back a minute or a day. It is kept in a local SQLite database and exports to CSV or JSON. When the CPU or the memory passes the threshold you set, Digger sends a notification and adds a line to Events.

<img src="assets/screenshots/performance.webp" width="880" alt="The performance page: the parts of the computer on the left with their last minutes, and beside them the chart of the CPU and the use of each core">

Digger uses the themes and the accent colours of Colony, larger text, high contrast and a dyslexia-friendly font.

## Internationalization

Digger supports **50 languages** with zero-cost static string tables compiled directly into the binary. Font selection adapts automatically to the active language.

## GPU support by platform

- **Linux**: every GPU the kernel exposes under `/sys/class/drm` (AMD, Intel, NVIDIA), with utilization, VRAM, temperature and power where the driver reports them. NVIDIA cards are completed with `nvidia-smi` when it is installed.
- **Windows**: NVIDIA cards through `nvidia-smi` when it is installed. Otherwise (AMD, Intel) Digger falls back to WMI, which is coarser: utilization and memory are summed across all adapters, and temperature comes from LibreHardwareMonitor or OpenHardwareMonitor if one is running, else from the hottest system thermal zone.
- **macOS**: no GPU monitoring.

NVML is only used by builds made with `--features gpu`; the release binaries are built without it.

## Running the binaries

The release binaries are not signed with an Apple or Microsoft certificate, so each OS warns on first launch. Colony installs them for you and checks the Project-Colony signature of every asset; the steps below are for running a binary downloaded by hand.

- **Linux**: `chmod +x d1gg2r-linux && ./d1gg2r-linux`
- **macOS**: make it executable and clear the download quarantine flag, then run it:

  ```bash
  chmod +x d1gg2r-macos
  xattr -d com.apple.quarantine d1gg2r-macos
  ./d1gg2r-macos
  ```

  `xattr` reports "No such xattr" when the file was not quarantined, which is fine. Use `d1gg2r-macos-x86` on Intel Macs. If you skip the `xattr` step, macOS 15 and later block the first launch; allow it under **System Settings > Privacy & Security > Open Anyway**.
- **Windows**: SmartScreen shows "Windows protected your PC". Click **More info**, then **Run anyway**.

## Documentation

Build instructions, architecture details, and configuration reference are in the [`docs/`](docs/) folder.

## Code signing policy

Free code signing provided by [SignPath.io](https://signpath.io), certificate by [SignPath Foundation](https://signpath.org).

Windows builds are signed this way once the SignPath Foundation has accepted the project; until then they ship without Authenticode. Since v0.2.1, every release asset, on every platform, is signed with the Project-Colony organisation's ed25519 key, which Colony verifies before installing it.

Team roles and members:

- Committers and reviewers: [MotherSphere](https://github.com/MotherSphere)
- Approvers: [MotherSphere](https://github.com/MotherSphere)

## Privacy

This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.

Digger has no telemetry and never connects to a server: the metrics it reads, and the history it keeps in a local SQLite database, stay on your machine.

## License

Digger is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. The full text is in [LICENSE](LICENSE).

The font files bundled under `src/ui/assets/fonts/` are third-party and remain under their own licenses.
