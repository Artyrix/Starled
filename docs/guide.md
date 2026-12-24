<!-- docs/faire-guide.mjs -->
# Starled: Guide

[Français](guide.fr.md) · **English** · [Deutsch](guide.de.md) · [Español](guide.es.md)

## Discover Starled

Starled reads what Star Citizen reports about your ship and picks the color of the 20 LEDs on each joystick. It never presses anything for you, and nothing leaves your PC.

- **Effects**: A simple rule: when this happens, play that animation on those LEDs. About 70 are ready to use.
- **Blueprints**: Your own logic, with blocks joined by wires. For everything a simple effect cannot do.
- **Animations**: Your animations, painted step by step, LED by LED.
- **Manufacturers**: The colors of each ship brand. They change by themselves when you switch ships.
- **Test**: A fake ship to try everything without starting the game.
- **Joysticks**: The state of your joysticks, factory lighting, and the single joystick.
- **Settings**: The link with the game, watched buttons, brightness, language and the log.

Every change applies at once to your real joysticks and saves itself. “Undo” goes back.

## Your first effect

![](captures/guide-effect-en.jpg)

The goal: a red flash on the ring when your hull is hit. It takes two minutes.

1. Open “Effects”, then click “New effect” below the list. Give it a name.
2. “When”: choose “Hull hit”. An event happens once, a state lasts as long as it is true.
3. “Animation”: choose “Flash”.
4. “LED”: double-click “Ring” to keep only that one. A single click adds or removes a group, and the eight buttons can be picked one by one.
5. “Colors”: pick a fixed red. A manufacturer color would follow your ship instead.
6. Click “Test continuously” and move “Speed” and “Duration”: your joysticks follow at once.
7. “Priority”: if two effects want the same LED, the highest one wins.

Want more? “Customize” turns the animation into steps you can repaint.

## Your first blueprint

![](captures/guide-blueprint-en.jpg)

The goal: when you fire, the thumb LED of the right joystick pulses from beige to orange.

1. In “Blueprints”, open “My blueprints ▾”, then “New blueprint…” and “Empty”.
2. Right-click the canvas: add “Game state” and choose “Weapons firing”. It is true as long as you fire.
3. Add “Light up”. In “LED”, double-click “Top (thumb)”. In “Stick”, choose “Right”.
4. Drag a wire from the red socket of “Game state” to “Active”. The thumb already lights up when you fire.
5. Add “Mix”, with beige in A and orange in B. Connect it to the “Color” input of “Light up”.
6. Add “Wave”, shape “Rises then drops”, “Times per second” at 10. Connect it to “Amount”: the color pulses ten times per second.
7. Click “Test continuously” to see it without playing. In game, first teach Starled your trigger: “Settings”, line “Fire”.
8. To finish, add “Variable”, from 1 to 15, and plug it into “Times per second”: its slider sets the speed.

## Conditions: if, then, else

A condition limits what happens: I press this button while an alert is playing, so do something else. There are two ways to do it.

1. In an effect, on the “Only if” line, click “+ Condition”.
2. Pick a held button, an effect that is playing, or a game state. Up to four conditions, and all of them must be true.
3. Click a condition to ask for the opposite: it turns red and starts with Not.
4. To react to a button alone, set “When” to “Always” and add the button as a condition.

With an event, conditions count at the moment it happens. With a state, they count all the time.

For an else, use a blueprint: “Joystick button” starts the action, “Effect playing” gives the condition, and “If… else” picks what comes next.

## Wires and controls

A blueprint reads from left to right: what happens, what you make of it, then the LEDs. A socket only connects to a socket of the same kind.

- **Action**: White. A pulse at one precise moment: do it now.
- **Yes or no**: Red. True or false, at every moment.
- **A number**: Green. Often from 0 to 1: 0 = empty or off, 1 = full.
- **A color**: Yellow. Fixed, or the one of your ship's manufacturer.

Red and green work together: true is 1, false is 0, and a number above 0.5 counts as true. An input without a wire keeps the value written in the block.

- **Connect**: Drag from one socket to another. Let go over empty space: Starled offers the blocks that fit.
- **Cut a wire**: Alt + click on the wire.
- **Move around**: Hold the right button, or space. Wheel to zoom, F to see everything.
- **Copy blocks**: Draw a box around them, then Ctrl+C and Ctrl+V, or Ctrl+D to duplicate.
- **Enlarge the joysticks**: Drag the left edge of their panel. Double-click it to go back to the original size.

## All blocks

**Events**: Game event, State change, Condition flips, Joystick button, Every…, On start

### Game event

Fires once, the moment the game reports the event.

*Example: A white flash on every shield hit.*

- **Inputs**: –
- **Outputs**: Action

### State change

Fires when a game state begins, then when it ends.

*Example: One animation when boost starts, another when it stops.*

- **Inputs**: –
- **Outputs**: Begins (action), Ends (action)

### Condition flips

Fires the moment the condition becomes true, or false again.

*Example: Warn just once when the hull drops below 30%.*

- **Inputs**: Condition (yes or no)
- **Outputs**: Becomes true (action), Becomes false (action)

### Joystick button

Click Learn, then press the button you want. The tool watches it, it never presses it for you.

*Example: Change the cockpit mood with a spare joystick button.*

- **Inputs**: –
- **Outputs**: Pressed (action), Released (action), Held (yes or no)

### Every…

Fires at regular intervals while “Active” is true.

*Example: A flash every two seconds while a missile is incoming.*

- **Inputs**: Active (yes or no), Seconds (a number)
- **Outputs**: Action

### On start

Fires once, when the blueprint starts running.

*Example: Give a counter its starting value.*

- **Inputs**: –
- **Outputs**: Action

**Game**: Game state, Effect playing, Game value, Measurement, Manufacturer, Ship name

### Game state

True as long as the state lasts.

*Example: Light the ring while you are at the controls.*

- **Inputs**: –
- **Outputs**: Yes or no

### Effect playing

True while an effect or another blueprint is playing. “Delay” keeps it true for a few seconds after the end.

*Example: A button that plays an explosion during a missile alert, and a plain flash otherwise.*

- **Inputs**: Delay (a number)
- **Outputs**: Begins (action), Ends (action), Yes or no

### Game value

From 0 to 1: 1 = full. “Known” is false if the ship does not provide this value.

*Example: Turn the ring red as the shield drops.*

- **Inputs**: –
- **Outputs**: A number, Known (yes or no)

### Measurement

Heartbeats per second, or estimated shots per second for the weapon.

*Example: Make an LED beat with your character's heart.*

- **Inputs**: –
- **Outputs**: A number

### Manufacturer

True if the ship comes from this manufacturer.

*Example: An effect just for Drake ships.*

- **Inputs**: –
- **Outputs**: Yes or no

### Ship name

True if the ship name contains this text, for example “gladius”.

*Example: An effect that only plays in your Gladius.*

- **Inputs**: –
- **Outputs**: Yes or no

**Logic**: And, Or, Not, Compare, Choose a number, Choose a color

### And

True if everything is true.

*Example: Alert only if you are flying and the shield is low.*

- **Inputs**: A (yes or no), B (yes or no), C (yes or no)
- **Outputs**: Yes or no

### Or

True if at least one is true.

*Example: The same red for a missile or a critical hull.*

- **Inputs**: A (yes or no), B (yes or no), C (yes or no)
- **Outputs**: Yes or no

### Not

Inverts the condition.

*Example: Switch an effect off during quantum travel.*

- **Inputs**: Yes or no
- **Outputs**: Yes or no

### Compare

Compares two numbers.

*Example: Know whether the shield is below 0.3.*

- **Inputs**: A (a number), B (a number)
- **Outputs**: Yes or no

### Choose a number

Gives A if the condition is true, otherwise B.

*Example: A fast wave in combat, a slow one the rest of the time.*

- **Inputs**: Condition (yes or no), If true (a number), Otherwise (a number)
- **Outputs**: A number

### Choose a color

Gives A if the condition is true, otherwise B.

*Example: Red if a missile is incoming, otherwise the ship's color.*

- **Inputs**: Condition (yes or no), If true (a color), Otherwise (a color)
- **Outputs**: A color

**Flow**: If… else, Sequence, Wait, Repeat, Toggle, No more often than, Random, Set a variable, Add to a variable

### If… else

Sends the action one way or the other depending on the condition.

*Example: On a hit: orange flash if the shield holds, red otherwise.*

- **Inputs**: Action, Condition (yes or no)
- **Outputs**: True (action), False (action)

### Sequence

Fires the outputs in order, at the same instant.

*Example: One event that plays a flash and adds 1 to a counter.*

- **Inputs**: Action
- **Outputs**: 1 (action), 2 (action), 3 (action), 4 (action)

### Wait

Lets time pass before continuing. An action received while waiting is ignored.

*Example: Light the ring half a second after the logo.*

- **Inputs**: Action, Seconds (a number)
- **Outputs**: Action

### Repeat

Fires “Each time” several times, then “Done”.

*Example: Three flashes in a row when a missile is fired at you.*

- **Inputs**: Action, Times (a number), Seconds between (a number)
- **Outputs**: Each time (action), Done (action), Number (count) (a number)

### Toggle

Once A, once B. “On A” remembers the position.

*Example: The same button turns a mood on, then off.*

- **Inputs**: Action
- **Outputs**: A (action), B (action), On A (yes or no)

### No more often than

Lets one action through, then blocks the next ones for the given time.

*Example: Keep ten hits per second from starting ten animations.*

- **Inputs**: Action, Seconds (a number)
- **Outputs**: Action

### Random

Goes out through A or B, by chance.

*Example: Mix two different flashes in no predictable order.*

- **Inputs**: Action, Chance of A (a number)
- **Outputs**: A (action), B (action)

### Set a variable

Keeps a number in memory under a name.

*Example: Reset a hit counter to zero at takeoff.*

- **Inputs**: Action, Value (a number)
- **Outputs**: Action

### Add to a variable

Adds (or subtracts, if negative), then stays between the two limits.

*Example: Count the hits you take, up to 5.*

- **Inputs**: Action, Add (a number), Minimum (a number), Maximum (a number)
- **Outputs**: Action

**Numbers**: Variable, Math, Function, Change scale, Smooth

### Variable

A number kept in memory. Set it with the slider, or plug a wire into “Value” to make it follow a result.

*Example: A slider that sets the speed of a wave, or the hit counter shown on the ring.*

- **Inputs**: Value (a number)
- **Outputs**: A number

### Math

Operation between two numbers.

*Example: Multiply two waves for an uneven beat.*

- **Inputs**: A (a number), B (a number)
- **Outputs**: A number

### Function

Transforms a number.

*Example: With 1 − x, an LED lights up as a gauge empties.*

- **Inputs**: A number
- **Outputs**: A number

### Change scale

Maps a number from one range to another, without going outside it.

*Example: Turn a shield from 0 to 1 into a speed from 5 to 0.4.*

- **Inputs**: Number (a number), From (a number), to (a number), Into (a number), to (a number)
- **Outputs**: A number

### Smooth

Follows the number with a delay instead of jumping.

*Example: A gauge that glides instead of jumping on every hit.*

- **Inputs**: Number (a number), Seconds (a number)
- **Outputs**: A number

**Time**: Wave, Flicker, Stopwatch

### Wave

Goes back and forth between 0 and 1. The offset makes the wave run along the LEDs.

*Example: Make an LED breathe, or send a light around the ring.*

- **Inputs**: Times per second (a number), Offset (a number)
- **Outputs**: A number

### Flicker

Random number between 0 and 1 that changes smoothly. Different on each LED if “Per LED” is checked.

*Example: A campfire, or a damaged neon light when the hull is low.*

- **Inputs**: Times per second (a number)
- **Outputs**: A number

### Stopwatch

Seconds elapsed since the condition became true, otherwise 0.

*Example: A light that slowly builds up while you fire.*

- **Inputs**: Condition (yes or no)
- **Outputs**: A number

**Colors**: Color, Mix, Rainbow, Intensity

### Color

Fixed color, or the ship manufacturer's.

*Example: The same color sent to several blocks.*

- **Inputs**: –
- **Outputs**: A color

### Mix

0 gives A, 1 gives B, a mix in between.

*Example: Go from blue to red based on the shield.*

- **Inputs**: A (a color), B (a color), Amount (a number)
- **Outputs**: A color

### Rainbow

Makes a color. The hue goes around the colors from 0 to 1.

*Example: With the LED position, a rainbow on the ring.*

- **Inputs**: Hue (a number), Saturation (a number), Intensity (a number)
- **Outputs**: A color

### Intensity

Darkens a color: 1 = as is, 0 = off.

*Example: Keep the ship's color, but very dim.*

- **Inputs**: Color (a color), Intensity (a number)
- **Outputs**: A color

**LED**: LED position, Light up, Animate, Play once

### LED position

Where the LED being computed is: the effect can change from one LED to the next.

*Example: Connected to a wave's offset, the light spins around the ring.*

- **Inputs**: –
- **Outputs**: Around the ring (a number), Left → right (a number), Front → pilot (a number), Distance to the stick (a number), Right stick (yes or no)

### Light up

Colors the LEDs while “Active” is true. Everything feeding it is computed LED by LED.

*Example: The last block of most blueprints: it puts your color on the chosen LEDs.*

- **Inputs**: Active (yes or no), Color (a color), Opacity (a number)
- **Outputs**: –

### Animate

Plays an animation while “Active” is true.

*Example: A rotation on the ring while quantum charges.*

- **Inputs**: Active (yes or no), Color 1 (a color), Color 2 (a color), Color 3 (a color), Speed (a number), Tracked value (a number), Opacity (a number)
- **Outputs**: –

### Play once

Plays an animation for the given duration, then “Done”.

*Example: A short flash on each hit, then nothing.*

- **Inputs**: Action, Stop (action), Seconds (a number), Color 1 (a color), Color 2 (a color), Color 3 (a color), Speed (a number), Tracked value (a number), Opacity (a number)
- **Outputs**: Done (action), Playing (yes or no)

**Misc**: Note

### Note

A reminder for yourself. Has no effect.

*Example: Explain your setup to those who will open your .led file.*

## The other pages

- **Animations**: Choose a base in “New animation…”, take a color and paint the LEDs. Each step has its own duration; “Fade” blends into the next one.
- **Manufacturers**: Click a brand to see and change its colors. “Automatic, based on the ship” follows the one you fly.
- **Test**: Board, power up, then trigger whatever you like. “Play a full scene” runs it all, from takeoff to explosion.
- **Joysticks**: “Restore factory joysticks” hands the LEDs back to Thrustmaster without losing your settings. “Single joystick” (beta, Linux) keeps your bindings when you change USB ports.
- **Settings**: Paste the game passphrase (Options, Comms, FOIP, VR), then show Starled your trigger and your self-destruct button with “Learn”.

## Share and fix problems

- **Share a blueprint**: “My blueprints ▾”, then “Share”: you get a .led file. To open one, use “Import”, or drop it on the canvas.
- **The LEDs do not follow the game**: Check the status at the top of the window. If it is not connected, copy the game passphrase again into “Settings”.
- **A block does nothing**: Run “Test continuously” and watch the values on the blocks. Select a game block to force its value.
- **An effect stays hidden**: Another one has a higher priority on the same LEDs. Raise its own, or tick “Show only this blueprint” to check.
- **Starled crashed**: It restarts what stopped and tells you what it was. “Copy the report”, in “Settings”, prepares a text to send with your question.
