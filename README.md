<div align="center">

<img src="src/page/icone.svg" width="72" alt="">

# Starled

**English** · [Français](README.fr.md)

**Your Thrustmaster SOL-R LEDs, driven by your ship in Star Citizen.**

Shields, hull, weapons, quantum travel, alerts: the joysticks light up with what happens in game,
in the colours of your ship's manufacturer. And with blueprints, you can script your own effects.

![A flight: boarding, power-up, missile, weapon fire, shield and hull hits](docs/captures/flight.gif)

</div>

> This project is unofficial and independent. It is neither endorsed nor supported by Roberts Space
> Industries or Cloud Imperium Games. It is free, and will stay free.

## What it does

- **About seventy ready-made effects**: weapon fire, shield and hull hits, missile warning, flight modes,
  quantum travel, mining, self-destruct, on foot… Each one can be tried, changed or switched off.
- **Blueprints**: connect blocks to write your own conditions and effects (see below).
- **Conditions**: only if you hold a button, only while another effect is playing, only in a given game state, or the opposite.
- **Presets**: one set of effects per notch of the selector on the base, or stepped through with its wheel.
- **Animations** drawn step by step, LED by LED.
- **23 manufacturer palettes**: lighting and start-up animation follow the ship you are flying.
- **Everything is live**: change a colour, a wire or a duration and the joysticks follow at once.
  *Test continuously* keeps an effect, an animation or a blueprint running without the game while you edit it.
- **A desktop app** for Linux and Windows: an icon in the tray, a small panel showing whether the joysticks and
  the game are connected, and a window to edit everything.
- **Back to factory lighting** in one click, and back to Starled whenever you like.

The interface is available in **English, French, German and Spanish**; it follows your system, and you can change it in
the settings. Translations live in [app/langues](app/langues): corrections and new languages are welcome.

## No joystick? Try it anyway

You do not need a SOL-R, or even the game, to have fun with Starled. Both sticks are drawn on screen, and their LEDs
light up there exactly as the engine computes them.

- **Build blueprints**: connect blocks, press *Run* on an event, and watch values move along the wires.
- **Tune effects and animations**: change a colour or a duration, and *Test continuously* shows the result at once.
- **Pretend to fly**: the *Test* page lets you choose a ship, drop its shields or launch a missile.
- **Play Snake**: [The Snake?!](https://github.com/Artyrix/Starled/wiki/The-Snake) is a whole game made of blocks, and you can start it with the mouse.

So go ahead: install it, break things, and share your `.led` files in an [issue](https://github.com/Artyrix/Starled/issues).
Someone with the joysticks will be happy to see them light up.

## Other joysticks

Starled only knows the Thrustmaster SOL-R for now, but I am open to supporting other joysticks and devices.
It will depend on demand: if people ask for one, I will look into it.

The catch is hardware. Every device has its own way of driving its LEDs, and doing that without having it in my hands is hard.
If you would like yours supported, [open an issue](https://github.com/Artyrix/Starled/issues) with its exact name,
and tell me whether you could run tests on it.

## Documentation

**[Open the wiki](https://github.com/Artyrix/Starled/wiki)**: everything step by step, with a picture at each step.

| | |
|---|---|
| [Installation](https://github.com/Artyrix/Starled/wiki/Installation) | install it, connect the game, teach it your trigger |
| [Your first effect](https://github.com/Artyrix/Starled/wiki/Your-first-effect) | a red flash when you are hit, in two minutes |
| [Your first blueprint](https://github.com/Artyrix/Starled/wiki/Your-first-blueprint) | a script that reacts when you fire, in eight steps |
| [Conditions](https://github.com/Artyrix/Starled/wiki/Conditions) | if, then, else: buttons, effects being played, game states |
| [Axes, notches and presets](https://github.com/Artyrix/Starled/wiki/Axes-notches-presets) | stick, slider, selector, wheel: make them act on the LEDs |
| [All blocks](https://github.com/Artyrix/Starled/wiki/Blocks) | the 54 blocks, one by one: what for, how, inputs and outputs |
| [Recipes](https://github.com/Artyrix/Starled/wiki/Recipes) | eleven working scripts, explained |
| [Troubleshooting](https://github.com/Artyrix/Starled/wiki/Troubleshooting) | when something does not light up |
| [The Snake?!](https://github.com/Artyrix/Starled/wiki/The-Snake) | a playable Snake made only of blocks, to download |

A shorter version is in the app (*Guide* tab) and [here](docs/guide.md), also in [German](docs/guide.de.md) and [Spanish](docs/guide.es.md).

## Blueprints

A blueprint is a set of blocks joined by wires, as in Unreal Engine.

- **White wires** carry actions: an event fires, then blocks run one after the other
  (if/else, wait, repeat, toggle, random, variables…).
- **Coloured wires** carry values, recomputed for every frame: true/false, numbers, colours.
- The **LED position** block makes an effect differ from one LED to the next: waves, radar sweeps, fire.
- Everything is **live**: values show on the blocks and active wires light up.
  You can also fire an event or force a game value by hand, without the game running.
- **Variables have a slider**, and a wire can drive them so they follow a result.
- **Your hands count too**: stick, slider, hats and selector give values, and lists choose among several of them.
- Eleven examples are included, and a blueprint can be shared as a `.led` file: import it, or drop it on the canvas.

**New to this? See the documentation above: it starts from zero.**

**The shield fails, the ring turns red and beats faster**

![Shield blueprint running](docs/captures/blueprint-shield.gif)

**Missile: three flashes, then a rotating beacon**

![Missile blueprint running](docs/captures/blueprint-missile.gif)

**Campfire: each LED flickers on its own**

![Campfire blueprint running](docs/captures/blueprint-fire.gif)

| The editor | Manufacturer colours |
|---|---|
| ![The blueprint editor](docs/captures/blueprints.png) | ![Manufacturers](docs/captures/constructeurs.png) |

## Single joystick (beta, Linux)

Star Citizen sometimes loses or reorders joysticks when they change USB port. Starled can merge them all into one
virtual joystick that never changes, whatever port the real ones use. It copies your moves one for one.

- You have to bind your controls again once, on `Starled Virtual Joystick`.
- A game device has 8 axes at most: you choose which ones, on the *Joysticks* page.
- While it runs, the real joysticks are muted for the game. Turn it off, or quit Starled, and they come back.
- It is off by default and **has not been tried in the game yet**.

## What it does not do

- It **never acts in the game** on its own. The single joystick (beta) only passes on what you do; telemetry never reaches it.
- **Nothing leaves your PC.** No account, no server, no statistics. The page only answers on `127.0.0.1`.
- It does not touch the game's files, memory or anti-cheat. It reads the official telemetry
  (Star Citizen SDK), the state of the two joysticks, and `Game.log` to know when a ship is destroyed.

## Requirements

- One or two Thrustmaster SOL-R bases (USB `044f:0422` and `044f:042a`). [None? You can still try it](#no-joystick-try-it-anyway).
- Star Citizen 5.0 or later, with telemetry enabled, to follow the game.
- Linux (x86-64) or Windows 10/11 (64-bit).

## Installation

**[Download the latest version](https://github.com/Artyrix/Starled/releases/latest)**, for Linux or Windows.

**Linux**: open `Starled-<version>-x86_64.AppImage`. It copies itself to `~/.local/share/starled`, adds itself to the menu
and the desktop, and starts with your session. If the panel says the LEDs must be allowed, click *Allow*:
your system asks for your password once, to add a udev rule. `--desinstaller` removes it.

**Windows**: plug in the joysticks and open `Starled-Setup-<version>.exe`. The installer binds Microsoft's
WinUSB driver to the LED interface (MI_01) and leaves joystick controls (MI_00) alone. Uninstalling removes
WinUSB. SmartScreen may warn you because the installer is unsigned.

If the LEDs remain unreachable, the Thrustmaster Hotas service (`tmHInstall`) may have restored the
`tmhbulk` driver within seconds. To try again, temporarily stop the service in `services.msc`, then click
*Allow* in Starled. Starled leaves the service settings unchanged. If Windows has a pending reboot,
restart the PC. Reconnecting the sticks alone won't clear it. See `%TEMP%\starled-pilote.log` for details.

Then paste the telemetry passphrase shown in the game (Options > Comms, FOIP, VR) in *Settings*.

### Updates

Starled looks for a new version on GitHub every six hours and offers it; nothing is installed until you click
*Update*. It then downloads the file, checks its SHA-256 fingerprint, replaces itself and restarts, keeping your
settings. Windows asks for your permission first. No notification appears while the game is running, and the check can be
switched off from the tray icon menu (*Check automatically*). Apart from that request to GitHub, Starled sends nothing.

### Building

`./build.sh` makes both packages in `builds/v<version>/`.

You need Linux with Rust, Node.js, `curl` and `unzip`, plus `mingw64-gcc`, Wine, `xvfb-run` and
`rustup target add x86_64-pc-windows-gnu` for the Windows version.

```sh
git clone https://github.com/Artyrix/Starled.git
cd Starled
./build.sh                       # runs the tests, then builds everything
```

### Without the app

The engine also works alone, with its page in your browser:

| Command | Effect |
|---|---|
| *(none)* | follow the game and serve the page on http://127.0.0.1:8490 |
| `ouvrir` | same, and open the page |
| `test` | same, on the test page |
| `demo` | play every active effect, without the game |
| `sticks` | check access to both joysticks |
| `autoriser` | allow access to the LEDs |

## Your data

Everything is in `~/.config/starled` (`%APPDATA%\starled` on Windows): your settings (`effets.json`) and the passphrase (`phrase`).
Telemetry is used on the spot and never saved. Delete the folder to erase everything.
A log of starts and errors is kept on your PC only, without your home folder or user name: *Settings → Open the log*.
If something crashes, Starled restarts it and tells you; *Copy the report* prepares a text to paste into an issue.
Questions, bugs or privacy: [open an issue](https://github.com/Artyrix/Starled/issues), without posting your passphrase.

## Known limits

- The LEDs have been checked on real joysticks, and the telemetry against the SDK's mock server.
  Testing in the live game has only just begun: reports are welcome.
- The telemetry does not announce shots: firing is inferred from the trigger when a weapon is ready,
  and the rate of fire is estimated from the weapon's name.
- Self-destruct is inferred from the joystick button you teach it; the keyboard is not read.
- *Factory lighting* restarts the joysticks over USB. No official reset command is known: if colours remain, unplug them once.
- On Windows, reading the axes, the hat and the selector has not been tried on a real PC yet.
- The D1/D2 indicators blink on every change: that is the joystick's own firmware.

## Development

`cargo test --release` and `node --test tests/*.js` run the tests (set `PROTOC` as `build.sh` does). Comments and names in the code are in French.

| File | Role |
|---|---|
| `src/signaux.rs` | telemetry → states, events and values |
| `src/moteur.rs`, `src/anim.rs` | effects, priorities, animations |
| `src/blueprint.rs` | blueprint blocks, checks and execution |
| `src/usb.rs` | LED protocol |
| `src/systeme/` | what differs between Linux and Windows: USB, buttons, driver |
| `src/virtuel.rs`, `src/systeme/uinput.rs` | single joystick (beta) |
| `src/page/` | the interface, no framework and no build step |
| `src/page/guide.js` | the guide, for the app and for `docs/guide*.md` (`node docs/faire-guide.mjs`) |
| `docs/wiki-textes.mjs` | the wiki's texts; the same command writes `docs/wiki/`, and `docs/publier-wiki.sh` publishes it |
| `docs/the-snake.py` | writes the two Snake files of the wiki; `tests/snake.rs` has robots play them |
| `app/` | the desktop app (Electron): tray, panel, window, installers |

## Credits and licence

- Starled's code is under the [MIT licence](LICENSE).
- It uses the [Star Citizen SDK](https://github.com/cig-oss/starcitizen-sdk), downloaded by Cargo and not included here.
  It is covered by the *Star Citizen Developer Terms and Licence*: **free, non-commercial use only**.
  Those terms also apply to any build of Starled you share.
- LED protocol: thanks to [gort818/solr-led](https://github.com/gort818/solr-led) and Sammmy1036/SOL-R-LED-Studio.
- [Electrolize](https://fonts.google.com/specimen/Electrolize) font by Cyreal, under the [SIL Open Font License](src/page/OFL.txt).

Star Citizen® and Roberts Space Industries® are trademarks of Cloud Imperium Games. Thrustmaster and SOL-R are trademarks of Guillemot Corporation.
