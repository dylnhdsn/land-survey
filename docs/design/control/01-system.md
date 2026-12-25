# Control design: the system

State of 2026-12-25. A design to decide on; nothing of it is built. It rests on the research document `docs/research/09-control-design.md` (R6) and goes with the pages in `wireframes/`.

**The promise:** a surveyor says in one sentence what is needed. The program proposes a plan that meets the rule, or says plainly why none does. The surveyor decides.

**The numbers of the rules are not final.** All limits here and on the pages (NGS 92, Caltrans, the law of California) are our reading, not reviewed by a surveyor. They go into the program as data that a surveyor confirms. Nobody codes them as final.

## 1. The steps

| Step | The program decides | It proposes, a person may change | Only the surveyor |
|---|---|---|---|
| 1 Ask | – | the steps it will run; numbers that follow from the rule | the site and the rule |
| 2 Known | which marks and stations lie near; what is on record about them | a rank for each mark; which one serves as a check | which marks are held |
| 3 Plan | the forecast: how fine, how well checked, the answer | marks, sessions, sigmas with their origin | the final place of a new mark |
| 4 Compare | the answer for each change, and its cost | the cheapest cure for each failure; a spare for each mark | – |
| 5 Approve | refuses an agent; refuses while a question is open | – | the plan, with name and reason; safety; access |
| 6 Papers | the contents of the sheets, the control scheme and the fetch list | the schedule | any statement of accuracy |
| 7 Result | what differs from the plan; the tests | an extra session where something fails | accepting each mark |

The same question always gives the same plan. The search starts from a pattern, adds what helps most for its cost in set-ups and minutes, then drops what is not needed. Each change is told in words.

## 2. The answer

Two questions are asked of every mark and every line, side by side: **how fine** (against the datum, and between all neighbours) and **how well checked** (what mistake could stay hidden, and how far it would move the result).

The first line that fits gives the answer:

| Answer | When |
|---|---|
| **✕ Not passed** | a limit of the rule is not met; **or** an occupation or a sight has nothing that checks it, however fine the forecast is; **or** a mistake could stay hidden that moves a mark by more than the limit, and no step of the crew closes this gap; **or** the condition was not met in the field |
| **? Too near to call** | all is met, but less than 10 % of a limit is left. The forecast is not that good |
| **! Passed on a condition** | all is met, but only if the crew does something named, such as measuring each antenna height twice |
| **✓ Passed** | all is met, checked, and no condition is open |

- The cause is always named: control, geometry, instrument, time, or a missing check.
- The condition stands in the answer itself and on the crew's sheet. While it is open, the plan never shows as plainly passed. After the survey it is met or not met, mark by mark.
- **No agency gives a limit for "well checked".** Ours is a proposal: a hidden mistake may move a mark by no more than the limit of the rule. The 10 % is a proposal too. A surveyor confirms both.

## 3. What the core has today

"Command" means that a person or an agent can use it now. "Library" means that the code exists and no command reaches it.

| Step | Today | Crate |
|---|---|---|
| 1 | Command: `plan add` keeps purpose, points and methods; `instrument add`, `person add`. As data: ALTA/NSPS 2026 (`precision check`) and positional rules of other states (`line precision`). Not NGS 92 or Caltrans | `data`, `jobs`, `adjust` |
| 2 | Command: `data plan` finds the nearest stations in a list; `gnss satellite` gives the place of one satellite. Library: covariance of a mark from its published accuracies | `fetch`, `gnss`, `adjust` |
| 3 | Command: `session plan` counts; `angle precision` gives a sigma for an angle; `network adjust` gives sigmas and redundancy numbers for linear equations. Library: ellipses, hidden mistakes, sessions with joint covariance | `gnss`, `adjust` |
| 4 | Library: add, remove or predict one observation without a new adjustment | `adjust` |
| 5 | Command: `question open`, `decision make`; an agent is refused | `jobs` |
| 6 | Command: `data plan` and `data fetch` for the days of the survey | `fetch` |
| 7 | Command: `plane adjust`, `space adjust` and their tests | `adjust` |

**GNSS sigmas of the core are not used.** They come out too small (unit G3 is open). Until G3 is done, sigmas come from a published time law, from the user's own repeats, or from a guess, and the screen says which. The time law rests on data of 1998 and holds for 4 to 24 hours only. For shorter sessions and RTK the user must give a value.

## 4. What is missing: the build units, in order

Size: **S** = one command over code that exists. **M** = one new module with its own tests. **L** = several modules; split it before the start.

| # | Unit | What it gives | Size | Crate | Needs | First version |
|---|---|---|---|---|---|---|
| **1** | **Forecast without measured values** | From approximate places, planned occupations or sights and their sigmas: the covariance, how fine each mark is, what checks each occupation, what mistake could stay hidden and what it would do. A mistake is a pattern: one wrong antenna height touches a whole occupation. **Done when** both examples of R6 come out, and a second route agrees | M | `adjust`, `cli` | – | **yes** |
| 2 | Covariance between two points | In the answers of the forecast, of `plane adjust` and of `space adjust`. Without it no line between neighbours can be judged | S | `adjust`, `cli` | 1 for the forecast; the other two at once | **yes** |
| 3 | Rules as data | NGS 92 and Caltrans with manual, edition, section and the state "not reviewed"; limits for marks, lines, repeats, spacing, hours | S | `adjust` | a surveyor for the review, not for the start | **yes** |
| 4 | The plan as a record | Sessions, sigmas with origin, rule, forecast, condition, spares. Each uncertainty says: one sigma or 95 %, and against what. Today the plan has one "expected uncertainty" and says neither | M | `data`, `jobs` | 1 to 3 | **yes** |
| 5 | The planner, first part | One pattern (GNSS marks around a site), marks and sky typed by hand; search by adding and dropping; cost in set-ups and minutes; answer with cause and cure; the plan without each station or mark | L | new crate, see 5 | 1 to 3 | **yes** |
| 6 | Papers | Schedule, sheets for the crew with the condition and the open questions, fetch list kept with the plan | M | `jobs` | 4, 5 | **yes** |
| 7 | Marks by area | Marks in a box or a circle from the NGS service, with consent before going online | S | `fetch` | terms of that call checked | no |
| 8 | Reader for data sheets | Position, height and its kind, accuracies, last report, how to reach the mark | M | `formats` | 7 | no |
| 9 | Plan against result | What was done, what is now unchecked, whether the sigmas were right; the user's table of experience | M | `jobs` | 4; stored runs (DL4) | no |
| 10 | The planner, further patterns | Total station: a lot, a loop through a subdivision, a corridor; levelling | L | planner | 5 | no |
| 11 | Sky behind terrain | Horizon from public terrain; satellites and their geometry through a session at each mark | L | `gnss`, `imaging` | a terrain reader; a test of old orbit messages as a forecast | no |
| 12 | Drawing of the control scheme | The figure for a map or a proposal | M | `formats` | 4; the drawing unit | no |

**The first usable version is units 1 to 6.** It plans GNSS control around one site. Marks, their quality and the sky are typed in by the surveyor, who knows them best, and the program does the part that no program we read about does: it proposes the layout and says what is unchecked. Of the seven pages, 1 and 3 to 6 then work; page 2 is typed by hand; page 7 comes with unit 9.

**Unit 1 comes first**, since every later unit asks it. It is useful alone: with units 1 and 2 a surveyor can already test a plan of their own. The screens are not in this list; they belong to the presentation layer.

## 5. Where the planner lives

Proposal: **a crate of its own**, for example `design`. It uses `core`, `adjust`, `geodesy`, `gnss` and `observations`. It stores nothing and fetches nothing: marks, rules and costs come in, a plan goes out. `jobs` reads and writes the project around it, and the screens use `jobs`.

- `adjust` is the wrong place: it should not know about marks, days and people.
- `jobs` is possible, but the search would then be hard to test without a project.

To be decided by whoever builds unit 5; units 1 to 4 do not depend on it.

## 6. What an office cannot know, and how the screen says so

| Unknown | On the screen | Who closes it |
|---|---|---|
| Does the mark still exist, has it moved? | day and words of the last report, never "exists"; a spare beside it | the crew; first line of the sheet |
| Trees and buildings | "not known", or the year of the flight | the crew: what stands above 10°, and where |
| Does the station record on that day? | "last data yesterday"; the plan without that station | the fetch after the survey |
| May we enter, is it safe? | "not asked yet"; blocks the approval | the surveyor |
| Radio noise, reflections, the ionosphere | listed on page 2, in no number | repeats at another time of day |
| Are the sigmas right for this crew? | the origin of each sigma; "partly guesses" | unit 9, after some jobs |
| Driving times and minutes for a set-up | "your own setting, no source" | the user |

Three rules for the words: an unknown is never shown as zero or as good; a forecast is always called a forecast and never goes on a map; the program says what it did not test (on page 1: the ties by way of CORS).

## 7. Open

1. The limits of "well checked" and "too near to call" (part 2): for a surveyor.
2. NGS 92, tables 4.3 to 4.5 and 5.6: a person looks at the page once before unit 3, because cells are shifted in the text of the file.
3. Whether the numbers of the Caltrans manual may be shipped: for counsel. The user can type a rule until then.
4. Elevations (NAVD 88) need bench marks and one more part of the rule. They are not in the first version, and page 1 says "not asked".
5. No surveyor has seen this design.
