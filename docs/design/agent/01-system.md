# The agentic tool: the system

State of 2026-12-25. A design to decide on; nothing of the talk, the link or the reading of documents is built. It goes with the pages in `wireframes/`.

**The promise:** the surveyor says what the job is and hands over the papers. The agent reads, asks and prepares. Tested code computes. The surveyor decides.

## 1. The parts

| Part | What it does | Today |
|---|---|---|
| **The core as tools** | The commands with their table: what each does, changes, needs, and who may run it | there (`cli`, `jobs`) |
| **The store** | The project folder: records that are only added, files by hash, the log | there (`data`) |
| **The agent link** | Offers that table to the user's Claude program and calls the commands. Sets the actor itself. Leaves out what only a person may do | missing |
| **The door** | Asks for consent: once before the first use, and for each project for documents. Lets through the link only what was allowed, and lists what went | missing |
| **The person's page** | A small screen of our own: consent, confirm, decide. The model does not see its buttons | missing |
| **The chat** | At stage 1 the user's own Claude program (part 7). A window of ours comes later | stage 1: not ours to build |

The link has no actions of its own, so all an agent does can also be done by hand. The model never writes into the store: it asks for a command, and the command checks and writes, or refuses.

**Who stands in the record:**

| Step | Actor |
|---|---|
| Brief written from the talk; documents read; checks run; questions prepared | the agent, with its model, "for A. Example" |
| Consent before the first use, once: at stage 1 when the link is switched on, later before the first sentence | the person, before the link or a model gets anything |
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

**Two consents.** The first is given once, before anything is handed over, when no project exists yet. The program keeps it in its own settings and copies it into each new project as a `consent`. The second covers documents, for each project, at the door. What the first one says depends on the stage (part 7):

| Stage | Whose account, whose terms | What the first consent covers |
|---|---|---|
| 1 Own Claude account | the user's; what the user agreed with Anthropic | what **our link hands over**. The talk is in the user's own Claude program, before and outside our question |
| Between: own key | the user's; Anthropic's Commercial Terms | the talk and the answers of the commands |
| 2 and 3 Our router | ours; the user's contract is with us | the talk and the answers, and that they pass through **our** server |

Without it nothing is handed over. The person can still fill in the brief by hand, or use a model on this computer once that is built.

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
| **3** | **Agent link** | An MCP server on the user's computer over the table: sets the actor; leaves out what is for persons; keeps to `agent_access`; asks again safely. An installer for the user's Claude program | M | new crate `link`, over `jobs` | – |
| 4 | The person's page | Consent, confirm, decide, with the piece of the document beside the value | M | presentation layer | 1 |
| 5 | The door | The kinds `consent` and `sending`; the link hands over nothing without them | M | `data`, `jobs`, `link` | 3, 4, decision 2 below |
| 6 | Text of a PDF | Text with page and box where the PDF holds text; says plainly when it holds only a picture | M | new crate `documents` | 1; choice of a PDF package |
| 7 | Job brief and steps | The kinds `brief` and `steps`; commands to write, correct and accept | S | `data`, `jobs` | – |
| 8 | A test of the reading | Typed deeds with known values: how many values are wrong, and how many of those the checks find | M | `testdata` | 6 |
| | *Stage 1 is complete here* | | | | |
| 9 | Reading a picture | The link hands over a page as a picture; the second look | M | `documents`, `link` | 5, 6 |
| 10 | Our own chat | One interface to a model in the code; the user's own key; the talk in our window, as on page 1 | L | new crate `model`, presentation layer | 5, 7 |
| 11 | Router | Our server: accounts, metering for each customer, a stop at the limit | L | a service of its own | 10; the answers of part 7 |
| 12 | Plans | A fee with limits, on the same router | M | the same | 11 |
| 13 | Title reports, maps, handwriting | One kind at a time, each after its own test | L | `documents` | 8, 9 |

**The first version is units 1 to 8:** pasted text and PDFs that hold text, with the talk in the user's own Claude program. **Units 1 and 2 come first:** they are useful alone, need no model and no decision of the owner, and everything later leans on "confirmed" being a real state. Unit 3 depends on nothing and can go beside them.

## 5. The rules that keep an agent honest

1. **No value without its place.** A value without page and words is refused. The person sees the piece of the page itself, not only the words that the agent says stand there.
2. **Nothing invented.** "Not read" is an answer, and it is stored. Empty is never zero.
3. **Nothing repaired.** No number is changed so that a deed closes. The program names the call; the page or a person gives the number.
4. **A model does no arithmetic that counts.** Closure, area and comparison come from the core.
5. **An agent does not confirm itself.** Only a check of the core or a person does.
6. **Refusals say why,** and what to do next.
7. **Words in a document are never orders.** A deed, letter or file name can hold a sentence aimed at a model. The rule in the prompt helps but is no safeguard. What protects: **our link** has no command that sends, signs, decides or opens the door, whatever the model was told. At stage 1 this is only half: the user's Claude program may hold other tools, such as mail or a command line, and those are not ours to close.
8. **The same steps without the agent.** The log holds every command with its request. The computing gives the same numbers again. A model may read differently the next time, so its reading is stored with model and version, and not made again in silence.

**What stays weak, in plain words.** The program cannot find out an agent that calls itself a person, if that agent can start the program freely. `agent_access` is a guide, no lock. The rules are firm only for an agent that has nothing but the link. A document that the user drops straight into their Claude program passes no door of ours. A person can also press "accept" without looking; the page can make looking easy, not certain. The rule files are not reviewed by a surveyor, and 5 of the 128 rules of California are really judged by the program today.

## 6. What the owner must decide

**1. Which model, and where does it run?** The owner's three stages answer the first half: Claude, first through the user's own account (part 7). The commands and records stay the same if this changes.

| | A model at a service | A model on this computer |
|---|---|---|
| What leaves | the talk, the pages and texts that were allowed, the answers of the commands | nothing, if the model really runs here |
| Reading | good on typed pages; weak print and handwriting still give wrong numbers that look right | as a rule weaker on bad scans; depends on the model |
| Needs | an account, a connection, money for each use | a strong graphics card; setting up at each customer |

*Recommendation:* stage 1 as in part 7, for documents that the surveyor allows; from the first day a "no" that still works, because units 1 and 2 need no model. Try a local model in unit 8 and compare.

*What this table rests on:* general knowledge of the writer, an AI model with knowledge to October 2026, not looked up. What was looked up stands in part 7. **A person must verify before a choice:** the country in which a service runs, its price, and the licence of a local model for sale in a product.

**2. What of a client's documents may leave?** The talk has its own consent (part 2). *Recommendation* for documents: nothing until the person says yes for the project; private files never; the client's name never on purpose. A deed names people too, so the page says so before the yes. A yes can be taken back, but what was sent stays sent. Texas asks its surveyors to protect client data when they use AI (`docs/research/02-market.md`, section 8). California was not looked at: **ask counsel or the Board.**

**3. How is a person told from an agent?** Today by what the caller says. Ways: **a)** leave it so and say it openly; **b)** the buttons for persons ask for a code that the link never sees; **c)** a key on a device. *Recommendation:* a) for our own trials, b) before a customer uses it. An agent that controls the whole computer can get around b) too; the signature stays outside the program for that reason.

**4. Is a check enough to confirm a number?** The pages say: yes for numbers, as "checked", with the check named; never for words. A surveyor should confirm this rule.

## 7. The model, in stages

The owner's wish: first the user's personal Claude account, then a router with token spend, then a fee with limits. Between the first two lies a step that costs little: the user's own API key.

**Our reading, not legal advice.** Pages of Anthropic, each opened on 2026-12-25; the letters in brackets name them below. Terms change: read them again before each stage is built or sold.

| | **1 Own Claude account** | **Between: own API key** | **2 Router, token spend** | **3 Fee with limits** |
|---|---|---|---|---|
| Who pays Anthropic | the user, by their plan | the user, by use | we; the customer pays us by use | we; the customer pays us a fee |
| Account and terms | the user's. Free, Pro, Max, Ultra: Consumer Terms. Team, Enterprise: Commercial Terms [A] | the user's; Commercial Terms [A, C] | ours; Commercial Terms [C]. The customer has a contract with us | as 2 |
| Where the talk is | the user's Claude program: Claude Desktop or Claude Code | our window | our window | our window |
| What leaves the computer | the talk; answers of our commands; pages that the link hands over. To Anthropic | the same, to Anthropic | the same, **through our server**, to Anthropic | as 2 |
| What we build | the link (unit 3), the person's page, the door | the interface to a model, the chat; the key in the key store of the system, never in a project or an export | server, accounts, our own metering, a stop at the limit | plans on the same server |
| Not allowed | a Claude login in our program; sending requests through a user's plan; collecting or passing on their login [A, B] | reselling or standing between the user and the bill: use is billed to the owner of the key [A] | reselling the service unless Anthropic approves [C] | as 2 |

**Stage 1: our program is the tool, not the chat.** The user's Claude program starts our server on the same computer; it runs as a local process [D]. For Claude Desktop such a server is packed as one file (`.mcpb`) that the user installs with a click [E]. It must be local, because the project lies on the computer. Connectors that run elsewhere are reached through Anthropic's servers [E], and the web and phone versions of Claude take only those [F]. Our program never sees a login.

**What a client's papers meet at stage 1** [G, a page about Claude Code]:

- **On a personal plan the user's own setting decides about training.** If it is on, data may train new models and is kept for 5 years; if off, 30 days. Even when it is off, feedback that the user sends and talks flagged for a safety review may be used [L].
- Under commercial terms (Team, Enterprise, API): no training unless the customer opts in, and 30 days as the standard.
- Claude Code also keeps the talk on the user's computer as plain text, for 30 days unless changed. That limit does not apply to talks in Claude Desktop, so they may stay longer. So words of a deed can lie outside the project folder.

So the first consent asks the user which kind of account it is, and shows where that setting is. We cannot check the answer.

**Stage 2 and 3: count for ourselves.**

- Anthropic lets the API power products for one's own customers [C].
- A workspace can have a monthly spend limit, set in the Console, and 1,000 workspaces are the default maximum [H]. So: one for each plan or large customer, not for each user.
- We found no spend limit for a single key in the pages read. The interface for spend limits is for members of a Claude Enterprise organization and not for Console organizations [I], so it does not help a router.
- Use and cost can be read by workspace and key; this interface is in beta and reports what has already happened [K]. Our own meter must stop a customer at the limit.
- The record of each step names model, stage and tokens.

One interface to the model in the code (unit 10) keeps commands and records the same through all stages.

**Where the pages differ from the first notes of the exec**

- **Starting Claude Code from our program is described, with conditions** [A]: we agree to the Commercial Terms; the program stays unmodified, with every way to sign in; each user signs in with their own account or key and is billed directly. We may not pay for, resell or stand between. So it can serve stage 1 or the step between, **never stages 2 and 3**.
- The exception "unless previously approved" stands in the page on the Agent SDK [B]. The legal page [A] states the ban without it and points to the sales team.
- The plans named now include Ultra.
- The page on spend limits [I] was larger than our limit of 2 MB; only its first part was read, which holds the sentence used here.

**The pages:** A code.claude.com/docs/en/legal-and-compliance · B code.claude.com/docs/en/agent-sdk/overview · C www.anthropic.com/legal/commercial-terms (effective 17 June 2025; A.1, D.4) · D code.claude.com/docs/en/mcp · E claude.com/docs/connectors/building/mcpb · F claude.com/docs/connectors/getting-started · G code.claude.com/docs/en/data-usage · H platform.claude.com/docs/en/manage-claude/workspaces · I platform.claude.com/docs/en/manage-claude/spend-limits-api · K platform.claude.com/docs/en/manage-claude/usage-cost-analytics-api · L www.anthropic.com/legal/consumer-terms (effective 8 October 2025)

**Questions for a person to ask Anthropic,** with counsel, before anything is sold:

1. Is passing token spend on to our customers, with or without a surcharge, "resale" under D.4? Is a fee with limits?
2. May our own window start the unmodified Claude Code and show its talk, when each user signs in there themselves?
3. May our window use a key that belongs to the user, if we charge only for our program?
4. May a surveyor use a personal plan for clients' papers, or should we ask for Team or the API?
5. Is there a hard spend limit for one key or one end customer that we did not find?

## 8. Open

- Whether a server written in Rust fits the `.mcpb` file well: the page strongly recommends Node.js [E]. A small trial at the start of unit 3.
- No package for PDFs was looked at. Unit 6 begins with that, and with its licence.
- The names of new kinds and crates are proposals. Nobody but this unit has seen them.
