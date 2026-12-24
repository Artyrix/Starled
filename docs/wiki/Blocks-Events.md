# Blocks: Events

**English** · [Français](Blocs-Evenements.md) · [All blocks](Blocks.md)

Where scripts start. They send **actions** (white wires) when something happens. The *Fire* button on each one lets you start it by hand.

[Game event](#game-event) · [State change](#state-change) · [Condition flips](#condition-flips) · [Joystick button](#joystick-button) · [Every…](#every) · [On start](#on-start)

## Game event

![Game event](images/en/block-evt.png)

**Fires once, the moment the game reports the event.**

Use it for things that happen in an instant: a hit, a takeoff, a decoy. It has no memory: the action leaves once and the block waits for the next event. For things that last, use **Game state** instead.

> Example: A white flash on every shield hit.

**Settings on the block**

- an event, see [Everything the game reports](Game-signals.md)

| Outputs | Kind |
|---|---|
| (result) | Action |

---

## State change

![State change](images/en/block-debut.png)

**Fires when a game state begins, then when it ends.**

Turns a state into two actions. **Begins** leaves when the state begins, **Ends** when it ends. Handy to play one animation when the boost starts and another when it stops.

> Example: One animation when boost starts, another when it stops.

**Settings on the block**

- a state, see [Everything the game reports](Game-signals.md)

| Outputs | Kind |
|---|---|
| Begins | Action |
| Ends | Action |

---

## Condition flips

![Condition flips](images/en/block-front.png)

**Fires the moment the condition becomes true, or false again.**

Same idea, but with any condition you build yourself. Connect a yes/no wire to **Condition**: the action leaves only when the answer changes, not on every frame. Typical use: **Compare** the hull with 0.3, then warn once when it drops below.

> Example: Warn just once when the hull drops below 30%.

| Inputs | Kind | Without a wire |
|---|---|---|
| Condition | Yes or no | no |

| Outputs | Kind |
|---|---|
| Becomes true | Action |
| Becomes false | Action |

---

## Joystick button

![Joystick button](images/en/block-bouton.png)

**Click Learn, then press the button you want. The tool watches it, it never presses it for you.**

Click **Learn**, then press the button on the joystick. **Pressed** and **Released** are actions; **Held** stays true as long as your finger is on the button, so it can be used as a condition. The game still receives the button as usual.

> Example: Change the cockpit mood with a spare joystick button.

**Settings on the block**

- the button to watch

| Outputs | Kind |
|---|---|
| Pressed | Action |
| Released | Action |
| Held | Yes or no |

---

## Every…

![Every…](images/en/block-chaque.png)

**Fires at regular intervals while “Active” is true.**

A metronome. The first action leaves as soon as **Active** becomes true, then one every **Seconds**. When **Active** is false it stops and starts afresh next time.

> Example: A flash every two seconds while a missile is incoming.

| Inputs | Kind | Without a wire |
|---|---|---|
| Active | Yes or no | yes |
| Seconds | A number | 1 |

| Outputs | Kind |
|---|---|
| (result) | Action |

---

## On start

![On start](images/en/block-lancement.png)

**Fires once, when the blueprint starts running.**

Leaves once when Starled starts, when you switch the blueprint on, or when you click **Restart**. Mostly used with **Set a variable** to set a starting value.

> Example: Give a counter its starting value.

| Outputs | Kind |
|---|---|
| (result) | Action |
