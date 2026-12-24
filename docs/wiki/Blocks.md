# All blocks

**English** · [Français](Tous-les-blocs.md)

The 54 blocks, by family. Each page shows the block, what it is for, how it works, and all its sockets.

### [Events](Blocks-Events.md)

Where scripts start. They send **actions** (white wires) when something happens. The *Fire* button on each one lets you start it by hand.

| Block | What it does |
|---|---|
| [Game event](Blocks-Events.md#game-event) | Fires once, the moment the game reports the event. |
| [State change](Blocks-Events.md#state-change) | Fires when a game state begins, then when it ends. |
| [Condition flips](Blocks-Events.md#condition-flips) | Fires the moment the condition becomes true, or false again. |
| [Every…](Blocks-Events.md#every) | Fires at regular intervals while “Active” is true. |
| [On start](Blocks-Events.md#on-start) | Fires once, when the blueprint starts running. |

### [Joystick](Blocks-Joystick.md)

What your hands do: buttons, stick, sliders, hat, rotary selector. Starled only listens, the game still receives everything.

| Block | What it does |
|---|---|
| [Joystick button](Blocks-Joystick.md#joystick-button) | Click Learn, then press the button you want. The tool watches it, it never presses it for you. |
| [Joystick axis](Blocks-Joystick.md#joystick-axis) | Stick, twist, slider… Click Learn, then move it. “Position” goes from 0 to 1, “From center” from −1 to 1. |
| [Hat switch](Blocks-Joystick.md#hat-switch) | The right hat on the grip (40): one action per direction, and a condition while it is held. The left one (30) sends buttons: use “Joystick button”. |
| [Rotary selector](Blocks-Joystick.md#rotary-selector) | The selector on the base (buttons 20 to 23). Gives its position, from 1 to 4, even if it has not moved since startup. |

### [Game](Blocks-Game.md)

What the game says right now. Select one while testing to force its value.

| Block | What it does |
|---|---|
| [Game state](Blocks-Game.md#game-state) | True as long as the state lasts. |
| [Effect playing](Blocks-Game.md#effect-playing) | True while an effect or another blueprint is playing. “Delay” keeps it true for a few seconds after the end. |
| [Game value](Blocks-Game.md#game-value) | From 0 to 1: 1 = full. “Known” is false if the ship does not provide this value. |
| [Measurement](Blocks-Game.md#measurement) | Heartbeats per second, or estimated shots per second for the weapon. |
| [Manufacturer](Blocks-Game.md#manufacturer) | True if the ship comes from this manufacturer. |
| [Ship name](Blocks-Game.md#ship-name) | True if the ship name contains this text, for example “gladius”. |

### [Logic](Blocks-Logic.md)

To combine conditions and choose between two values.

| Block | What it does |
|---|---|
| [And](Blocks-Logic.md#and) | True if everything is true. |
| [Or](Blocks-Logic.md#or) | True if at least one is true. |
| [Not](Blocks-Logic.md#not) | Inverts the condition. |
| [Compare](Blocks-Logic.md#compare) | Compares two numbers. |
| [Choose a number](Blocks-Logic.md#choose-a-number) | Gives A if the condition is true, otherwise B. |
| [Choose a color](Blocks-Logic.md#choose-a-color) | Gives A if the condition is true, otherwise B. |

### [Flow](Blocks-Flow.md)

To guide actions: choose, wait, repeat, count.

| Block | What it does |
|---|---|
| [If… else](Blocks-Flow.md#if-else) | Sends the action one way or the other depending on the condition. |
| [Sequence](Blocks-Flow.md#sequence) | Fires the outputs in order, at the same instant. |
| [Wait](Blocks-Flow.md#wait) | Lets time pass before continuing. An action received while waiting is ignored. |
| [Repeat](Blocks-Flow.md#repeat) | Fires “Each time” several times, then “Done”. |
| [Toggle](Blocks-Flow.md#toggle) | Once A, once B. “On A” remembers the position. |
| [No more often than](Blocks-Flow.md#no-more-often-than) | Lets one action through, then blocks the next ones for the given time. |
| [Random](Blocks-Flow.md#random) | Goes out through A or B, by chance. |
| [Set a variable](Blocks-Flow.md#set-a-variable) | Keeps a number in memory under a name. |
| [Add to a variable](Blocks-Flow.md#add-to-a-variable) | Adds (or subtracts, if negative), then stays between the two limits. |

### [Lists](Blocks-Lists.md)

To choose among several values, or remember a series of them. A place is counted from 1.

| Block | What it does |
|---|---|
| [Step through a list](Blocks-Lists.md#step-through-a-list) | For a wheel that sends one press per notch: remembers where you are, from 1 to the number of places. |
| [Route](Blocks-Lists.md#route) | Sends the action to the output with this number. |
| [Number from a list](Blocks-Lists.md#number-from-a-list) | Gives the number stored at this place. |
| [Color from a list](Blocks-Lists.md#color-from-a-list) | Gives the color stored at this place. |
| [Add to a list](Blocks-Lists.md#add-to-a-list) | Stores a number in a list that grows, up to 200 numbers. |
| [Remove from a list](Blocks-Lists.md#remove-from-a-list) | Takes a number out of the list, or empties it. “Removed” keeps the last number taken out. |
| [Read a list](Blocks-Lists.md#read-a-list) | The number at this place, how many there are, and whether the list contains the number you look for. |

### [Numbers](Blocks-Numbers.md)

To transform values before sending them to a color or a speed.

| Block | What it does |
|---|---|
| [Variable](Blocks-Numbers.md#variable) | A number kept in memory. Set it with the slider, or plug a wire into “Value” to make it follow a result. |
| [Math](Blocks-Numbers.md#math) | Operation between two numbers. |
| [Function](Blocks-Numbers.md#function) | Transforms a number. |
| [Change scale](Blocks-Numbers.md#change-scale) | Maps a number from one range to another, without going outside it. |
| [Smooth](Blocks-Numbers.md#smooth) | Follows the number with a delay instead of jumping. |

### [Time](Blocks-Time.md)

What moves by itself: this is where animation comes from.

| Block | What it does |
|---|---|
| [Wave](Blocks-Time.md#wave) | Goes back and forth between 0 and 1. The offset makes the wave run along the LEDs. |
| [Flicker](Blocks-Time.md#flicker) | Random number between 0 and 1 that changes smoothly. Different on each LED if “Per LED” is checked. |
| [Stopwatch](Blocks-Time.md#stopwatch) | Seconds elapsed since the condition became true, otherwise 0. |

### [Colors](Blocks-Colors.md)

To make a color. Everything here goes to the yellow input of an LED block.

| Block | What it does |
|---|---|
| [Color](Blocks-Colors.md#color) | Fixed color, or the ship manufacturer's. |
| [Mix](Blocks-Colors.md#mix) | 0 gives A, 1 gives B, a mix in between. |
| [Rainbow](Blocks-Colors.md#rainbow) | Makes a color. The hue goes around the colors from 0 to 1. |
| [Intensity](Blocks-Colors.md#intensity) | Darkens a color: 1 = as is, 0 = off. |

### [LED](Blocks-LEDs.md)

Where scripts end: what the joysticks actually show.

| Block | What it does |
|---|---|
| [LED position](Blocks-LEDs.md#led-position) | Where the LED being computed is: the effect can change from one LED to the next. |
| [Light up](Blocks-LEDs.md#light-up) | Colors the LEDs while “Active” is true. Everything feeding it is computed LED by LED. |
| [Animate](Blocks-LEDs.md#animate) | Plays an animation while “Active” is true. |
| [Play once](Blocks-LEDs.md#play-once) | Plays an animation for the given duration, then “Done”. |

### [Misc](Blocks-Misc.md)

The rest.

| Block | What it does |
|---|---|
| [Note](Blocks-Misc.md#note) | A reminder for yourself. Has no effect. |


**Reading the tables.** *Without a wire* is the value used when nothing is connected; you can change it directly on the block. Kinds are explained in [Wires and controls](Wires-and-controls.md).
