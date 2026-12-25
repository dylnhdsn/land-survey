# Control design: notes

State of 2026-12-25. Open `wireframes/index.html` with a double click; no connection is needed. The job, the marks and all values are invented and typed by hand. They are not results of the program. The system behind the pages is in `01-system.md`.

## The pages

| Page | What it is for |
|---|---|
| 1 Ask | One sentence starts it. The steps are shown before they run |
| 2 Known | Marks, stations and sky, with the day each was last seen, and what is not known |
| 3 Plan | The proposal and its answer. The tables are behind "Show the numbers" |
| 4 Compare | A cheaper plan that is fine enough and still **not passed**; changes, costs, spares |
| 5 Approve | The surveyor decides. An agent is refused |
| 6 Papers | Schedule, sheet for the crew, data to fetch |
| 7 Result | The plan beside what was measured. One mark fails, and the page says why |

## Three questions for the owner

1. **Is this simple enough?** One sentence, then a proposal, then one decision (pages 1, 3 and 5). Should the program go from the sentence straight to page 3, and show page 2 only when something is in doubt?
2. **Is "passed on a condition" the right answer on page 3?** The proposed plan is good only if the crew measures every antenna height twice. The other way is a third day of work, which needs no condition (page 4). Which one should the program propose first?
3. **May the first version ask the surveyor to type in the known marks and the sky?** Then it can come sooner. Finding marks by itself and looking at the terrain would follow later.

## Where the numbers come from

They were worked out beside the program with the method of example 2 in the research document. The same calculation gives that example's own numbers again, within 0.1 mm. The "measured" values of page 7 are made with random errors of the planned size. No outside program has checked any of it.

Limits of agencies are our reading, not reviewed by a surveyor. The limit for "well checked" is our own proposal; no agency gives one.

## Changing a page

Each box is one `<section>`, as in the wireframes of the boundary job; the style file is a copy of theirs. A folded table is the plain element `<details>`. There is no script.
