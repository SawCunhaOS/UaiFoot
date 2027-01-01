# Google Play and App Store: rules and values

Read on 2026-12-31, on official pages unless it says otherwise. Open the page again before promising a date or a price.

## Money

| | Google Play | App Store |
|---|---|---|
| Account | US$ 25, once (articles) | US$ 99 a year (articles) |
| Share, in Brazil | 15% up to US$ 1 million a year, 30% above (articles). Google announced a new split for the rest of the world in September 2027 | **21%, or 10% in the program for small companies, plus 5% when Apple's purchase processes the payment** |
| Paying outside | See the page on the day | In Brazil since iOS 26.5, another processor or a link to a site, **beside** Apple's purchase. Under 18: behind a parental gate, and no link |

Apple Brazil: https://developer.apple.com/support/app-distribution-in-brazil/ . Google: https://support.google.com/googleplay/android-developer/answer/16954621

## Google Play

- **What becomes public:** a personal account shows legal name, country and e-mail, and the **complete address if the game earns money**. A company needs a D-U-N-S number. https://support.google.com/googleplay/android-developer/answer/13628312
- **Closed test**, for personal accounts created after 13 November 2023: when asking for production, at least 12 people opted in during the last 14 days without interruption. Someone who leaves only matters if fewer than 12 remain. The answer usually takes up to 7 days, and pre-registration is locked until then. https://support.google.com/googleplay/android-developer/answer/14151465
- **Gradual release** exists only for **updates**. The first version goes to everyone in the chosen countries. https://support.google.com/googleplay/android-developer/answer/6346149
- **Android version:** new games and updates aim at API 36 since 31 August 2026 (articles).
- **16 KB pages:** required for whoever aims at Android 15 or later. Old native plugins fail. The bundle explorer in the console shows it. https://android-developers.googleblog.com/2025/05/prepare-play-apps-for-devices-with-16kb-page-size.html
- **Size:** 500 MB in the base, 1.5 GB per asset pack, 4 GB at installation. Above **200 MB** the player on mobile data sees a warning. https://support.google.com/googleplay/android-developer/answer/9859372
- **Account inside the game:** deleting it has to be possible in the game **and** on a web page, declared in the data form. https://support.google.com/googleplay/android-developer/answer/13327111
- **Outside the store:** in Brazil, since 30 September 2026, Android asks for a verified developer also for an APK by link or on itch.io. https://developer.android.com/developer-verification/guides

## App Store

- **To upload:** Xcode 26 with the iOS 26 kit, the new age questionnaire, the **privacy manifest** of the game and of the libraries (UnityFramework is on the list), and trader status to sell in the European Union. https://developer.apple.com/news/upcoming-requirements/
- **Review:** account for the reviewer if there is a login; *restore purchases* button; deletion of the account inside the game; no paying testers; nothing of ads or analytics from others in the Kids category, with few exceptions. https://developer.apple.com/app-store/review/guidelines/
- **Gradual release**, only for updates: 7 days, with fixed steps (1, 2, 5, 10, 20, 50 and 100%), and it can be paused.
- **Removing the record** of a game loses the name and the identifier for good. Taking it off sale does not.

## Minors in Brazil

Law 15.211/2025 (ECA Digital) holds for every game that minors are **likely** to use, even if it says "not for children": no paid loot boxes, protective defaults, no ads by profile, respect for the age the store informs, account of under-16s tied to a guardian. Age signals serve only to adapt the game, and never for ads or statistics. The duties vary with the size of the company, and enforcement grows in 2027. The text is the law's; how it applies to your game is for a lawyer. https://www.planalto.gov.br/ccivil_03/_ato2023-2026/2025/lei/L15211.htm
