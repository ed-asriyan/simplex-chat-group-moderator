---
version: alpha
name: SimpleX Chat Group Moderator
description: How the web editor looks, on every page.
colors:
  primary: "#2457d6"
  bg: "#f4f5f7"
  card: "#ffffff"
  tint: "#f7f8fa"
  hover: "#eff1f4"
  line: "#e3e6eb"
  line-2: "#cfd5dd"
  ink: "#111827"
  ink-2: "#4b5563"
  ink-3: "#5b6474"
  accent: "{colors.primary}"
  accent-ink: "#1c46b0"
  accent-soft: "#eaf0fd"
  when: "#6a3bc9"
  when-soft: "#f2edfc"
  if: "#0c7465"
  if-soft: "#e2f3f0"
  then: "#a95408"
  then-soft: "#fcefe0"
  danger: "#b42318"
  danger-soft: "#fdecea"
  warn: "#7c5100"
  warn-soft: "#fff6db"
  warn-line: "#efd38d"
typography:
  title:
    fontFamily: system-ui
    fontSize: 24px
    fontWeight: 650
  bar-title:
    fontFamily: system-ui
    fontSize: 20px
    fontWeight: 650
    lineHeight: 1.25
  section:
    fontFamily: system-ui
    fontSize: 17px
    fontWeight: 650
    lineHeight: 1.35
  body:
    fontFamily: system-ui
    fontSize: 15px
    fontWeight: 400
    lineHeight: 1.5
  small:
    fontFamily: system-ui
    fontSize: 13px
    fontWeight: 400
    lineHeight: 1.5
  code:
    fontFamily: ui-monospace
    fontSize: 13px
    fontWeight: 400
spacing:
  xs: 4px
  sm: 8px
  md: 12px
  lg: 16px
  xl: 20px
  2xl: 40px
rounded:
  r-sm: 10px
  r: 14px
  dialog: 18px
  full: 999px
motion:
  state-change:
    duration: 120ms
    delay: 0ms
    timingFunction: ease
  surface-enter:
    duration: 220ms
    delay: 0ms
    timingFunction: ease-out
components:
  button-main:
    backgroundColor: "{colors.accent}"
    textColor: "{colors.card}"
    rounded: "{rounded.r-sm}"
    height: 38px
---

# User interface
How the web editor looks: the rules every page of it keeps. The bot's chat has no screen; its texts are in the stories. The colours, `r` and `r-sm` are variables of `src/components/webeditor/editor.css` under the same names. What a page says and does is the stories'; where they say how something looks, they win.

## Overview
The owner of a group comes from a chat, most often on a phone, to change a rule or two and go back. They know their group, not moderation or JSON. So a rule reads as a sentence, *When* this happens, *If* this is so, *Then* do that; the page has one column and one way forward, *Apply changes*; and everything is explained where it stands.

## Colors
Greys, one blue for what can be done, and colours that each mean one thing:

- **accent** — what is pressed or chosen: the main button, a link, a switch that is on, the focus ring. `accent-soft` is the ground of what is chosen, `accent-ink` the text on it.
- **when**, **if**, **then** — the three steps of a rule, the same wherever a rule is told: on its page and in the changes before they are sent. Nothing else is violet or orange; `if-soft` is also the ground of what was added, turned on or went well.
- **warn** — it works, but look at it: actions turned off, a rule not finished, a link near its limit.
- **danger** — it is wrong, or something is lost: an error, *Delete*, a removed rule, a list that lost entries.

- `ink` is for what a person came to read, `ink-2` for a label and a second line, `ink-3` for a hint and a count.
- `bg` is under everything, `card` is what holds the content, `tint` a group within it and a dialog's foot, `hover` what is under the pointer.
- A colour is never the only sign of anything: a word says the same.
- Text has a contrast of 4.5:1 with every surface it is on.
- There is one theme, light.

## Typography
The device's own font: nothing is downloaded, and it looks native. Monospace is for what the bot matches literally and for code: the entries of a list, a condition's settings in short, JSON.

- `title` is a rule's name and *New rule*; `bar-title` is the group's name in the bar; `section` heads a block and a dialog. One size smaller on a phone for the first two.
- `body` is for all that is read and pressed; `small` for labels, hints and second lines.
- A field is 16px on a phone, or iOS zooms the page into it.
- Capitals are for the names of the steps, *WHEN*, *IF*, *THEN*, what joins conditions, *AND*, *OR*, and the small headings that part a dialog's list.
- A hint is at most 68 characters a line.

## Layout
- One column, at most 760px wide, with 16px at its sides, 12px on a phone. Distances are the steps of `spacing`.
- **The bar** is at the top of every page and stays there: on the left where the owner is, the group's name or `‹ Back to rules`; on the right what applies to the whole page. On a phone, 640px and narrower, those actions stand at the bottom edge, under the thumb, the main one as wide as is left.
- **The overview** is a block for each trigger: its heading, *+ Add rule* on the right, and its rules, each one line.
- **A rule's page** is its name, its two switches, and the flow: three steps down one line, each with a dot of its colour and a card.
- **A step's card holds its conditions or its actions**, each a card of its own. Conditions nest further: a group holds its own, moved in along a line, with the word that joins them between. No other card holds a card.
- One field to a line, its hint under it: a description reads as a sentence, not a column.
- Nothing makes the page itself scroll sideways.

## Elevation & Depth
Flat: a card has a thin `line` around it, and a thin line parts the rows in it. Only what lies over the page, a menu, a dialog, a toast, and a rule being dragged, has a shadow.

## Shapes
`r` for a card and a menu, `r-sm` for a button and a field, `dialog` for a dialog, `full` for a tag, a chip, a tab and a switch. A dashed outline is a place where something can be added.

## Motion & Micro-interaction
Only what was just touched moves, once: a switch slides, a fold turns, a toast and a phone's sheet rise. Nothing moves with `prefers-reduced-motion`.

## Voice & Content Strategy
- A button says what it does, a verb and its object: *Add rule*, *Copy the prompt*; *Apply 3 changes* counts them.
- A button that adds starts with +, one that asks an AI with ✨, one that opens a list to choose from ends with ….
- An emoji stands for a thing, the same everywhere: a trigger, a condition's subject, an action. It is always beside its words.
- An error says what is wrong and what to do about it.
- An empty list says what its being empty means: `No rules yet. Nothing is moderated until you add one.`

## Components
All are written for the editor, in plain HTML and CSS, with no kit. What a condition or an action shows is built from `rules-schema.json`, so a new one looks like the others by itself.

- **Buttons.** One filled button in the bar and at most one in a dialog, for its main action; the others are outlined. 38px high, icons 32px; on a phone the bar's buttons and a rule's switch and icons in the list are 44px high, a condition's icons 40px.
- **What can do nothing is hidden**, not disabled: *Undo* with nothing to undo.
- **Icons** are one set of line drawings, in the colour of the text, each alone with an accessible name. ⋯ is a menu of what is done to the thing it stands beside, *Delete* last in it and in `danger`; ⓘ opens what the thing is.
- **A rule in the list** is its grip, its name with what it does under it, its switch and its ⋯. One that is off is pale. A tag beside it says what differs from the usual: *Notify only*, *Silent*, *Off*, *Incomplete*.
- **A condition or an action** is a card with its emoji and title, its fields under it; folded, it shows its settings in one line.
- **A choice of two or three** is a row of segments, all in sight; on a phone they stand under each other, but for *On* and *Off*.
- **A choice that can also be a number** is a drop-down list instead, whatever its length; once the number is chosen, it is typed beside the list.
- **A list of entries** is chips, each with its ✕; a long one has a filter and scrolls in its frame.
- **Dialogs** have a head with the title, a body that scrolls and a foot with the buttons, the main one last. On a phone, one that is worked in is a sheet from the bottom edge; the changes before they are sent stay a dialog in the middle.
- **Alerts** stand above what they are about, in the soft ground of their colour. What was done is said in a toast.
- **Nothing asks to confirm a change**: *Undo* takes it back. The one place to look before going on is *Changes before you send them*.

## Do's and Don'ts
- Do look at a page at 390px and at 1280px, by keyboard, with no rule, one, and a condition nested several levels deep.
- Do take what another page already has before making a new one.
- Don't use a step's colour for anything that is not that step.
- Don't put a second filled button beside the main one.
- Don't leave a word the owner would have to look up without its hint.
