# Research: balancing

## How it works
Ian Schreiber separates **transitive** mechanics (something is better and therefore costs more) from **intransitive** ones (each thing beats one and loses to another). In transitive ones, everything goes into the same currency and benefit should equal cost: that is the cost curve.

The curve's shape decides the pace:

| Shape | Effect |
|---|---|
| Straight line | Cheap and expensive are worth the same per point spent |
| Benefit grows faster than cost | Late game dominates, and saving pays off |
| Benefit grows slower | Early game dominates, and many cheap ones win |

For intransitive matrices, the ideal is rarely every option at the same frequency. If winning with rock is worth double, the equilibrium frequencies change.

## How it is applied
1. List in CSV, anchor, weights.
2. Curve fit and reading of deviations.
3. Simulation or scenario for what the curve does not see: area, slow, range, combination.
4. Playtest and usage data.

Effects the curve does not see, and a way to estimate them:

| Effect | Initial estimate |
|---|---|
| Area damage | damage × average targets hit (count on video) |
| 30% slow | extra time in range = 1 / (1 − 0.30), or 1.43 times the damage of whoever shoots |
| Range | target's time in range = covered stretch / speed |
| Overkill | useful damage = damage − what exceeds the remaining health |

## What to expect
- Options close to the curve and different from each other.
- More than one winning strategy in playtests.
- Smaller changes each round.

## Sources
- Game Balance, Schreiber and Romero: https://www.routledge.com/Game-Balance/Schreiber-Romero/p/book/9781315156422
- Class notes on cost curves: https://bowling-bash.blogspot.com/2011/03/literature-game-balance-ch3-transitive.html
- Cornell course: https://www.cs.cornell.edu/courses/cs3152/2026sp/lectures/lecture6/slides-6.pdf
