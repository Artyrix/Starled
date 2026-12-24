# Blocks: Joystick

**English** · [Français](Blocs-Joystick.md) · [All blocks](Blocks.md)

What your hands do: buttons, stick, sliders, hat, rotary selector. Starled only listens, the game still receives everything.

[Joystick button](#joystick-button) · [Joystick axis](#joystick-axis) · [Hat switch](#hat-switch) · [Rotary selector](#rotary-selector)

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

## Joystick axis

![Joystick axis](images/en/block-axe.png)

**Stick, twist, slider… Click Learn, then move it. “Position” goes from 0 to 1, “From center” from −1 to 1.**

Click **Learn**, then move what you want to use: stick, twist, base slider. **Position** goes from 0 to 1 and suits an opacity or a color mix. **From center** goes from −1 to 1, with 0 in the middle: use it for the stick, whose resting place is the center. **Dead zone** ignores small movements around it. If the joystick is unplugged, the axis reads as centered. *Since 0.11.0.*

> Example: The slider on the base sets the brightness of the ring.

**Settings on the block**

- the axis to follow
- **Reverse**: not ticked at first

| Inputs | Kind | Without a wire |
|---|---|---|
| Dead zone | A number | 0.05 |

| Outputs | Kind |
|---|---|
| Position | A number |
| From center | A number |

---

## Hat switch

![Hat switch](images/en/block-chapeau.png)

**The right hat on the grip (40): one action per direction, and a condition while it is held. The left one (30) sends buttons: use “Joystick button”.**

For the right hat on the grip, marked 40. Pushed diagonally, it gives two directions at once. The left hat, marked 30, sends plain buttons (30 pressed, 31 left, 32 up, 33 right, 34 down): use **Joystick button** for it, as [The Snake?!](The-Snake.md) does. *Since 0.11.0.*

> Example: The light goes to the side you push the hat.

**Settings on the block**

- **Stick**: Left · Right

| Outputs | Kind |
|---|---|
| Up | Action |
| Right | Action |
| Down | Action |
| Left | Action |
| Up held | Yes or no |
| Right held | Yes or no |
| Down held | Yes or no |
| Left held | Yes or no |

---

## Rotary selector

![Rotary selector](images/en/block-cran.png)

**The selector on the base (buttons 20 to 23). Gives its position, from 1 to 4, even if it has not moved since startup.**

The rotary selector at the bottom right of the base always sits on one of four notches. **Notch** gives its number at any time, including right after startup. **Changes** leaves when you turn it. Connect **Notch** to **Place** on a list block to give each notch its own color or speed. To switch whole sets of effects, [Axes, notches and presets](Axes-notches-presets.md) is simpler. *Since 0.11.0.*

> Example: A different ring color on each notch.

**Settings on the block**

- **Stick**: Left · Right

| Outputs | Kind |
|---|---|
| Changes | Action |
| Notch | A number |
