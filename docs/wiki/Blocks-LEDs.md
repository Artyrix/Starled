# Blocks: LED

**English** · [Français](Blocs-LED.md) · [All blocks](Blocks.md)

Where scripts end: what the joysticks actually show.

[LED position](#led-position) · [Light up](#light-up) · [Animate](#animate) · [Play once](#play-once)

## LED position

![LED position](images/en/block-led.png)

**Where the LED being computed is: the effect can change from one LED to the next.**

The block that makes effects move. **Light up** works out its color once per LED; this block says which LED it is at. **Around the ring** goes from 0 to 1 clockwise from the top, **Left → right** and **Front → pilot** give the place on the base, **Right stick** tells the two joysticks apart. It only makes sense when it leads to **Light up**.

> Example: Connected to a wave's offset, the light spins around the ring.

| Outputs | Kind |
|---|---|
| Around the ring | A number |
| Left → right | A number |
| Front → pilot | A number |
| Distance to the stick | A number |
| Right stick | Yes or no |

---

## Light up

![Light up](images/en/block-allumer.png)

**Colors the LEDs while “Active” is true. Everything feeding it is computed LED by LED.**

Where most blueprints end. Choose the LEDs and the joystick, then give it a color. **Opacity** below 1 lets the effects underneath show through. If several blocks paint the same LED, the highest **Layer** wins.

> Example: The last block of most blueprints: it puts your color on the chosen LEDs.

**Settings on the block**

- **LED**: groups, or single LEDs; double-click keeps only one group
- **Stick**: Both · Left · Right
- **Layer**: the highest is painted on top

| Inputs | Kind | Without a wire |
|---|---|---|
| Active | Yes or no | yes |
| Color | A color | Main (manufacturer) |
| Opacity | A number | 1 |

---

## Animate

![Animate](images/en/block-animer.png)

**Plays an animation while “Active” is true.**

Plays a ready-made animation, or one of yours, for as long as **Active** is true. **Speed** is the number of repeats per second. **Tracked value** drives gauges: connect the shield to it and choose **Gauge**.

> Example: A rotation on the ring while quantum charges.

**Settings on the block**

- the animation, ready-made or yours
- **LED**: groups, or single LEDs; double-click keeps only one group
- **Stick**: Both · Left · Right
- **Layer**: the highest is painted on top

| Inputs | Kind | Without a wire |
|---|---|---|
| Active | Yes or no | yes |
| Color 1 | A color | Accent 1 (manufacturer) |
| Color 2 | A color | Main 15 % (manufacturer) |
| Color 3 | A color | none |
| Speed | A number | 1 |
| Tracked value | A number | 1 |
| Opacity | A number | 1 |

---

## Play once

![Play once](images/en/block-jouer.png)

**Plays an animation for the given duration, then “Done”.**

Needs an action (white wire), not a state. The animation lasts **Seconds**, then **Done** leaves: connect it to another block to chain animations. **Stop** cuts it short. A new action starts it again from the beginning.

> Example: A short flash on each hit, then nothing.

**Settings on the block**

- the animation, ready-made or yours
- **LED**: groups, or single LEDs; double-click keeps only one group
- **Stick**: Both · Left · Right
- **Layer**: the highest is painted on top

| Inputs | Kind | Without a wire |
|---|---|---|
| (first socket) | Action | – |
| Stop | Action | – |
| Seconds | A number | 0.6 |
| Color 1 | A color | Vivid (manufacturer) |
| Color 2 | A color | none |
| Color 3 | A color | none |
| Speed | A number | 1 |
| Tracked value | A number | 1 |
| Opacity | A number | 1 |

| Outputs | Kind |
|---|---|
| Done | Action |
| Playing | Yes or no |
