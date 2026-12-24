# Changelog

## 0.9.0 (2026-12-24)

- **Starled speaks English, German and Spanish** as well as French: editor, status panel, tray menu, notifications and
  messages. It follows the system language, and the choice is in the settings. Existing settings stay in French.
- One file per language in `app/langues`: corrections and new languages are welcome.

## 0.8.0 (2026-12-24)

- **Updates from GitHub**: Starled offers new versions, then downloads, checks, installs and restarts in one click.
  No notification during a game, and the check can be switched off from the tray icon menu.
- **LEDs that match the editor**: the joysticks now refresh about 27 times per second instead of 4, whole image at once,
  so fast animations look the same on the desk and on screen. A stuck LED channel recovers by itself.
- **Power warning**: the joysticks do not report their voltage, but Starled warns when one is on an unpowered hub (Linux),
  when its port reported an overload (Linux), or when it keeps disconnecting.
- The three parts of the logo were mixed up in the editor.
- First version available as a download, for Linux and Windows.
- The status panel shows the version.

## 0.7.0 (2026-12-23)

- **Desktop app** for Linux (AppImage) and Windows (installer): tray icon, status panel, editor window, start with the session.
- **Live editing**: every change reaches the joysticks at once, and "Tester en continu" keeps effects, animations and
  blueprints running without the game.
- **Factory lighting**: hand the LEDs back to the joysticks, and take them again later.
- **Single joystick (beta, Linux)**: merge every joystick into one virtual device that survives USB port changes.
- The telemetry passphrase and the game folder can be changed without restarting.
- Windows support is new and has only been tested under Wine.

## 0.6.0 (2026-12-23)

- The project is now called **Starled** (formerly solr-telemetrie). Settings are copied over on first launch.
- **Blueprints**: a visual editor to script your own conditions and effects, with live values, 43 blocks and six examples.
- New interface: cockpit look, accent colour taken from your ship's manufacturer.
- The game folder is detected in the usual places and can be changed in the settings.

## 0.5.0

- Colours, lighting and signature animation for 23 manufacturers; redrawn joysticks; quantum travel on every LED.

## 0.4.0

- Step-by-step animation editor, LED by LED.

## 0.3.0

- Dimmed idle lighting, boarding, power-up and power-down sequences, test page.

## 0.2.0

- Configurable effects, weapon fire, mining, self-destruct, settings page.

## 0.1.1

- First version: LEDs follow the state of the ship.
