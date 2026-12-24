# Axes, notches and presets

**English** · [Français](Axes-crans-presets.md)

*Since Starled 0.11.0.*

Everything that moves on your joysticks can act on the LEDs. The game still receives all of it: Starled only listens.

## One mood per notch

A **preset** remembers which effects and blueprints are on, and the brightness. Combat, cruise, stealth: turn the selector on the base and everything follows.

![](images/en/presets.png)

1. In **Effects** and **Blueprints**, tick what you want to see.
2. Open **Presets** and click **New preset**. It copies what is on.
3. Give it a name, click **Learn**, then turn the selector to the notch you want.
4. Adjust its list and brightness on the right. Repeat for the other notches.

At startup, Starled reads the position of the selector and applies the matching preset. An effect created later is left alone by older presets until you tick or untick it there.

## With the wheel

The wheel at the bottom left of the base sends one press per notch. With at least two presets, teach it to **Next** and **Previous** at the bottom of the list: it goes through your presets in order. Any other button works too.

## Which number is what

| On the joystick | What Starled sees |
|---|---|
| Rotary selector of the base | buttons 20 to 23, one of them always held |
| Wheel of the base | button 9 or 10 at each notch, 11 when pressed |
| Slider of the base | an axis |
| Stick, twist | axes |
| Left hat of the grip (30) | buttons: 30 pressed, 31 left, 32 up, 33 right, 34 down |
| Right hat of the grip (40) | the **Hat switch** block |

This is the right-handed layout, from the Thrustmaster manual. **Learn** saves you from looking up any of it.

## In a blueprint

- **Joystick axis** gives a position: brightness, color, speed.
- **Rotary selector** with **Color from a list**: one color per notch.
- **Step through a list** for the wheel, which has no position of its own.

Three examples do exactly that in [Recipes](Recipes.md).
