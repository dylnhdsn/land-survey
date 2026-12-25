# The agentic tool: notes

State of 2026-12-25. Open `wireframes/index.html` with a double click; no connection is needed. The place, the people, the documents and all values are invented and typed by hand. The system behind the pages, and what to build first, is in `01-system.md`.

## The pages

| Page | What it is for |
|---|---|
| 1 Talk | Your consent to the talk, asked once; then one sentence, three questions, and a brief that you correct |
| 2 Steps | What the agent will do, before it runs, and what it may never do |
| 3 Door | What leaves the computer and to whom. "No" is the start |
| 4 Take in | Six documents. Every value with its place. One thing not readable, one letter that gives orders |
| 5 Check | The deed does not close. The program names the call that was misread |
| 6 Confirm | What the checks support, what needs your eye, and the records that result |
| 7 Known | What the agent worked from, what it does not know, what waits for you |

## Three questions for the owner

1. **Is this the talk you had in mind?** (page 1) One sentence, three questions, then a brief to correct. Or should it stay an open talk all the way, with the pages only behind it?
2. **May a client's papers go to a model on the internet?** (page 3) The page starts at "no", and you open it for each project. Is that right, or should nothing ever leave the computer? This decides which model we can use.
3. **How much should you have to confirm?** (page 6) Now you look at 4 things, and accept 18 checked numbers with one click. Is that enough care, or should a person look at every number?

**Page 1 shows a later stage.** At stage 1 the talk is in the user's own Claude program, and ours is the tool behind it (`01-system.md`, part 7). There the first consent is asked when the link is switched on; with a talk in our own window it comes before the first sentence.

## What was computed

The numbers of the deed were chosen so that it closes. These results come from commands of our core, run on 2026-12-25 with the invented numbers:

| What | Result | Command |
|---|---|---|
| Deed as first read (188.46 ft) | misses the start by 4.995 ft | `description read`, `figure check` |
| Search for one wrong call | only call 1 explains it, with 183.465 ft; 0.013 ft is left | `figure blunder` |
| Deed with 183.46 ft | misses by 0.014 ft, 1 in 59,958; within rounding (limit 0.026 ft); 48,369 square feet, 1.11 acres | the same |
| Map, with 241.20 ft on the east side | misses by 0.034 ft; more than rounding | `figure check` |
| Bearings of deed and map | turned by 0°12′00″, the same for all five | `basis compare` |

Invented, not computed: that a program reads "3" as "8" here, the smudged number, the letter, and all answers of the agent. No model has read anything for these pages.

## Changing a page

Each box is one `<section>`, as in the wireframes of the boundary job; the style file is a copy of theirs. A folded table is the plain element `<details>`. There is no script. "Core has it" means that a command on the main branch does it today, not that a screen exists.
