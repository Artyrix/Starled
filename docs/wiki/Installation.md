# Installation

**English** · [Français](Installer-Starled.md)

You need one or two Thrustmaster SOL-R bases, Star Citizen 5.0 or later, and Linux (x86-64) or Windows 10/11.

## 1. Install Starled

Download the [latest version](https://github.com/Artyrix/Starled/releases/latest).

**On Linux**

1. Take `Starled-<version>-x86_64.AppImage`.
2. Allow it to run: right-click the file, *Properties*, *Allow executing as a program*. Or in a terminal: `chmod +x Starled-*.AppImage`.
3. Open it. It installs itself in your menu and on the desktop, and starts with your session.
4. If the panel says the LEDs must be allowed, click *Allow*. Your system asks for your password once.

**On Windows**

1. Plug the joysticks in.
2. Open `Starled-Setup-<version>.exe`. It is not signed, so SmartScreen may warn you: *More info*, then *Run anyway*.
3. The installer adds Microsoft's WinUSB driver to the LEDs only. The joystick itself is not touched.

> The Windows version has only been tested under Wine so far. If something fails, [tell us](https://github.com/Artyrix/Starled/issues).

## 2. Connect the game

![](images/en/settings.png)

1. In Star Citizen, open **Options**, then **Comms, FOIP, VR**. Turn telemetry on and copy the passphrase.
2. In Starled, open **Settings**, paste it under **Connection to Star Citizen** and click **Connect**.
3. Get into a ship. The status at the top of the window turns green.

The passphrase stays on your PC. Never post it anywhere, not even in a bug report.

## 3. Teach it your trigger

The game does not announce your shots. Starled works them out from your trigger, so show it which one it is:

1. In **Settings**, find **Watched buttons**.
2. On the **Fire** line, click **Learn**, then press your trigger.
3. Do the same for self-destruct, and for up to four buttons of your own.

Next: [Your first effect](Your-first-effect.md).
