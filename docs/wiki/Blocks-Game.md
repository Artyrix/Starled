# Blocks: Game

**English** · [Français](Blocs-Jeu.md) · [All blocks](Blocks.md)

What the game says right now. Select one while testing to force its value.

[Game state](#game-state) · [Effect playing](#effect-playing) · [Game value](#game-value) · [Measurement](#measurement) · [Manufacturer](#manufacturer) · [Ship name](#ship-name)

## Game state

![Game state](images/en/block-etat.png)

**True as long as the state lasts.**

The most used block. Connect it to **Active** on **Light up** or **Animate** and the light stays on for as long as the state lasts. All states are listed in [Everything the game reports](Game-signals.md).

> Example: Light the ring while you are at the controls.

**Settings on the block**

- a state, see [Everything the game reports](Game-signals.md)

| Outputs | Kind |
|---|---|
| (result) | Yes or no |

---

## Effect playing

![Effect playing](images/en/block-encours.png)

**True while an effect or another blueprint is playing. “Delay” keeps it true for a few seconds after the end.**

Tells you whether another effect or blueprint is lighting LEDs right now. Its red output is a condition; **Begins** and **Ends** are actions. **Delay** keeps it true for a few seconds after the end: useful with short flashes, so that you have time to press a button. An effect that is hidden by another one with a higher priority still counts as playing; one that is switched off does not.

> Example: A button that plays an explosion during a missile alert, and a plain flash otherwise.

**Settings on the block**

- the effect or blueprint to watch

| Inputs | Kind | Without a wire |
|---|---|---|
| Delay | A number | 0 |

| Outputs | Kind |
|---|---|
| Begins | Action |
| Ends | Action |
| (result) | Yes or no |

---

## Game value

![Game value](images/en/block-valeur.png)

**From 0 to 1: 1 = full. “Known” is false if the ship does not provide this value.**

A gauge between 0 (empty) and 1 (full): shield, hull, fuel, speed… Connect it to **Amount** on **Mix** to change a color, or to **Change scale** to turn it into a speed. Some ships do not report every value: **Known** is then false and the value reads 0.

> Example: Turn the ring red as the shield drops.

**Settings on the block**

- a value, see [Everything the game reports](Game-signals.md)

| Outputs | Kind |
|---|---|
| (result) | A number |
| Known | Yes or no |

---

## Measurement

![Measurement](images/en/block-mesure.png)

**Heartbeats per second, or estimated shots per second for the weapon.**

A rhythm, in beats per second. Connect it to **Times per second** on **Wave**: the light then beats with your character's heart, or at the estimated rate of fire of the weapon. The game does not announce shots, so the rate of fire is worked out from the weapon's name.

> Example: Make an LED beat with your character's heart.

**Settings on the block**

- Heart rate · Rate of fire

| Outputs | Kind |
|---|---|
| (result) | A number |

---

## Manufacturer

![Manufacturer](images/en/block-marque.png)

**True if the ship comes from this manufacturer.**

True while the ship you fly comes from this manufacturer. Combine it with **And** to keep an effect for one brand only.

> Example: An effect just for Drake ships.

**Settings on the block**

- the manufacturer

| Outputs | Kind |
|---|---|
| (result) | Yes or no |

---

## Ship name

![Ship name](images/en/block-vaisseau.png)

**True if the ship name contains this text, for example “gladius”.**

Compares the ship's internal name with your text, ignoring capitals. *cutlass* matches every Cutlass, *cutlass_black* only the Black. An empty text never matches.

> Example: An effect that only plays in your Gladius.

**Settings on the block**

- text to look for in the name, *gladius* for example

| Outputs | Kind |
|---|---|
| (result) | Yes or no |
