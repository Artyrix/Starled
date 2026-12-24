# Blocks: Time

**English** · [Français](Blocs-Temps.md) · [All blocks](Blocks.md)

What moves by itself: this is where animation comes from.

[Wave](#wave) · [Flicker](#flicker) · [Stopwatch](#stopwatch)

## Wave

![Wave](images/en/block-onde.png)

**Goes back and forth between 0 and 1. The offset makes the wave run along the LEDs.**

The heart of most animations: a number that goes back and forth between 0 and 1. Connect it to **Opacity**, **Intensity** or **Amount**. Connect **Around the ring** to **Offset** and the light spins. The five shapes: **Soft** breathes, **Triangle** goes up and down evenly, **Rises then drops** climbs then drops, **Flash that fades** flashes then fades, **All or nothing** blinks.

> Example: Make an LED breathe, or send a light around the ring.

**Settings on the block**

- Soft · Triangle · Rises then drops · Flash that fades · All or nothing

| Inputs | Kind | Without a wire |
|---|---|---|
| Times per second | A number | 1 |
| Offset | A number | 0 |

| Outputs | Kind |
|---|---|
| (result) | A number |

---

## Flicker

![Flicker](images/en/block-bruit.png)

**Random number between 0 and 1 that changes smoothly. Different on each LED if “Per LED” is checked.**

Random but smooth: perfect for a flame, a tired neon or a damaged cockpit. With **Per LED** ticked, each LED flickers on its own; otherwise they all move together.

> Example: A campfire, or a damaged neon light when the hull is low.

**Settings on the block**

- **Per LED**: ticked at first

| Inputs | Kind | Without a wire |
|---|---|---|
| Times per second | A number | 4 |

| Outputs | Kind |
|---|---|
| (result) | A number |

---

## Stopwatch

![Stopwatch](images/en/block-chrono.png)

**Seconds elapsed since the condition became true, otherwise 0.**

Counts the seconds while the condition is true and falls back to 0 when it stops. Followed by **Change scale** (from 0 to 3 seconds, towards 0 to 1), it makes a light build up while you fire.

> Example: A light that slowly builds up while you fire.

| Inputs | Kind | Without a wire |
|---|---|---|
| Condition | Yes or no | yes |

| Outputs | Kind |
|---|---|
| (result) | A number |
