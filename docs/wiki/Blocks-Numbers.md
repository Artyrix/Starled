# Blocks: Numbers

**English** · [Français](Blocs-Nombres.md) · [All blocks](Blocks.md)

To transform values before sending them to a color or a speed.

[Variable](#variable) · [Math](#math) · [Function](#function) · [Change scale](#change-scale) · [Smooth](#smooth)

## Variable

![Variable](images/en/block-lire.png)

**A number kept in memory. Set it with the slider, or plug a wire into “Value” to make it follow a result.**

Three ways to use it. **By hand**: move the slider and the value follows live; the two small numbers set its ends. **With a wire** on **Value**: it follows a result and the slider moves by itself. **From actions**: **Set a variable** and **Add to a variable** write to it. Two blocks with the same name are the same variable.

> Example: A slider that sets the speed of a wave, or the hit counter shown on the ring.

**Settings on the block**

- the name of the variable
- **Minimum**: end of the slider (0 at first)
- **Maximum**: end of the slider (1 at first)

| Inputs | Kind | Without a wire |
|---|---|---|
| Value | A number | 0 |

| Outputs | Kind |
|---|---|
| (result) | A number |

---

## Math

![Math](images/en/block-calcul.png)

**Operation between two numbers.**

Eight operations. **A × B** between two waves gives an uneven beat; **Remainder of A ÷ B** makes a number go round in circles. Dividing by 0 gives 0.

> Example: Multiply two waves for an uneven beat.

**Settings on the block**

- A + B · A − B · A × B · A ÷ B · The smaller · The larger · Remainder of A ÷ B · A to the power of B

| Inputs | Kind | Without a wire |
|---|---|---|
| A | A number | 0 |
| B | A number | 1 |

| Outputs | Kind |
|---|---|
| (result) | A number |

---

## Function

![Function](images/en/block-fonction.png)

**Transforms a number.**

**1 − x** is the most useful: it turns *full* into *empty*, so a light can grow as a gauge drops. **Ease in and out** softens a movement between 0 and 1.

> Example: With 1 − x, an LED lights up as a gauge empties.

**Settings on the block**

- 1 − x · Without the sign · Rounded · Rounded down · Square root · Ease in and out · Sine (1 = one turn) · After the decimal point

| Inputs | Kind | Without a wire |
|---|---|---|
| (first socket) | A number | 0 |

| Outputs | Kind |
|---|---|
| (result) | A number |

---

## Change scale

![Change scale](images/en/block-plage.png)

**Maps a number from one range to another, without going outside it.**

Reads: *when the number goes from … to …, give … to …*. Example: from 0 to 1, towards 5 to 0.4, gives a wave that beats fast when the shield is empty and slowly when it is full. The result never leaves the target range.

> Example: Turn a shield from 0 to 1 into a speed from 5 to 0.4.

| Inputs | Kind | Without a wire |
|---|---|---|
| Number | A number | 0 |
| From | A number | 0 |
| to | A number | 1 |
| Into | A number | 0 |
| to | A number | 1 |

| Outputs | Kind |
|---|---|
| (result) | A number |

---

## Smooth

![Smooth](images/en/block-lisser.png)

**Follows the number with a delay instead of jumping.**

The number catches up with its target in about **Seconds**. Put it between a game value and a color so that a hit slides instead of jumping.

> Example: A gauge that glides instead of jumping on every hit.

| Inputs | Kind | Without a wire |
|---|---|---|
| Number | A number | 0 |
| Seconds | A number | 0.3 |

| Outputs | Kind |
|---|---|
| (result) | A number |
