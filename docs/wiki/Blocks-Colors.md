# Blocks: Colors

**English** · [Français](Blocs-Couleurs.md) · [All blocks](Blocks.md)

To make a color. Everything here goes to the yellow input of an LED block.

[Color](#color) · [Mix](#mix) · [Rainbow](#rainbow) · [Intensity](#intensity)

## Color

![Color](images/en/block-couleur.png)

**Fixed color, or the ship manufacturer's.**

Use it when the same color goes to several blocks: change it once and everything follows. A manufacturer color changes with the ship.

> Example: The same color sent to several blocks.

**Settings on the block**

- the color

| Outputs | Kind |
|---|---|
| (result) | A color |

---

## Mix

![Mix](images/en/block-melange.png)

**0 gives A, 1 gives B, a mix in between.**

**Amount** decides the mix: 0 gives A, 1 gives B, 0.5 half of each. Connect a game value and the color tells you the state of the ship; connect an **Wave** and it pulses.

> Example: Go from blue to red based on the shield.

| Inputs | Kind | Without a wire |
|---|---|---|
| A | A color | Critical (manufacturer) |
| B | A color | Main (manufacturer) |
| Amount | A number | 0.5 |

| Outputs | Kind |
|---|---|
| (result) | A color |

---

## Rainbow

![Rainbow](images/en/block-teinte.png)

**Makes a color. The hue goes around the colors from 0 to 1.**

**Hue** runs through the rainbow: 0 red, 0.33 green, 0.66 blue, 1 red again. **Saturation** at 0 gives white, **Intensity** at 0 gives black.

> Example: With the LED position, a rainbow on the ring.

| Inputs | Kind | Without a wire |
|---|---|---|
| Hue | A number | 0 |
| Saturation | A number | 1 |
| Intensity | A number | 1 |

| Outputs | Kind |
|---|---|
| (result) | A color |

---

## Intensity

![Intensity](images/en/block-intensite.png)

**Darkens a color: 1 = as is, 0 = off.**

Makes a color darker while keeping its tint. Different from **Opacity** on **Light up**, which lets you see the effects underneath.

> Example: Keep the ship's color, but very dim.

| Inputs | Kind | Without a wire |
|---|---|---|
| Color | A color | Main (manufacturer) |
| Intensity | A number | 0.5 |

| Outputs | Kind |
|---|---|
| (result) | A color |
