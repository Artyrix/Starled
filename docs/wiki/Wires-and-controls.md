# Wires and controls

**English** · [Français](Fils-et-gestes.md)

A blueprint reads from left to right: what happens, what you make of it, then the LEDs. A socket only connects to a socket of the same kind.

| Socket | Meaning |
|---|---|
| ⬜ Action | White. A pulse at one precise moment: do it now. |
| 🔴 Yes or no | Red. True or false, at every moment. |
| 🟢 A number | Green. Often from 0 to 1: 0 = empty or off, 1 = full. |
| 🟡 A color | Yellow. Fixed, or the one of your ship's manufacturer. |

Red and green work together: true is 1, false is 0, and a number above 0.5 counts as true. An input without a wire keeps the value written in the block.

| Gesture | |
|---|---|
| **Connect** | Drag from one socket to another. Let go over empty space: Starled offers the blocks that fit. |
| **Cut a wire** | Alt + click on the wire. |
| **Move around** | Hold the right button, or space. Wheel to zoom, F to see everything. |
| **Copy blocks** | Draw a box around them, then Ctrl+C and Ctrl+V, or Ctrl+D to duplicate. |
| **Enlarge the joysticks** | Drag the left edge of their panel. Double-click it to go back to the original size. |

## Actions or values?

This is the only real difficulty, so take a minute over it.

- An **action** (white) is a moment. *A hit has just landed.* It passes through blocks one after the other, then it is over. **Play once** needs one.
- A **value** (red, green, yellow) is always there. *The shield is at 0.4.* It is worked out again on every frame. **Light up** and **Animate** need one.

| You have | You want | Use |
|---|---|---|
| a condition | an action when it changes | **Condition flips** |
| an action | a condition that lasts | **Toggle**, or a variable |

## What Starled refuses

- **Two sockets of different kinds.** A color does not fit on a number.
- **Two value wires on the same input.** The new one replaces the old one. An action input accepts as many as you like.
- **A value that depends on itself.** To keep a number from one frame to the next, use a variable.
