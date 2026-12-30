# Changelog

## 0.14.1 (2026-12-31)

- Windows now warns when the Thrustmaster Hotas service (tmHInstall) may restore tmhbulk and block LED access. Starled leaves the service settings unchanged.
- Windows prepares all SOL-R LED interfaces before restarting any of them. A failed device restart no longer skips the second stick. If a reboot is pending, restart Windows.
- Linux functionality is unchanged.

## 0.14.0 (2026-12-24)

- **Decoy and noise gauges**: each launch shows what is left for a moment, decoys on the left buttons, noise on the right ones.
  *Decoys left* and *Noise left* are also values for your own effects and blueprints. The game gives the count, not the capacity:
  full is the highest count seen in that ship since Starled connected to the game.
- **Weapon readiness**: two new states, *Weapon ready to fire* and *Weapon powered but not ready*. The second one turns the logo amber
  when a weapon of the active group stays unavailable for 2.5 seconds outside NAV and armistice zones. The game does not say why, nor how much ammo is left.
- **Fixed**: the quantum and loading effects of 0.13.1 did not reach people updating from 0.13.0. Effects you changed are kept.

## 0.13.1 (2026-12-24)

- **Breathing means waiting**: the buttons breathe slowly on loading screens and while the quantum drive spools, the ring while it cools.
- **Quantum travel uses every light**: streaks run through the whole stick, sparks fill the ring around your progress.
- **Quantum exit bursts** out from the ring, through all the buttons.

## 0.13.0 (2026-12-24)

- **One light code for every ship**: steady means normal, moving means something is going on, blinking means danger. Each phase has its
  own colour: red in combat, white for boost, cyan for NAV, blue for quantum, violet for stealth, green when landed.
- **Boost is a gauge**: the buttons empty with the reserve, from white to orange to red.
- **New state, *In combat***: worked out from your shots, hits and missiles, it ends after ten quiet seconds.
- Manufacturers keep their logo, cruise tint, shield colour and start-up. Effects you had changed are left as they are.

## 0.11.0 (2026-12-24)

- **Presets**: remember which effects and blueprints are on, and the brightness. Link one to each notch of the selector on
  the base, or go through them with the wheel. The notch is read at startup too.
- **Moving values in blueprints**: stick, twist, slider, hat and rotary selector are now blocks, in the new *Joystick* family.
- **Lists**: pick a number or a color by its place, send an action one way out of eight, or keep a real list that grows and shrinks.
- **The Snake?!**: a [playable Snake](https://github.com/Artyrix/Starled/wiki/The-Snake) made only of blocks, to download from the wiki.
- Three new examples: *One color per notch*, *Brightness slider* and *Color wheel*.
- Large blueprints can be zoomed out until they fit, and notes grow with their text.
- On Windows, reading the axes, the hat and the selector has not been tried on a real PC yet: reports are welcome.

## 0.10.0 (2026-12-24)

- **Fixed: the editor froze after a while**, mostly while a blueprint was being edited or tested. It never released the
  engine's answers and ran into a system limit.
- **Crashes no longer go unnoticed**: Starled detects a stopped or frozen engine, or a crashed editor, restarts it and says so.
  A log is kept on your PC, and *Copy the report* prepares a text for a bug report.
- **Conditions**: an effect can now play *only if* you hold a button, another effect or blueprint is playing, or the game is in
  a given state, or the opposite of these. In blueprints, the new *Effect playing* block does the same, with an optional delay.
- **Documentation**: a guide in the app, and a [step-by-step wiki](https://github.com/Artyrix/Starled/wiki) with a page for every kind of block.
- **Roomier blueprints**: the list is now a menu, and the joystick view can be enlarged by dragging its edge.
- **Variable block**: set it with a slider, or connect a wire so it follows a result.
- **Single buttons**: pick any of the eight buttons on its own, or four at a time as before. Double-click keeps only that one.
- Blueprints are shared as `.led` files, and can be dropped on the canvas. Older `.json` files still open.
- New examples: *Flash when I fire* and *Button during an alert*. Long block labels no longer stick out.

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
