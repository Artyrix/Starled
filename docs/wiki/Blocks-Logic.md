# Blocks: Logic

**English** · [Français](Blocs-Logique.md) · [All blocks](Blocks.md)

To combine conditions and choose between two values.

[And](#and) · [Or](#or) · [Not](#not) · [Compare](#compare) · [Choose a number](#choose-a-number) · [Choose a color](#choose-a-color)

## And

![And](images/en/block-et.png)

**True if everything is true.**

Inputs without a wire count as true, so you can use two or three. Chain several blocks if you need more.

> Example: Alert only if you are flying and the shield is low.

| Inputs | Kind | Without a wire |
|---|---|---|
| A | Yes or no | yes |
| B | Yes or no | yes |
| C | Yes or no | yes |

| Outputs | Kind |
|---|---|
| (result) | Yes or no |

---

## Or

![Or](images/en/block-ou.png)

**True if at least one is true.**

Inputs without a wire count as false. Use it to give the same reaction to several situations.

> Example: The same red for a missile or a critical hull.

| Inputs | Kind | Without a wire |
|---|---|---|
| A | Yes or no | no |
| B | Yes or no | no |
| C | Yes or no | no |

| Outputs | Kind |
|---|---|
| (result) | Yes or no |

---

## Not

![Not](images/en/block-non.png)

**Inverts the condition.**

True becomes false and false becomes true. Put it before **And** to say *and not*: in flight **and not** in quantum.

> Example: Switch an effect off during quantum travel.

| Inputs | Kind | Without a wire |
|---|---|---|
| (first socket) | Yes or no | no |

| Outputs | Kind |
|---|---|
| (result) | Yes or no |

---

## Compare

![Compare](images/en/block-compare.png)

**Compares two numbers.**

Turns numbers into a yes/no. A is usually a game value and B the limit you type in. **Roughly equal** accepts a gap of less than 0.01.

> Example: Know whether the shield is below 0.3.

**Settings on the block**

- A less than B · A greater than B · Roughly equal

| Inputs | Kind | Without a wire |
|---|---|---|
| A | A number | 0 |
| B | A number | 0.5 |

| Outputs | Kind |
|---|---|
| (result) | Yes or no |

---

## Choose a number

![Choose a number](images/en/block-choisir.png)

**Gives A if the condition is true, otherwise B.**

A switch for numbers. Often used on a speed or an opacity: 5 in combat, 1 otherwise.

> Example: A fast wave in combat, a slow one the rest of the time.

| Inputs | Kind | Without a wire |
|---|---|---|
| Condition | Yes or no | no |
| If true | A number | 1 |
| Otherwise | A number | 0 |

| Outputs | Kind |
|---|---|
| (result) | A number |

---

## Choose a color

![Choose a color](images/en/block-choisir_c.png)

**Gives A if the condition is true, otherwise B.**

The same switch, for colors. For a smooth change rather than a sudden one, use **Mix**.

> Example: Red if a missile is incoming, otherwise the ship's color.

| Inputs | Kind | Without a wire |
|---|---|---|
| Condition | Yes or no | no |
| If true | A color | Critical (manufacturer) |
| Otherwise | A color | Main (manufacturer) |

| Outputs | Kind |
|---|---|
| (result) | A color |
