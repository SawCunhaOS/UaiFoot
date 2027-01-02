# Research: internal economy

## How it works
The Machinations model describes a game as a flow of resources between few elements, which makes visible the feedback loops that vanish in a spreadsheet:

| Element | Does | Example |
|---|---|---|
| Source | creates | enemy that drops scrap |
| Drain | destroys | repair |
| Converter | swaps | scrap becomes a tower |
| Trade | changes owner | shop |
| Stock | holds | wallet with a cap |

Sources and drains together define a resource's real price, whatever number is written in the shop.

**Dead end**: when A's source depends on B and B's depends on A, and both reach zero, nothing else happens.

**Feedback**: positive leads to a snowball; negative leads to an endless draw. It is normal to use positive for growth and negative to hold the ending.

## How it is applied
1. Table of flows per step.
2. Simulation with 3 player profiles.
3. Balance curve compared with the target curve.
4. Real match data compared with the simulation.

A refund on losing something brakes the snowball: with 50% back, losing a 100-cost tower costs 50 and lets the player react.

## What to expect
- The player says "I wanted both, but could only afford one".
- The balance touches zero sometimes, and never locks.
- The late game still has a use for the resource.

## Sources
- Machinations (Dormans): https://cdn.aaai.org/ojs/12477/12477-52-16005-1-2-20201228.pdf
- Sources, drains and dead ends: https://cs.cornell.edu/courses/cs3152/2013sp/lectures/07-Balance.pdf
