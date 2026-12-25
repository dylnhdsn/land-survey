# Wireframes: notes

State of 2026-12-25. Open `index.html` with a double click; no connection is needed. All values are invented and typed by hand; they are not results of the program. No surveyor has been asked yet.

## The screens

| Screen | What it is for |
|---|---|
| Start | Leads into the job and explains the tags |
| 1 Plan | Say which corners to find, from which records and control, and how good the result must be |
| 2 Bring in | Take in field files and records unchanged. What is unclear is asked, never guessed |
| 3 Check | Show what does not agree and where to look. Correct a value with a reason; the old one stays |
| 4 Adjust | Show the corners, how well they are known, and the trail back to the reading. A bad fit is never forced |
| 5 Boundary | Lay out the evidence and the possible places of the missing corner. The surveyor decides and gives a reason |
| 6 Draw | Make the map from the job. Every label can be edited and shows its source; rules are checked beside it |
| 7 Hand over | Last checks, the surveyor's signature, and one package of plain files |

The line with frame, epoch, heights and units stands on every page.

## Three questions for the owner

1. **Is this the right way through a job?** Seven steps in this order, or should some be one screen, for example Check and Adjust?
2. **What should the first screen that we build be?** We would take Check: most of it is in the core already, and surveyors could use it beside the drawing program they have.
3. **How much should the program say at the missing corner (screen 5)?** Now it shows the possible places side by side and recommends none. Is that right, or should it say which one the rules favour?

## Changing a page

- Each box is one `<section>`. Move it, copy it or delete it.
- Width: `w4` is a third, `w6` a half, `w8` two thirds, none is the full width.
- Tag: `<span class="has">core has it</span>` or `<span class="not">not in the core yet</span>`.
- The accent colour is one line at the top of `style.css`.

"Core has it" means that commands for it exist, or are finished and about to land (the boundary side: parcels, questions, decisions, rule check). It does not mean that a screen exists. Adjusting works as a command today, but keeping its runs in the job, and saying what is out of date after a correction, is not checked yet.
