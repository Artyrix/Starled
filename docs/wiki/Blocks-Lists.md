# Blocks: Lists

**English** · [Français](Blocs-Listes.md) · [All blocks](Blocks.md)

To choose among several values, or remember a series of them. A place is counted from 1.

[Step through a list](#step-through-a-list) · [Route](#route) · [Number from a list](#number-from-a-list) · [Color from a list](#color-from-a-list) · [Add to a list](#add-to-a-list) · [Remove from a list](#remove-from-a-list) · [Read a list](#read-a-list)

## Step through a list

![Step through a list](images/en/block-rang.png)

**For a wheel that sends one press per notch: remembers where you are, from 1 to the number of places.**

The wheel at the bottom left of the base has no position of its own: each notch is one short press of button 9 or 10. This block does the counting. Connect one button to **Next**, the other to **Previous**, and use **Place** with a list. **Wrap around** decides what happens after the last place. *Since 0.11.0.*

> Example: Scroll through your favorite colors with the wheel.

**Settings on the block**

- **Wrap around**: ticked at first

| Inputs | Kind | Without a wire |
|---|---|---|
| Next | Action | – |
| Previous | Action | – |
| Back to 1 | Action | – |
| Number of places | A number | 4 |

| Outputs | Kind |
|---|---|
| Changes | Action |
| Place | A number |

---

## Route

![Route](images/en/block-aiguille.png)

**Sends the action to the output with this number.**

Like **If… else**, with eight ways out instead of two. The action leaves by the output whose number is on **Place**; outside 1 to 8, nothing leaves. *Since 0.11.0.*

> Example: A different animation for each notch of the selector.

| Inputs | Kind | Without a wire |
|---|---|---|
| (first socket) | Action | – |
| Place | A number | 1 |

| Outputs | Kind |
|---|---|
| 1 | Action |
| 2 | Action |
| 3 | Action |
| 4 | Action |
| 5 | Action |
| 6 | Action |
| 7 | Action |
| 8 | Action |

---

## Number from a list

![Number from a list](images/en/block-parmi.png)

**Gives the number stored at this place.**

Eight numbers in a row, and **Place** picks one. Below 1 it gives the first, above 8 the last. Each line can also receive a wire. *Since 0.11.0.*

> Example: Slow, medium, fast: one wave speed per notch.

| Inputs | Kind | Without a wire |
|---|---|---|
| Place | A number | 1 |
| 1 | A number | 1 |
| 2 | A number | 2 |
| 3 | A number | 3 |
| 4 | A number | 4 |
| 5 | A number | 5 |
| 6 | A number | 6 |
| 7 | A number | 7 |
| 8 | A number | 8 |

| Outputs | Kind |
|---|---|
| (result) | A number |

---

## Color from a list

![Color from a list](images/en/block-parmi_c.png)

**Gives the color stored at this place.**

The same with colors. Connected to **Rotary selector**, it gives one color per notch. With **LED position**, it can even give one color per LED. *Since 0.11.0.*

> Example: Blue when cruising, red in combat, green when mining.

| Inputs | Kind | Without a wire |
|---|---|---|
| Place | A number | 1 |
| 1 | A color | Main (manufacturer) |
| 2 | A color | Accent 1 (manufacturer) |
| 3 | A color | Vivid (manufacturer) |
| 4 | A color | Critical (manufacturer) |
| 5 | A color | none |
| 6 | A color | none |
| 7 | A color | none |
| 8 | A color | none |

| Outputs | Kind |
|---|---|
| (result) | A color |

---

## Add to a list

![Add to a list](images/en/block-l_ajoute.png)

**Stores a number in a list that grows, up to 200 numbers.**

A real list, that grows as you add to it. Every block with the same name works on the same list, inside this blueprint. Beyond 200 numbers, additions are ignored. Like variables, lists start empty each time Starled starts. *Since 0.11.0.*

> Example: Remember the LEDs touched one after another.

**Settings on the block**

- **Name**: the name of the list
- At the end · At the start

| Inputs | Kind | Without a wire |
|---|---|---|
| (first socket) | Action | – |
| Number | A number | 1 |

| Outputs | Kind |
|---|---|
| (result) | Action |

---

## Remove from a list

![Remove from a list](images/en/block-l_retire.png)

**Takes a number out of the list, or empties it. “Removed” keeps the last number taken out.**

Takes away the first number, the last one, or everything. Adding at the end and removing the first keeps only the latest events. The action goes on even if the list was already empty. *Since 0.11.0.*

> Example: Forget the oldest of the last five hits.

**Settings on the block**

- **Name**: the name of the list
- The first · The last · All

| Inputs | Kind | Without a wire |
|---|---|---|
| (first socket) | Action | – |

| Outputs | Kind |
|---|---|
| (result) | Action |
| Removed | A number |

---

## Read a list

![Read a list](images/en/block-l_lit.png)

**The number at this place, how many there are, and whether the list contains the number you look for.**

Three answers at once: the number at **Place** (the first is 1, and 0 comes out if there is nothing there), how many there are, and whether **Number to find** is somewhere in the list. Worked out LED by LED, **Contains** can draw a whole shape: this is how [The Snake?!](The-Snake.md) shows the snake. *Since 0.11.0.*

> Example: Light only the LEDs whose number is in the list.

**Settings on the block**

- **Name**: the name of the list

| Inputs | Kind | Without a wire |
|---|---|---|
| Place | A number | 1 |
| Number to find | A number | 0 |

| Outputs | Kind |
|---|---|
| Number | A number |
| How many | A number |
| Contains | Yes or no |
