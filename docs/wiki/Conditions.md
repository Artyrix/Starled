# Conditions: if, then, else

**English** · [Français](Conditions-si-alors.md)

*I press this button while that effect is playing, so do something else.* That is a condition. It can be about three things, which you can combine:

| Condition | True while… |
|---|---|
| **A button** | you hold this joystick button |
| **An effect or a blueprint** | it is playing, whatever started it |
| **A game state** | it lasts: in combat, landed, shields off… |

None of them is required: an effect can depend on another effect alone, with no button at all.

## The simple way: in an effect

![](images/en/condition-menu.png)

1. Open an effect. On the **Only if** line, click **+ Condition**.
2. Choose a button to teach, an effect, or a game state.
3. Add others if you need to, up to four. **All** of them must be true.
4. Click a condition to ask for the **opposite**. It turns red.

![](images/en/condition-effect.png)

This one reads: *when the hull is hit, only if the missile alert is playing and I am not holding button 5*.

**When are conditions checked?**

- With an **event**, at the moment it happens. Letting go of the button afterwards does not stop the flash.
- With a **state**, all the time. The effect starts when everything is true and stops as soon as something is not.

**To react to a condition alone**, set **When** to **Always**: the effect plays whenever the conditions are true.

## The complete way: in a blueprint

An effect can only play or not play. For an **else**, a delay or a counter, use blocks:

![](images/en/condition-blueprint.png)

1. **Joystick button** sends the action when you press.
2. **Effect playing** answers the question *is it playing?*
3. **If… else** sends the action to **True** or **False**.
4. Each side plays its own animation.

Replace the first block to start from something else: **Game event** for a hit, or the **Begins** output of **Effect playing** to react to the effect itself, without any button.

### Common conditions

| You want | Blocks |
|---|---|
| A **and** B | **And** |
| A **or** B | **Or** |
| A **but not** B | **Not** on B, then **And** |
| Shield under 30% | **Game value** → **Compare** |
| Warn only once | the condition → **Condition flips** |
| Up to 2 seconds after an effect | **Effect playing** with **Delay** at 2 |
| Held for more than a second | **Held** → **Stopwatch** → **Compare** |
