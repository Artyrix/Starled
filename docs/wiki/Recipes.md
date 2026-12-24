# Recipes

**English** · [Français](Recettes.md)

These blueprints come with Starled. Open one with **My blueprints** then **New blueprint…**, run **Test continuously**, and change things to see what happens.

## Flash when I fire

![Flash when I fire](images/en/recipe-1.png)

**Game state** is true while you fire and opens **Light up**. **Wave** goes back and forth ten times per second and moves **Mix** between beige and orange. The **Variable** slider sets the speed. **Try:** connect **Measurement** (rate of fire) instead of the variable.

## Button during an alert

![Button during an alert](images/en/recipe-2.png)

The button starts the action. **If… else** asks **Effect playing** whether the missile alert is playing: if so, a blue explosion; if not, a plain flash. **Try:** choose another effect, or one of your blueprints, in **Effect playing**. **First:** teach your button to the first block.

## Weakening shield

![Weakening shield](images/en/recipe-3.png)

The shield value does two jobs at once: it chooses the color, and through **Change scale** it sets the speed of the wave. The emptier the shield, the redder and faster the ring. **Try:** replace the shield with the hull.

## Rotating radar

![Rotating radar](images/en/recipe-4.png)

**LED position** shifts the wave a little for each LED, so the flash runs around the ring instead of lighting it all at once. **Try:** use **Left → right** instead of **Around the ring**.

## Impact counter

![Impact counter](images/en/recipe-5.png)

Every hit adds to a variable, and the LEDs show the count. It is a good example of memory: the action writes the number, the light reads it. **Try:** change **Maximum**.

## Missile: 3 flashes, then beacon

![Missile: 3 flashes, then beacon](images/en/recipe-6.png)

When the alert begins, **Repeat** plays three flashes; the rotating beacon then stays on while the missile is coming. **Try:** more rounds, or a shorter pause.

## Ambience switch

![Ambience switch](images/en/recipe-7.png)

One button, two positions: **Toggle** remembers which one you are in and keeps the mood on. **First:** teach your button.

## Campfire

![Campfire](images/en/recipe-8.png)

**Flicker** gives each LED its own random number, which chooses both its color and its strength. **Try:** blue and white for a cold fire.

## One color per notch

![One color per notch](images/en/recipe-9.png)

The rotary selector gives a number from 1 to 4, and the list turns it into a color. Nothing else is needed. **Try:** replace **Color from a list** with **Number from a list** and drive the speed of an **Wave**.

## Brightness slider

![Brightness slider](images/en/recipe-10.png)

The slider position goes straight to **Opacity**: it dims the light by hand. **First:** click **Learn** on the first block and move the slider. **Try:** connect it to **Amount** on **Mix** to slide from one color to another.

## Color wheel

![Color wheel](images/en/recipe-11.png)

The wheel only sends presses, so **Step through a list** remembers where you are. **Try:** untick **Wrap around**, or change the number of places.

## Sharing yours

**My blueprints** → **Share** gives you a `.led` file. Send it as it is: the other person opens it with **Import**, or drops it on the canvas. It contains only the blocks, nothing about you or your PC.
