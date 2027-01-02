---
name: gd-mobile
description: "Designs a game for a phone, with short sessions, one or two thumbs"
# full-description: Designs a game for a phone, with short sessions, one or two thumbs, readable text, controls by touch, interruptions, battery, heat, cheap devices and download size, or adapts a computer game to it. Use when the user mentions a mobile game, Android or iPhone design, touch controls, virtual joystick, portrait or landscape, porting a PC game to mobile, one-handed play, or a game that heats the phone. Not for publishing (store-mobile), measuring performance (code-performance) or building the interface in the engine (partner guides).
---

# Designing for a phone

**Single goal:** good to play standing on a bus, with one thumb and a notification arriving.

**Team:** `game-tester` on **real devices**. The simulator does not show heat, thumb or sunlight. Rules in `../game-maestro/references/team.md`. If you are already a subagent, do the work directly.

## 1. Is it worth it for this game?

- Does the core fit in **3 minutes**, and can it stop at any second?
- Can the hands that cover the screen live with what has to be seen?
- How do people find it, and how does it pay for itself? Paid games are a small part of mobile. If the only plan is a paid game, say so before the port.
- What do 3 similar games in the store do with controls and with money?

A port is a design project: interface, controls, texts and levels are redone. If the game depends on precision or on many small things, the computer first.

## 2. Hands and screen

- **Portrait** for one hand, **landscape** for two. Choose one, and do not ask to turn it in the middle.
- **Touch area:** at least 48 dp on Android and 44 pt on Apple, about 9 mm, with a space between them. The drawing can be smaller than the area.
- Main actions **below**, within reach of the thumb. What is dangerous (sell, give up) far away, and with confirmation.
- **Safe area:** notch, rounded corners and system bar. Test on a tall screen and on a tablet.
- The finger **hides** what it touches: show it above the finger (magnifier, ghost of the tower raised).
- No hover. What the computer shows with the mouse over it needs a touch and a second one to confirm.
- Text at the real size, on the device, in the sun. `gd-accessibility`.

## 3. Controls

| Game | Good way |
|---|---|
| Tap, drag, choose | **Direct**, on the thing itself. The best on touch |
| Tower defense, strategy | Touch chooses, drag moves the map, two fingers zoom, ghost with confirm |
| Walk and act | Joystick that appears where the thumb lands, and 2 buttons at most. Aim help |
| Precision, fight, many buttons | Rethink the game, or require a controller |

Support a Bluetooth controller if the game already has it. Light vibration for what matters, and with an option to turn it off.

## 4. Session

- From the icon to playing: **under 10 seconds**, from the second time on.
- **Save at every moment.** The system closes the game without warning in the background. Coming back, it is paused at the same place.
- Call, alarm, headphone unplugged: pause and silence.
- One goal that fits in the queue at the bakery, and another that asks to come back tomorrow, without punishing whoever did not.
- Notification only with permission asked **after** the player likes the game, and with something true. Few.
- It works without a network, unless the game is about that.

## 5. Device

- Define the **weakest device** promised, and buy or borrow one. It decides everything.
- 30 stable frames beat 60 that fall. Limit the frames in menus: battery and heat.
- Measure **after 20 minutes**: hot, the phone lowers its own speed. `code-performance`.
- Download **under 200 MB**: above it, Google warns whoever is on mobile data. Large content comes afterwards, with a warning, and on wifi by default.

## Output

Fast track: `docs/design/game.md`, "Mobile". Full track: `docs/design/mobile.md`. What: orientation, controls, weakest device, size, session. A drawing of the screen with the thumbs over it.

## Check

- [ ] A person who does not know it plays with one hand, standing, without explanation
- [ ] Interrupted 5 times in one match, it loses nothing
- [ ] 20 minutes on the weakest device: frames and heat noted
- [ ] No important thing under the thumbs or the notch

## Pitfalls

- **Computer screen reduced.**
- **Testing on the developer's expensive phone.**
- **Virtual buttons copied from a controller.**

## Next

`gd-core-loop` if the session changed, `art-ui-2d` or `art-ui-3d`, `store-mobile`.

Sources: touch sizes from Android's accessibility help and the W3C's comparison of guidelines, which quotes Apple. The rest are working rules: seconds, minutes and number of buttons have to be tested.
