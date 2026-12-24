# Blocks: Flow

**English** · [Français](Blocs-Deroule.md) · [All blocks](Blocks.md)

To guide actions: choose, wait, repeat, count.

[If… else](#if-else) · [Sequence](#sequence) · [Wait](#wait) · [Repeat](#repeat) · [Toggle](#toggle) · [No more often than](#no-more-often-than) · [Random](#random) · [Set a variable](#set-a-variable) · [Add to a variable](#add-to-a-variable)

## If… else

![If… else](images/en/block-branche.png)

**Sends the action one way or the other depending on the condition.**

The *if… then… else* of actions. An action comes in, the block looks at the condition **at that instant**, and sends it out through **True** or **False**. Leave one side without a wire if nothing should happen.

> Example: On a hit: orange flash if the shield holds, red otherwise.

| Inputs | Kind | Without a wire |
|---|---|---|
| (first socket) | Action | – |
| Condition | Yes or no | yes |

| Outputs | Kind |
|---|---|
| True | Action |
| False | Action |

---

## Sequence

![Sequence](images/en/block-sequence.png)

**Fires the outputs in order, at the same instant.**

Starts up to four things from a single action, from 1 to 4, within the same frame. To leave time between them, add **Wait** after an output.

> Example: One event that plays a flash and adds 1 to a counter.

| Inputs | Kind | Without a wire |
|---|---|---|
| (first socket) | Action | – |

| Outputs | Kind |
|---|---|
| 1 | Action |
| 2 | Action |
| 3 | Action |
| 4 | Action |

---

## Wait

![Wait](images/en/block-attendre.png)

**Lets time pass before continuing. An action received while waiting is ignored.**

Holds the action, then lets it go. While it waits, any other action coming in is ignored: ten hits in a row give only one delayed flash.

> Example: Light the ring half a second after the logo.

| Inputs | Kind | Without a wire |
|---|---|---|
| (first socket) | Action | – |
| Seconds | A number | 0.5 |

| Outputs | Kind |
|---|---|
| (result) | Action |

---

## Repeat

![Repeat](images/en/block-repeter.png)

**Fires “Each time” several times, then “Done”.**

**Each time** leaves **Times** times, with **Seconds between** between two, then **Done** leaves once. **Number (count)** gives the current round, starting at 1: use it to change the color each time. A new action starts the count again.

> Example: Three flashes in a row when a missile is fired at you.

| Inputs | Kind | Without a wire |
|---|---|---|
| (first socket) | Action | – |
| Times | A number | 3 |
| Seconds between | A number | 0.2 |

| Outputs | Kind |
|---|---|
| Each time | Action |
| Done | Action |
| Number (count) | A number |

---

## Toggle

![Toggle](images/en/block-bascule.png)

**Once A, once B. “On A” remembers the position.**

Works like a light switch: first action through A, second through B, and so on. **On A** can feed **Active** directly, which makes a button turn a mood on and off.

> Example: The same button turns a mood on, then off.

| Inputs | Kind | Without a wire |
|---|---|---|
| (first socket) | Action | – |

| Outputs | Kind |
|---|---|
| A | Action |
| B | Action |
| On A | Yes or no |

---

## No more often than

![No more often than](images/en/block-limite.png)

**Lets one action through, then blocks the next ones for the given time.**

Lets the first action through at once, then blocks the others for **Seconds**. Unlike **Wait**, there is no delay. Put it after an event that can come in bursts, such as shield hits.

> Example: Keep ten hits per second from starting ten animations.

| Inputs | Kind | Without a wire |
|---|---|---|
| (first socket) | Action | – |
| Seconds | A number | 1 |

| Outputs | Kind |
|---|---|
| (result) | Action |

---

## Random

![Random](images/en/block-hasard.png)

**Goes out through A or B, by chance.**

**Chance of A** goes from 0 (always B) to 1 (always A). Chain two of them to choose between three effects.

> Example: Mix two different flashes in no predictable order.

| Inputs | Kind | Without a wire |
|---|---|---|
| (first socket) | Action | – |
| Chance of A | A number | 0.5 |

| Outputs | Kind |
|---|---|
| A | Action |
| B | Action |

---

## Set a variable

![Set a variable](images/en/block-mettre.png)

**Keeps a number in memory under a name.**

Writes a number under a name. Every **Variable** block with the same name in this blueprint reads it. Variables are private to their blueprint and forgotten when Starled restarts.

> Example: Reset a hit counter to zero at takeoff.

**Settings on the block**

- **Name**: the name of the variable

| Inputs | Kind | Without a wire |
|---|---|---|
| (first socket) | Action | – |
| Value | A number | 1 |

| Outputs | Kind |
|---|---|
| (result) | Action |

---

## Add to a variable

![Add to a variable](images/en/block-ajouter.png)

**Adds (or subtracts, if negative), then stays between the two limits.**

Adds to the number already kept, then keeps the result between **Minimum** and **Maximum**. A negative number subtracts. This is how you count hits, for example.

> Example: Count the hits you take, up to 5.

**Settings on the block**

- **Name**: the name of the variable

| Inputs | Kind | Without a wire |
|---|---|---|
| (first socket) | Action | – |
| Add | A number | 1 |
| Minimum | A number | 0 |
| Maximum | A number | 10 |

| Outputs | Kind |
|---|---|
| (result) | Action |
