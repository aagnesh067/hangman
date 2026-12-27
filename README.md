# Hangman

A lightweight, native Rust desktop hanging charm widget for Windows 10/11 with real-time 2D pendulum physics and custom image support.

## Features
- **Ultra-Low RAM Footprint (~8–14 MB):** Runs as a native Win32 layered overlay (`UpdateLayeredWindow`) with zero WebView or Electron overhead. Closing the settings window frees all UI memory while your charm keeps swinging.
- **Interactive 2D Physics:** Flick, drag, or bump your charm with your mouse—clicks on transparent areas pass straight through to your desktop and apps.
- **17 Built-In Vector Charms:** Nazar, Nimbu, Cute Cat, Ghost, Cyber Skull, Pendant, Moon, Star, Lotus, Crystal, Lantern, Heart, Rocket, Comet, Crown, Sword, and Planet.
- **Custom Photo Upload:** Upload any transparent `PNG`, `SVG`, or solid-background `JPG` to hang your own custom charm.
- **Customizable:** Adjust screen position, rope length (`60–200 px`), charm size (`75%–130%`), and "Start with Windows" from the control window or system tray.

## Download & Run
1. Download **`Hangman-Windows-x64.zip`** from the [Releases](../../releases) page.
2. Extract **`Hangman.exe`** and run it.
3. Closing the settings window minimizes Hangman to your Windows System Tray—click the tray icon anytime to reopen settings.
