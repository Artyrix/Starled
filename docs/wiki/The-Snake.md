# The Snake?!

**English** · [Français](Le-Snake.md)

*What if you could play Snake on your joysticks?*

![](images/snake.gif)

**This is a proof of concept.** Nobody needs Snake in a cockpit. But if blocks and wires can run a whole game, with a board, rules, a score and a game over, they can certainly run the lighting you have in mind.

Starled contains nothing made for it. No hidden game, no code: the blueprint is all there is. 166 blocks, 18 of which are comments.

## Get it

**[⬇ The-Snake.led](https://raw.githubusercontent.com/wiki/Artyrix/Starled/files/The-Snake.led)** (right-click, *Save link as…*) · [version française](https://raw.githubusercontent.com/wiki/Artyrix/Starled/files/The-Snake-FR.led)

1. You need Starled **0.11.0** or later: the snake lives in the new list blocks. If [the latest version](https://github.com/Artyrix/Starled/releases/latest) is still 0.10.0, this one is on its way.
2. In Starled, open **Blueprints** and drop the file on the canvas.
3. Press the left hat of the **right** grip, the one marked 30.

No joystick? Click **Run** on the *Joystick button* blocks: the game runs just as well on the drawing.

## Play

| Left hat, right grip | |
|---|---|
| Press | new game |
| Left, right | steer |
| Up, down | change row |

White is the head, green the body, red the food. You leave on the right and come back on the left. The snake speeds up as it grows, and the ring turns gold when you beat your record.

> The game still receives these buttons. Play in the menu or on the ground, and untick the blueprint before you fly: it covers your other effects.

## How it works

![](images/en/snake-idea.png)

**The board.** Both bases side by side make 2 rows of 14 cells, numbered from 1 to 28. With two rows, one rule had to change: up and down switch row, then the snake goes on straight.

**The snake is a list** of cell numbers, tail first. This is the whole trick:

| What happens | What the blueprint does |
|---|---|
| Move | **Add to a list** puts the next cell at the end, **Remove from a list** takes the first one away |
| Eat | add, but remove nothing: the snake is one cell longer |
| Crash | **Read a list** says the next cell is already in the list |

**The clock.** **Every…** gives the beat. **Change scale** turns the length of the list into a pause, from 0.42 to 0.17 seconds.

**The screen.** The same blocks are worked out again for each LED. **LED position** tells it which cell it is, then it asks: am I the head? In the list? The food? Each answer picks a color.

![](images/en/snake-screen.png)

**The dice.** There is no dice block. So the food takes **Flicker**, a light that flickers, multiplies it by a large number and keeps what comes after the decimal point.

The blueprint itself says all this, section by section, in its notes. Open it and scroll down.

## Does it hold up?

Before it was published, robots played 100 games in the real engine: 9,120 steps, compared one by one, LED by LED, with a Snake written separately. Not one difference, and nine full boards.

## Your turn

Change the colors, the speed, the buttons. Then try something else: a reaction game, a stopwatch, a dogfight score. [Recipes](Recipes.md) is a gentler start, and a `.led` file is easy to share.
