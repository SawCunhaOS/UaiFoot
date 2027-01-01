---
name: game-business
description: "Handles the money and paper side of making a game, with what it costs"
# full-description: Handles the money and paper side of making a game, with what it costs, how many copies pay for it, contracts with artists and partners, publishers, company and taxes in Brazil, registration of the name and the code, and age rating. Use when the user asks how much the game costs, whether it pays for itself, about hiring or splitting revenue, a contract, a publisher offer, opening a company, MEI, CNAE, tax, INPI, trademark, copyright of the game, or age rating. Not for how to charge players (gd-economy), promotion and public funding (game-marketing) or cutting scope (gd-scope).
---

# The business of the game

**Single goal:** decide with numbers and with things in writing, before money or friendship is lost.

**Team:** `game-researcher` for values and rules of the day. Decisions, signatures and payments belong to the **user**. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

**This is not legal, tax or investment advice.** The skill prepares the numbers and the questions; an accountant and a lawyer answer them. Never ask for documents, bank data or passwords in the conversation.

## 1. What it costs, and how many copies pay for it

```bash
uv run scripts/cost.py --hours 800 --rate 40 --expenses 6000 --price 30
```

- **Your hours count.** Put a value on them, even if nobody pays: it is what you give up. The script shows both ways, with and without them.
- Expenses commonly forgotten: store fees, devices for testing, fonts and sounds, translation, trailer, trips to events, accountant, engine above the limit.
- The price that counts is the **average**, after discounts, regional prices, sales tax, returns, the store's share and your tax. The script shows each step.
- **United States:** Brazil has no tax treaty with them, so the store withholds 30%, but only of what was sold **there**. `--withholding 9` if 30% of the sales are American.
- **Engine:** Unity asks for the Pro plan above US$ 200 thousand of revenue or funding in 12 months. Unreal charges 5% of what exceeds US$ 1 million per game, with a form before releasing. Confirm in each contract.
- Compare the number with 5 similar games of the same size (`gd-validate-idea`). If it depends on being an exception, change the scope and not the hope.
- Measure the hours of one finished level and redo the calculation: `gd-scope`.

Set a **limit of loss**, in money and in months, on the first day. Write it in `business.md`, below.

## 2. With other people

**In writing, before the first file**, even among friends. A page is enough to start, and a lawyer reviews it if there is money:

1. Who does what, by when, and how many rounds of correction.
2. How much, when, and what happens if the game stops.
3. **Whose the work is:** in writing, naming **each use** (game, sequel, trailer, soundtrack, products), all countries, the term and the price. What is not named is read as not given: `references/brazil.md`, "Whose the work is".
4. If it is a share: a share **of what** (after store and tax? after expenses?), until when, and who sees the reports.
5. What happens when someone leaves in the middle.
6. Credit, portfolio, secrecy, AI and materials from others.

**You have a job?** The code you make with the company's computer, time or material, or on a subject of your contract, may belong to it. Read the contract before the first commit.

**Revenue share does not replace payment** for whoever has bills. Say the honest chance of there being no money.

## 3. Publisher

- **What for?** Money, consoles, promotion, testing? If only one is missing, hire that.
- What to show: 1 page, a video of 1 minute, a **build that is good to play**, budget, date, team, what you ask for.
- Read `references/publisher.md` before answering an offer. Compare with going alone, with the script.
- **Whoever charges the developer to publish is not a publisher.** Neither is the one who hurries the signature.

## 4. Company and tax, in Brazil

`references/brazil.md`: person or company, codes, export of services, what to ask the accountant. About MEI: in practice, no, because the list of occupations has none for games or software. Confirm with the accountant.

## 5. Name and code

- **Name:** search the stores and INPI's trademark base before the page goes up (`gd-naming`). A trademark is asked for by class. It takes time: ask early if the name is worth something.
- **Code, art, music and text** are protected since they are created. Registering the program at INPI is optional and proves author and date. Values: `references/brazil.md`. The git history helps too.
- A game rule in itself is not protected; the way it was drawn and written is. The same holds for what you take from others.

## 6. Age rating

- **Stores with IARC** (Google Play, Microsoft, Nintendo, PlayStation and Epic): questionnaire in the registration, free, and the Brazilian rating comes with it.
- **Steam:** its own questionnaire, which generates the ratings of several regions. Look whether the Brazilian one appeared **before** the launch.
- **App Store:** its own questionnaire, in App Store Connect.
- Only digital, self-rated through IARC or an authorized means: no request to the Ministry beforehand. It may review and change it. On physical media it is another path.
- **Answer truthfully:** violence, drugs, language, fear, chance, purchases, conversation among players. **Paid loot boxes raise the rating to 18** in Brazil, and are forbidden in any game that minors are likely to play.
- Decide the target rating in the concept, and check each scene and image against it.

## Output: `docs/design/business.md`

```markdown
Limit of loss: money, months / Copies to pay expenses: / to pay the hours too:
People: | Who | Does | Receives | Contract, date |
Company: / Name searched on: / Target rating:
Questions for the accountant and the lawyer:
```

The limit of loss is written here and, in `docs/decisions.md`, only the sentence "there is a limit, reviewed on DATE".

**Do not put salaries, contracts or personal data in a public repository.** If it is public, keep this file outside it, and only the numbers of the game in `docs/`.

## Check

- [ ] The calculation has the average price, and not the one on the page
- [ ] Everything in the game made by others has written permission
- [ ] The limit of loss exists, with a date to look at it

## Pitfalls

- **Leaving the job** because of wishlists. They are not money.
- **50% each** without saying what happens if one works for three months and the other for three years.
- **Contract copied from the internet**, from another country.

## Next

`gd-scope`, `game-marketing`, `store-steam`.
