# Reading a publisher's offer

Articles by lawyers, publishers and developers, from 2020 to 2026. Opinions with experience, and not law. Take the contract to a lawyer.

## What is common

An analysis of more than one hundred contracts by Voyer Law, quoted in articles of 2026, found on average, for the developer:

| Deal | Developer's share |
|---|---|
| With money in advance | About 58%, median of 50% |
| Without it | About 68%, median of 70% |

In 94% of the deals with an advance, the publisher recovers it from the sales, and in almost half the developer only receives after everything is recovered. 63% of them include rights over the sequel, and 15% have no end. Contracts from 2017 to 2025.

**Ask one thing before all:** if the game does not sell, do you have to give the advance back? In general not, but it has to be written.

## Calculate before liking it

Three sales results (bad, average, good), and for each: how much the store takes, how much the publisher recovers and from what, when the first money reaches you, and how much you would have alone. `scripts/cost.py` does it:

```bash
uv run scripts/cost.py --hours 800 --rate 40 --expenses 6000 --price 30 --share 42 --advance 20000 --recoup 60
```

**`--share` is the publisher's part**, and the table above shows **yours**: 58% for you is `--share 42`. `--recoup` is how much of the sales they keep until the advance is recovered.

## Look for each one

| Clause | Good | Be careful |
|---|---|---|
| **Property** | Yours. They have permission, by time and platform | Transfer of the game, the name or the characters |
| **Recovery** | Only what was agreed, with a ceiling, and you receive a part from the first sale | 100% to them until everything is paid; marketing and "expenses" without a ceiling; more than what was spent |
| **Net revenue** | Defined line by line | "After costs" |
| **Duration** | Years, with an end | Forever, or renewing itself |
| **Next games** | Free. At most, the right to talk first | Obligation or option over the sequel |
| **What they do** | List with minimums: money for promotion, people, dates | "Reasonable efforts" |
| **If they stop** | The game comes back to you | Nothing written |
| **Reports** | Quarterly, with the store's numbers, and the right to check | "On request" |
| **Milestones** | What counts as delivered, and a deadline for them to answer | They approve when they want |
| **Exit** | For both | Only for them |

## Before signing

- Talk to **3 developers** they published, including one whose game sold little.
- Who answers you on a normal Tuesday?
- Refusing and counter-proposing is normal. Anger at a question is an answer.
