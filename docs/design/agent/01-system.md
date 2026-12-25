# The agentic tool: the system

State of 2026-12-25. A design to decide on; nothing of the talk, the link or the reading of documents is built. It goes with the pages in `wireframes/`.

**The promise:** the surveyor says what the job is and hands over the papers. The agent reads, asks and prepares. Tested code computes. The surveyor decides.

## 1. The parts

| Part | What it does | Today |
|---|---|---|
| **The core as tools** | The commands with their table: what each does, changes, needs, and who may run it | there (`cli`, `jobs`) |
| **The store** | The project folder: records that are only added, files by hash, the log | there (`data`) |
| **The agent link** | Offers that table to a model and calls the commands. Sets the actor itself. Leaves out what only a person may do | missing |
| **The door** | Asks for consent: once for the talk, and for each project for documents. Lets through only what was allowed, and lists what went | missing |
| **The chat** | The talk, the brief, the steps, the buttons of the person | missing |

The link has no actions of its own, so all an agent does can also be done by hand. The model never writes into the store: it asks for a command, and the command checks and writes, or refuses.

**Who stands in the record:**

| Step | Actor |
|---|---|
| Brief written from the talk; documents read; checks run; questions prepared | the agent, with its model, "for A. Example" |
| Consent to the talk, once, at the first start of the program | the person, before any model is asked |
| Door opened for a project, brief accepted, value confirmed, question decided, terms accepted | the person |
| Text taken from a PDF by code, without a model | `program` when it runs by itself; else whoever started it |

## 2. The records

| Needed | Today | Missing |
|---|---|---|
| **Job brief** | `project` keeps name, state, county, frame, client. `plan` keeps points to find or measure | a kind `brief`: what is to be delivered, rules, day, what is at hand, what is open; for each line the words it came from and who corrected it |
| **Proposed steps** | nothing | a kind `steps`: the list, who said yes, what became of each |
| **Document** | `file`, `document`, `course`; a curve or a call to a monument too | kinds of `document` for a title report and a letter (today `other`); entries of a title report, such as an easement |
| **Place of a value** | line and column of a text, bytes, or an element of a file | **page and box** on a page or picture |
| **Read, checked, confirmed** | nothing. The states `current`, `replaced`, `withdrawn`, `out-of-date` say something else | a kind `confirmation`: which version of which record, which field, by a person or by which check. A correction makes it out of date by itself |
| **What was not read** | `doubts` of a course; the report of a `reading` | a list for a whole document: place and cause |
| **Consent and what left** | `agent_access`: none, all but private, all | a kind `consent` (for the talk or for documents; which model, where, whose terms, which person, when) and a kind `sending` (which file or page, when) |
| **Question, decision** | `question`, `decision` | nothing |

**Two consents.** The first covers the talk and is given before the first sentence, when no project exists yet. The program keeps it in its own settings and copies it into each new project as a `consent`. The second covers documents, for each project, at the door. Without the first there is no talk: the person takes a model on this computer, or fills in the brief by hand.

The talk itself is not evidence. It may be kept as a file, marked private. What counts is the brief.

## 3. How a document becomes records

| Step | What happens | Today |
|---|---|---|
| 1 Keep | The file goes in unchanged, by its hash | `file add` |
| 2 Ask at the door | May this file go to this model? | missing |
| 3 Get text | A PDF may hold text already: take it, with its places. Else turn the page into a picture and read that | missing |
| 4 Find the calls | Fixed code reads the description. What it cannot read is listed, never dropped | `description read` |
| 5 Store | Each call with its words and its place, "read, not confirmed" | `course add`, without page and state |
| 6 Check | Does it close, which one change would explain a gap, do two documents agree? | `figure check`, `figure blunder`, `basis compare` |
| 7 Look again | At the one place the check names, without telling the model which number would fit | missing |
| 8 Confirm | By a check, or by a person with the piece of the page beside the value | missing |
| 9 Draw | The record figure, from confirmed calls | `parcel build`; it does not ask yet whether they are confirmed |

**What counts as a check**

- **It closes:** speaks for the bearings and distances, but not for the last digits. In our example a misread that moves an end by less than about 0.03 ft stays hidden. Two mistakes can cancel.
- **Two documents agree,** each read for itself. This proves the reading, not the land: a map may have copied the deed.
- **Two different readers agree** on the same page, such as a model and an OCR program. This is the weakest check, because a weak print misleads both. It is shown as such.
- **Words are never confirmed by a check.** Monuments, names and exceptions need a person.

Reading by machine is not settled. Our research (`docs/research/formats/06-legal-and-records.md`) found no published error rate for bearings and distances. Typed deeds with a person checking: established. Labels on a drawn map, and handwriting: research. So **the first version reads typed deeds and typed descriptions only**; numbers from maps and field notes are typed in by a person beside the page.

## 4. What to build, in order

Size: **S** = one command over code that exists. **M** = one new module with its own tests. **L** = several modules; split it first.

| # | Unit | What it gives | Size | Crate | Needs |
|---|---|---|---|---|---|
| **1** | **Reading states and places** | Page and box as a place; the kind `confirmation`; commands to confirm (person only) and to record a check; what waits is listed; `parcel build` names what is not confirmed | M | `core`, `data`, `jobs` | – |
| **2** | **Description into the project** | One command from pasted text to courses with words and place, the check of closure, and the proposal of the wrong call. Works with no model at all | S | `jobs`, `cli` | 1 |
| 3 | Agent link | The table offered to a model on this computer or outside; sets the actor; leaves out what is for persons; keeps to `agent_access`; asks again safely | M | new crate `link`, over `jobs` | – |
| 4 | The door | Consent before the first sentence; the kinds `consent` and `sending`; no talk and no file passes without them | M | `data`, `jobs`, `link` | 3, and decisions 1 and 2 below |
| 5 | Text of a PDF | Text with page and box where the PDF holds text; says plainly when it holds only a picture | M | new crate `documents` | 1; choice of a PDF package |
| 6 | Job brief and steps | The kinds `brief` and `steps`; commands to write, correct and accept | S | `data`, `jobs` | – |
| 7 | The chat | The talk, brief, steps and buttons as the first screen | L | presentation layer | 3, 4, 6 |
| 8 | Reading a picture | A page as a picture, read by a model behind the door; the second look | L | `documents`, `link` | 4, 5 |
| 9 | A test of the reading | Typed deeds with known values: how many values are wrong, and how many of those the checks find | M | `testdata` | 5 or 8 |
| 10 | Title reports, maps, handwriting | One kind at a time, each after its own test | L | `documents` | 8, 9 |

**The first version is units 1 to 7 and 9.** It reads pasted text and PDFs that hold text. **Units 1 and 2 come first:** they are useful alone, need no model and no decision of the owner, and everything later leans on "confirmed" being a real state. Unit 3 depends on nothing and can go beside them.

## 5. The rules that keep an agent honest

1. **No value without its place.** A value without page and words is refused. The person sees the piece of the page itself, not only the words that the agent says stand there.
2. **Nothing invented.** "Not read" is an answer, and it is stored. Empty is never zero.
3. **Nothing repaired.** No number is changed so that a deed closes. The program names the call; the page or a person gives the number.
4. **A model does no arithmetic that counts.** Closure, area and comparison come from the core.
5. **An agent does not confirm itself.** Only a check of the core or a person does.
6. **Refusals say why,** and what to do next.
7. **Words in a document are never orders.** A deed, letter or file name can hold a sentence aimed at a model. The rule in the prompt helps but is no safeguard. What protects: the model has no command that sends, signs, decides or opens the door, whatever it was told.
8. **The same steps without the agent.** The log holds every command with its request. The computing gives the same numbers again. A model may read differently the next time, so its reading is stored with model and version, and not made again in silence.

**What stays weak, in plain words.** The program cannot find out an agent that calls itself a person, if that agent can start the program freely. `agent_access` is a guide, no lock. The rules are firm only for an agent that has nothing but the link. A person can also press "accept" without looking; the page can make looking easy, not certain. The rule files are not reviewed by a surveyor, and 5 of the 128 rules of California are really judged by the program today.

## 6. What the owner must decide

**1. Which model, and where does it run?** The link should work with any, so this can change later.

| | A model at a service | A model on this computer |
|---|---|---|
| What leaves | the talk, the pages and texts that were allowed, the answers of the commands | nothing, if the model really runs here |
| Reading | good on typed pages; weak print and handwriting still give wrong numbers that look right | as a rule weaker on bad scans; depends on the model |
| Needs | an account, a connection, money for each use | a strong graphics card; setting up at each customer |

*Recommendation:* a service first, for the talk and for documents that the surveyor allows; from the first day a "no" that still works, because units 1 and 2 need no model. Try a local model in unit 9 and compare.

*What this rests on:* general knowledge of the writer, an AI model with knowledge to October 2026, not looked up for this paper. **A person must verify before a choice:** the terms of the service on training and on how long inputs are kept; whether a contract without storage is offered; in which country it runs; the price; the licence of a local model for sale in a product.

**2. What of a client's documents may leave?** The talk has its own consent (part 2). *Recommendation* for documents: nothing until the person says yes for the project; private files never; the client's name never on purpose. A deed names people too, so the page says so before the yes. A yes can be taken back, but what was sent stays sent. Texas asks its surveyors to protect client data when they use AI (`docs/research/02-market.md`, section 8). California was not looked at: **ask counsel or the Board.**

**3. How is a person told from an agent?** Today by what the caller says. Ways: **a)** leave it so and say it openly; **b)** the buttons for persons ask for a code that the link never sees; **c)** a key on a device. *Recommendation:* a) for our own trials, b) before a customer uses it. An agent that controls the whole computer can get around b) too; the signature stays outside the program for that reason.

**4. Is a check enough to confirm a number?** The pages say: yes for numbers, as "checked", with the check named; never for words. A surveyor should confirm this rule.

## 7. Open

- No package for PDFs was looked at. Unit 5 begins with that, and with its licence.
- The names of new kinds and crates are proposals. Nobody but this unit has seen them.
