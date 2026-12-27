![Hangman banner](docs/banner.png)

Hangman is a small Windows 10/11 app, written in Rust, that hangs a lucky charm from the top edge of your screen. It sits above your other windows, lets clicks pass through, and swings when you bump it.

[Features](#features) · [Preview](#preview) · [Download and install](#install) · [First five minutes](#start) · [Usage guide](#usage) · [Charm gallery](#gallery) · [Your own charms](#custom) · [How it works](#arch) · [Files and settings](#files) · [Build from source](#build) · [Troubleshooting and FAQ](#faq) · [Privacy](#privacy) · [Contributing](#contrib)

<a id="features"></a>

## <img src="docs/h-features.png" alt="Features" width="100%">

<img src="docs/features.png" alt="Swinging physics, click-through, 17 charms, photo upload, tray, native Rust" width="100%">

- Layered Win32 overlay with click-through transparency; it only catches the mouse over the charm
- 2D Verlet rope physics: flick, drag and throw
- 17 built-in SVG charms, plus your own PNG, JPG, WEBP or SVG
- On-device AI background removal (U²-Net), with a solid-background fallback
- Dark control window, single-instance protection, optional start with Windows
- Built for low memory use (target: about 8–14 MB while idle with the window closed)

![Control window preview](docs/control-window.png)

*Illustration of the control window layout, not a screenshot.*
- Rope length, size and position change live while you move the sliders
- The physics rests once the charm stops moving
- Your settings are remembered between launches

<a id="preview"></a>

## <img src="docs/h-preview.png" alt="Preview" width="100%">

<img src="docs/control-window.png" alt="Control window illustration" width="100%">

*Illustration of the control window layout, not a screenshot. Scroll the gallery in the app to see every charm.*

<a id="install"></a>

## <img src="docs/h-install.png" alt="Download and install" width="100%">

<img src="docs/steps.png" alt="Download, extract, run, enjoy" width="100%">

### What you need
- Windows 10 or 11, 64-bit
- About 100 MB of free disk space
- Internet only for the download and for the one-time background removal model

### Steps
1. Open [Releases](https://github.com/aagnesh067/hangman/releases).
2. Download `Hangman-Windows-x64.zip`.
3. Right-click it, choose **Extract All**, and pick a permanent folder such as `Documents\Hangman`.
4. Double-click `Hangman.exe`.
5. If SmartScreen says “Windows protected your PC”, click **More info**, then **Run anyway**. This appears because the app isn’t code-signed. Only do this for a copy downloaded from this repository.

To uninstall: untick **Start with Windows**, quit, then delete the folder and `%APPDATA%\Hangman`.

### Updating
1. Right-click the tray icon and choose **Quit**.
2. Replace `Hangman.exe` with the new one in the same folder.
3. Run it again. Your settings are kept.

<a id="start"></a>

## <img src="docs/h-start.png" alt="First five minutes" width="100%">

1. Launch `Hangman.exe`. The Nazar charm appears and the control window opens.
2. Click another card, such as **Ghost** or **Lantern**.
3. Drag **Position** until the charm is clear of your browser tabs and window buttons.
4. Set **Rope length** and **Charm size** to taste.
5. Move your pointer quickly through the charm and watch it swing.
6. Close the window with **X**. The charm stays.
7. Tick **Start with Windows** if you want it every day.

<a id="usage"></a>

## <img src="docs/h-usage.png" alt="Usage guide" width="100%">

### Playing with the charm
| You do | The charm does |
|---|---|
| Move the pointer quickly through it | Gets a flick |
| Press and drag | Follows your pointer |
| Release while moving | Flies off with your throw |
| Leave it alone | Settles and rests |

### Control window
| Control | Range or effect | Default |
|---|---|---|
| Position | 5% to 95% across the primary monitor | 75% |
| Rope length | 60 to 200 px | 170 px |
| Charm size | 75% to 130% | 100% |
| Start with Windows | Launches the charm only | Off |
| Hide to Tray | Closes the window, keeps the charm | |
| Quit App | Closes everything | |

### System tray
| Menu item | Effect |
|---|---|
| Open Hangman | Shows the control window (so does a left-click on the icon) |
| Switch Charm | Picks a charm without opening the window |
| Load Custom Charm | Opens the window, where you upload |
| Position | Left, Center, Right or Drag Anchor Mode |
| Size | Small, Medium or Large |
| Start with Windows | Toggles automatic launch |
| Quit | Closes the app |

**Drag Anchor Mode:** tick it, then drag the charm sideways to move the hook itself. Untick it to swing the charm again.

<a id="gallery"></a>

## <img src="docs/h-gallery.png" alt="Charm gallery" width="100%">

<img src="docs/gallery.png" alt="All 17 built-in charms" width="100%">

| # | Charm | Description |
|---|---|---|
| 1 | Nazar | Blue evil-eye amulet (default) |
| 2 | Nimbu Mirchi | Lemon and chillies |
| 3 | Cute Cat | Cat face |
| 4 | Ghost | Floating ghost |
| 5 | Cyber Skull | Neon skull |
| 6 | Pendant | Geometric pendant |
| 7 | Moon | Crescent moon |
| 8 | Star | Golden star |
| 9 | Lotus | Pink lotus |
| 10 | Crystal | Violet crystal |
| 11 | Lantern | Red lantern |
| 12 | Heart | Red heart |
| 13 | Rocket | Retro rocket |
| 14 | Comet | Blue comet |
| 15 | Crown | Gold crown |
| 16 | Sword | Upright sword |
| 17 | Planet | Ringed planet |

<a id="custom"></a>

## <img src="docs/h-custom.png" alt="Your own charms" width="100%">

Click **Upload Custom Photo** and choose a PNG, JPG, JPEG, WEBP or SVG file.

| Your file | What happens |
|---|---|
| Transparent PNG or WEBP | Kept as is, empty margins cropped |
| Photo with a background | AI cutout, then cropped |
| Photo when the AI step fails | Solid background removed from the edges |
| SVG | Used directly |

### Tips for a clean cutout
- Use a bright, sharp photo with one clear subject.
- Keep the background different in colour from the subject.
- Expect rough edges around fine hair.
- For the best result, cut the image out in an editor and upload a transparent PNG.
- Only upload pictures you’re allowed to use.

<a id="arch"></a>

## <img src="docs/h-arch.png" alt="How it works" width="100%">

<img src="docs/processes.png" alt="Overlay process and control window process" width="100%">

| Process | Job | Lifetime |
|---|---|---|
| `Hangman.exe` | Overlay, physics, tray icon | Until you quit |
| `Hangman.exe --panel` | Control window (egui), image import, AI model | Until you close the window |

The window runs as a child process, so closing it returns all of its memory to Windows. The two communicate through `config.json`, which the overlay checks for changes. `--hidden` starts the charm without the window.

### Physics
The rope is a chain of points using Verlet integration, updated 120 times per simulated second. The charm end is heavier than the rope, and its tilt follows on a damped spring, so it lags slightly like a real object. When motion becomes tiny, simulation and redrawing stop.

### Drawing
Each frame is drawn on the CPU with `tiny-skia` and shown with `UpdateLayeredWindow`, which gives true per-pixel transparency.

### Project layout
| File | Role |
|---|---|
| `src/main.rs` | Overlay window, input, single instance |
| `src/panel.rs` | Control window and font |
| `src/physics.rs` | Rope simulation |
| `src/renderer.rs` | Drawing and presentation |
| `src/tray.rs` | Tray menu and startup entry |
| `src/assets.rs` | Charms, image import, AI cutout |
| `src/config.rs` | Settings |

<a id="files"></a>

## <img src="docs/h-files.png" alt="Files and settings" width="100%">

Everything is stored in `%APPDATA%\Hangman\`:

| File | Purpose |
|---|---|
| `config.json` | Charm, position, rope length, size, custom image path |
| `custom.png` / `custom.svg` | Your imported image |
| `u2netp.onnx` | Background removal model |

Example `config.json`:
```json
{
  "charm": "nazar",
  "anchor": 0.75,
  "rope": 170.0,
  "scale": 1.0,
  "custom": null,
  "stamp": 0
}
```
To reset everything, quit the app and delete `config.json`.

**Startup entry:** `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`, value `Hangman`.

<a id="build"></a>

## <img src="docs/h-build.png" alt="Build from source" width="100%">

You need [Rust](https://rustup.rs) (stable, MSVC) and Visual Studio 2022 Build Tools with **Desktop development with C++**.

```powershell
git clone https://github.com/aagnesh067/hangman
cd hangman
cargo build --release
```
The app is at `target\release\Hangman.exe`. The first build downloads ONNX Runtime, so it needs internet access.

**Font:** the control window can use Chinese Rocks by Typodermic. The font isn’t included in this repository. To use it, obtain it with a license that covers app embedding and save it as `assets/chinese_rocks.ttf`. Without it, the default font is used.

**Packaging a release:**
```powershell
Compress-Archive target\release\Hangman.exe Hangman-Windows-x64.zip
```

### Main libraries
| Crate | Used for |
|---|---|
| `winit`, `windows-sys` | Window and Win32 calls |
| `eframe` / `egui` | Control window |
| `tiny-skia`, `resvg` | Drawing and SVG |
| `image` | PNG, JPEG and WEBP |
| `ort`, `ureq` | AI model and its download |
| `tray-icon`, `rfd` | Tray and file dialog |

<a id="faq"></a>

## <img src="docs/h-faq.png" alt="Troubleshooting and FAQ" width="100%">

**No window appears.** Check the system tray, including the hidden-icons arrow, and left-click the Hangman icon.

**Running it again does nothing new.** Only one charm runs at a time; a second launch opens the control window.

**Background removal is rough or fails.** Try a photo with a clear subject, or upload a transparent PNG. Offline, only fairly solid backgrounds are removed.

**Start with Windows stopped working.** You probably moved the folder. Untick and tick it again.

**The charm is hidden behind a full-screen game.** Exclusive full-screen apps can cover overlays; try borderless windowed mode.

**Can I have two charms at once?** Not currently; the app allows one instance.

**Does it work on a second monitor?** The charm hangs on the primary monitor.

**The first upload takes a while.** The app is downloading the model. Later uploads skip this.

**My antivirus flagged it.** Unsigned new apps can be flagged. Build it from source if you’d rather not trust a download.

**Memory use is higher with the window open.** That’s expected. Close the window to release it.

<a id="privacy"></a>

## <img src="docs/h-privacy.png" alt="Privacy" width="100%">

- No account, ads or analytics.
- Images are processed on your computer and aren’t uploaded.
- The only network request the app makes is downloading `u2netp.onnx` from GitHub.

<a id="contrib"></a>

## <img src="docs/h-contrib.png" alt="Contributing" width="100%">

Bug reports and ideas are welcome in [Issues](https://github.com/aagnesh067/hangman/issues). Please include your Windows version, screen scaling, what you did and what happened.

For pull requests, keep changes focused, run `cargo fmt`, check that `cargo build --release` succeeds, and only add artwork you made or have the right to share.
