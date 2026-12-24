# Everything the game reports

**English** · [Français](Ce-que-le-jeu-annonce.md)

These names appear in **When**, in conditions and in the *Game* blocks.

## Events: they happen once

- Shield hit
- Hull hit
- Decoy launched
- Noise launched
- Switch to SCM
- Switch to NAV
- Switch to stealth
- Seat mode change
- Weapon group change
- Taking the controls
- Leaving the controls
- Ship: power on
- Ship: power off
- Shields back on
- Shields just went off
- Takeoff
- Landing
- Boost: start
- Quantum: calibration ready
- Ship destroyed
- Quantum: departure
- Quantum: arrival
- Respawn
- CrimeStat increased
- Money earned
- Money spent
- Contract objective completed

## States: true for as long as they last

- Always
- Game not connected
- Loading screen
- Pause menu open
- On foot
- In EVA
- Downed (incapacitated)
- Dead
- Armistice zone
- Wanted (CrimeStat)
- Low oxygen
- Out of a ship (idle)
- At the controls
- Ship powered off
- SCM mode
- NAV mode
- Stealth mode
- Mode change in progress
- Seat: combat
- Seat: missiles
- Seat: scanning
- Seat: mining
- Seat: salvage
- Seat: quantum
- Seat: refueling
- Seat: turret
- Weapons firing
- Trigger while mining
- Trigger while salvaging
- Incoming missile
- Impact warning
- Proximity warning
- Shields off
- Hull below 25%
- Self-destruct armed
- Boost
- Boost reserve empty
- Landing gear down
- Landing gear moving
- VTOL deployed
- Ship landed
- Headlights on
- Decoupled mode
- G-Safe off
- Cruise control
- Gimbals locked
- Stall
- Hydrogen below 15%
- Quantum: calibration
- Quantum: travel
- Quantum: cooldown
- A joystick button is pressed
- Custom button 1
- Custom button 2
- Custom button 3
- Custom button 4

## Values: from 0 to 1

- Hull
- Shield (total)
- Front shield
- Rear shield
- Left shield
- Right shield
- Hydrogen
- Quantum fuel
- Boost reserve
- Ship speed
- G-force (out of 10 G)
- Quantum: charge
- Quantum: calibration
- Quantum: distance covered
- Character health
- Oxygen
- Food
- Hydration
- Self-destruct: time elapsed

Some of these are worked out by Starled, because the game does not announce them: weapon fire (from your trigger), self-destruct (from the button you teach it) and the destruction of your ship (from `Game.log`).
