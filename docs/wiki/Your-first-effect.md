# Your first effect

**English** · [Français](Ton-premier-effet.md)

**The goal:** a red flash on the ring when your hull is hit.

An effect is one sentence: *when* this happens, play *that animation* on *those LEDs*, in *these colors*.

### 1. Create it

Open **Effects**, choose a category, then click **New effect** below the list. Type a name.

![](images/en/effect-1.png)

### 2. Choose when

In **When**, choose **Hull hit**. The menu has two parts:

- **Events** happen once: a hit, a takeoff. The effect plays for **Duration**, then stops.
- **States** last: in quantum, landing gear down. The effect plays for as long as it is true.

![](images/en/effect-2.png)

### 3. Choose the animation

In **Animation**, choose **Flash**. The form adapts: a gauge asks which value to follow, a rotation asks for a speed.

### 4. Choose the LEDs

Double-click **Ring**: only the ring stays selected.

- **One click** on a group adds or removes it.
- **Double-click** keeps only that one.
- **The row of eight numbers** picks the buttons one by one.
- You can also click the LEDs on the drawing.

![](images/en/effect-3.png)

### 5. Choose the colors

Click a color. At the top are the **manufacturer** colors: they change with your ship. Below are **fixed** colors. Take a fixed red.

![](images/en/effect-4.png)

### 6. Try it

Click **Test continuously**: the effect plays in a loop on your real joysticks, without the game. Move **Speed** and **Duration** while it runs.

![](images/en/effect-5.png)

### 7. Set the priority

If two effects want the same LED, the highest **Priority** wins. Keep alerts above 70 and background moods below 20.

## Going further

- Add a condition, such as *only while I hold this button*: [Conditions: if, then, else](Conditions.md).
- Repaint the animation yourself: click **Customize**, then see [Animations](Animations.md).
- When a simple effect is no longer enough: [Your first blueprint](Your-first-blueprint.md).
