<div align="center">

<img src="src/page/icone.svg" width="72" alt="">

# Starled

**English** · [Français](README.fr.md)

**Your Thrustmaster SOL-R LEDs, driven by your ship in Star Citizen.**

Shields, hull, weapons, quantum travel, alerts: the joysticks light up with what happens in game,
in the colours of your ship's manufacturer. And with blueprints, you can script your own effects.

![The blueprint editor](docs/captures/blueprints.png)

</div>

> This project is unofficial and independent. It is neither endorsed nor supported by Roberts Space
> Industries or Cloud Imperium Games. It is free, and will stay free.

## What it does

- **About seventy ready-made effects**: weapon fire, shield and hull hits, missile warning, flight modes,
  quantum travel, mining, self-destruct, on foot… Each one can be tried, changed or switched off.
- **Blueprints**: connect blocks to write your own conditions and effects (see below).
- **Animations** drawn step by step, LED by LED.
- **23 manufacturer palettes**: lighting and start-up animation follow the ship you are flying.
- **Test page**: a simulated ship, to see every effect on the real joysticks without starting the game.

The interface is a local web page, currently **in French only**.

## Blueprints

A blueprint is a set of blocks joined by wires, as in Unreal Engine.

- **White wires** carry actions: an event fires, then blocks run one after the other
  (if/else, wait, repeat, toggle, random, variables…).
- **Coloured wires** carry values, recomputed for every frame: true/false, numbers, colours.
- The **LED position** block makes an effect differ from one LED to the next: waves, radar sweeps, fire.
- Everything is **live**: values show on the blocks and active wires light up.
  You can also fire an event or force a game value by hand, without the game running.
- Six examples are included, and a blueprint can be exported to a file and shared.

| Shield example | Manufacturer colours |
|---|---|
| ![Shield blueprint](docs/captures/shield.png) | ![Manufacturers](docs/captures/constructeurs.png) |

## What it does not do

- It **never acts in the game**. It reads joystick buttons, it never presses them.
- **Nothing leaves your PC.** No account, no server, no statistics. The page only answers on `127.0.0.1`.
- It does not touch the game's files, memory or anti-cheat. It reads the official telemetry
  (Star Citizen SDK), the state of the two joysticks, and `Game.log` to know when a ship is destroyed.

## Requirements

- Linux (x86-64) and one or two Thrustmaster SOL-R bases (USB `044f:0422` and `044f:042a`).
- Star Citizen 5.0 or later, with telemetry enabled.
- To build: Rust, `curl` and `unzip`.

## Installation

```sh
git clone https://github.com/Artyrix/Starled.git
cd Starled
./build.sh                       # runs the tests, then writes builds/v<version>/

sudo cp udev/70-solr-led.rules /etc/udev/rules.d/
sudo udevadm control --reload    # then unplug and replug the joysticks
```

The first build downloads the `protoc` compiler into `outils/`.

Then give Starled the telemetry passphrase shown in the game (Options > Comms, FOIP, VR):

```sh
mkdir -p ~/.config/starled
nano ~/.config/starled/phrase    # paste the passphrase, save
chmod 600 ~/.config/starled/phrase
```

## Usage

```sh
./builds/v0.6.0/starled-0.6.0 ouvrir   # follow the game and open the settings page
```

| Command | Effect |
|---|---|
| *(none)* | follow the game and serve the page on http://127.0.0.1:8490 |
| `ouvrir` | same, and open the page |
| `test` | same, on the test page |
| `demo` | play every active effect, without the game |
| `sticks` | check access to both joysticks |

Closing the page leaves Starled running; the "Arrêter l'outil" button stops it.
If the game is not found, set its `LIVE` folder in the settings ("Réglages").

## Your data

Everything is in `~/.config/starled`: your settings (`effets.json`) and the passphrase (`phrase`).
Telemetry is used on the spot and never saved. Delete the folder to erase everything.
Questions, bugs or privacy: [open an issue](https://github.com/Artyrix/Starled/issues), without posting your passphrase.

## Known limits

- The LEDs have been checked on real joysticks, and the telemetry against the SDK's mock server.
  Testing in the live game has only just begun: reports are welcome.
- The telemetry does not announce shots: firing is inferred from the trigger when a weapon is ready,
  and the rate of fire is estimated from the weapon's name.
- Self-destruct is inferred from the joystick button you teach it; the keyboard is not read.
- The D1/D2 indicators blink on every change: that is the joystick's own firmware.

## Development

`cargo test --release` runs the tests (set `PROTOC` as `build.sh` does). Comments and names in the code are in French.

| File | Role |
|---|---|
| `src/signaux.rs` | telemetry → states, events and values |
| `src/moteur.rs`, `src/anim.rs` | effects, priorities, animations |
| `src/blueprint.rs` | blueprint blocks, checks and execution |
| `src/usb.rs` | LED protocol |
| `src/page/` | the interface, no framework and no build step |

## Credits and licence

- Starled's code is under the [MIT licence](LICENSE).
- It uses the [Star Citizen SDK](https://github.com/cig-oss/starcitizen-sdk), downloaded by Cargo and not included here.
  It is covered by the *Star Citizen Developer Terms and Licence*: **free, non-commercial use only**.
  Those terms also apply to any build of Starled you share.
- LED protocol: thanks to [gort818/solr-led](https://github.com/gort818/solr-led) and Sammmy1036/SOL-R-LED-Studio.
- [Electrolize](https://fonts.google.com/specimen/Electrolize) font by Cyreal, under the [SIL Open Font License](src/page/OFL.txt).

Star Citizen® and Roberts Space Industries® are trademarks of Cloud Imperium Games. Thrustmaster and SOL-R are trademarks of Guillemot Corporation.
