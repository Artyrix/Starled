# Troubleshooting

**English** · [Français](Depannage.md)

## The LEDs stay dark

1. Open **Joysticks**. Each base should say that Starled drives it.
2. If it says access must be allowed (Linux), click *Allow*, then unplug and replug the joystick.
3. If you used **Restore factory joysticks**, take the LEDs back on the same page.
4. Check **Brightness** in **Settings**.

## The LEDs light up, but do not follow the game

1. Look at the status at the top of the window.
2. Check that telemetry is on in the game, then paste the passphrase again in **Settings**.
3. Nothing happens in a menu or on foot? That is normal for most effects: get into a ship.
4. Is **Test continuously** still running, or are you on the **Test** page? Both hide the game.

## Weapon fire does nothing

Teach Starled your trigger: **Settings**, **Fire** line. The weapon must also be ready: no shots in an armistice zone or when it overheats.

## An effect does not show

- Is it ticked in the list?
- Are its conditions true? See [Conditions: if, then, else](Conditions.md).
- Another effect may cover it. Raise its **Priority**.

## A blueprint does nothing

1. Run **Test continuously** and follow the values from left to right. The first one that does not move is the culprit.
2. Does the script end with **Light up**, **Animate** or **Play once**? Without one of them, no LED lights up.
3. **Play once** needs a white wire; **Light up** needs a red one or none.
4. Click a *Game* block to force its value and test the rest.
5. *Actions are going round in circles*: add an **Wait** block to the loop.

## Starled crashed or froze

It restarts what stopped and shows a message. To help us fix it:

1. **Settings**, then **Copy the report**.
2. Paste it into a [new issue](https://github.com/Artyrix/Starled/issues/new) and say what you were doing.

The report holds the last lines of the log, without your user name or passphrase. The full log is on your PC only: **Open the log**.

## Colors remain after quitting

Unplug the joystick and plug it back in: colors are not stored in it.
