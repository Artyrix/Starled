# Your first blueprint

**English** · [Français](Ton-premier-blueprint.md)

**The goal:** when you fire, the thumb LED of the right joystick pulses from beige to orange.

A blueprint is a small program made of blocks. You read it from left to right: **what happens → what you make of it → the LEDs**.

### 1. Open an empty canvas

In **Blueprints**, open **My blueprints**, then **New blueprint…** and **Empty**.

![](images/en/blueprint-1.png)

### 2. Say when

Right-click the canvas and type *state*: add **Game state**, then choose **Weapons firing** in it. The block is true for as long as you fire.

![](images/en/blueprint-2.png)

### 3. Say where

Add **Light up**. In **LED**, double-click **Top (thumb)**. In **Stick**, choose **Right**.

![](images/en/blueprint-3.png)

### 4. Connect them

Drag from the red socket of **Game state** to **Active**. Red goes with red: it is a yes/no. **You already have a working script**: the thumb lights up when you fire.

![](images/en/blueprint-4.png)

### 5. Add two colors

Add **Mix**. Put beige in A and orange in B, then connect it to **Color** on **Light up**. For now the color sits halfway, because **Amount** is 0.5.

![](images/en/blueprint-5.png)

### 6. Make it move

Add **Wave**, choose **Rises then drops** and type 10 in **Times per second**. Connect it to **Amount**: the mix now goes from beige to orange ten times per second.

![](images/en/blueprint-6.png)

### 7. Try it

Click **Test continuously**. The numbers on the blocks move and active wires light up: this is the best way to understand what a script does. Click a block to read what it is for.

![](images/en/blueprint-7.png)

### 8. Add a control

Add **Variable**, set its ends to 1 and 15, and connect it to **Times per second**. Its slider now sets the speed, live.

![](images/en/blueprint-8.png)

For it to work in the game, teach Starled your trigger first: **Settings**, **Fire** line.

> **Stuck?** In the app, the **Guide** tab opens the finished example in one click.

## Three habits that help

- **Test after every wire.** You see at once which one broke something.
- **Start from the LEDs** if you are lost: what color do they get, and where does it come from?
- **Write a **Note**** for yourself, or for the people you share it with.

Next: [Wires and controls](Wires-and-controls.md), [Conditions: if, then, else](Conditions.md), [All blocks](Blocks.md).
