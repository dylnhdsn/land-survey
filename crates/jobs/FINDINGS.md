# Findings

What the design leaves open or has different, seen while building DL3, and what the code does.

| Section | What we saw | What the code does |
|---|---|---|
| 4.1 | A repeated request must give "the first answer". What it made out of date can have changed since. | The first action and its records are given again, marked `repeated`. Their state is given as the state of now, under `now`. |
| 4.2 | `record correct` for any kind would let somebody enter what was computed or decided. | `reading`, `reduction`, `run`, `parcel`, `ruleset`, `check`, `output`, `decision` and `signature` are refused. The unit that builds their command names it in `records.rs`, `NOT_STATED`. |
| 4.2 | `project check` advised repairs that no command did. | `project import`, `project rebuild-index` and `file restore`, decided by the exec, section 10. |
| 1.1, 6 | The stored request would carry folders of this computer into each export. | `project`, `to`, `from` at the top, every `path`, and every text that is a full path are cut to the last name. A path in the middle of a free text stays. |
| 6 | `outside`, the last known place of a file over the limit, holds its folders. It is in the export, because without it nobody finds the file. | Kept. An agent with `without-private` does not see it. |
| 6 | Whether an agent may read is asked only of those who say that they are agents. | Said openly in the README, in `CLI.md` and in the table itself. |

## Choices worth knowing

- **Numbers of a request are written again.** The value keeps every bit; the text of the number in JSON can change, such as `1.50` to `1.5`. The text that counts is in `stated`.
- **`computed` as origin is refused** in `add` and `correct`: only a command that computes writes it.
- **After a correction** the changed fields have the origin `entered`, unless the caller names another one. Fields that were `entered` before and did not change point to the action of the correction; the history shows who entered them first.
- **A mark `private` covers all versions** of its record, also older ones. Only a person takes it off.
- **An agent with `without-private`** gets lists without private records and one sentence that says so, without a count. The log comes without requests and reasons. Copy, export, check, rebuild-index and restore need `all`.
- **Programs** (`"kind": "program"`) are not bound by `agent_access`: the setting speaks of agents.
- **A file whose action is refused** is taken out again. When another writer is busy at that moment it stays, and `project check` names it as `file-without-record`. No record needs it.
- **`project import`** runs the full check, so it takes as long as both.

## Limits

- `project status` works out the whole list for each page, and `project log` reads every action. `record list` without a search reads every record that fits.
- A list with `after` in a search begins behind that record; when it is no longer in the result, the page is empty.

# Findings of DL5

| Section | What we saw | What the code does |
|---|---|---|
| 1.5 | The rule file marks 76 rules as `program`, but has only text; no coded test. | A file of methods beside it. It could go into the rule file with `schema_version` 2. |
| 1.5 | Most of those rules ask what a drawing shows. No record says that. | They are `open` and name what is missing. DL6 can say it by the roles of an output's inputs (`shown`). |
| 1.5 | No record holds the day of filing, a monument that was set, reset or removed, or an accuracy that is claimed. | Those rules are `not-judged`. DL6, or the kinds, would need them. |
| 1.5 | `ca.guide.closure` says feet without naming the foot. | US survey foot, noted in the entry; the two differ by 0.01 micrometre at 0.02 ft. |
| 1.3 | `question` had no field for what it concerns. | `about`, decided by the exec. |
| 1.3 | The bearing of a curved course does not say whether it is the tangent, a radial line or the chord. | `parcel build` asks with `bearing_of`; `chord_bearing` needs no answer. |
| 4.2 | A `line` could be corrected by hand although it is computed. | Refused; `parcel build` makes its next version. |
| 4.4 | An agent could withdraw an open question, or take its licence or its things away. | Refused with `person-needed`; so is withdrawing an answered check. |

- **Area.** From courses only with an allowed misclosure, on the plane of the document; from coordinates on their grid. Never on the ground.
- **A parcel from coordinates has no misclosure**: it always closes, which proves nothing about the numbers on a map.
- **Calls to monuments and adjoiners** count by their numbers. Where they end on the ground is for a person to say.
- **`material` names every current record of its kinds** as an input, so a correction of any of them puts the check out of date. A record added later does not.
- **Numbers without `stated`** have no last digit, so rounding cannot be judged. `parcel build` then says `curve-parts-not-compared` or `misclosure-not-compared`; it does not stay silent.
