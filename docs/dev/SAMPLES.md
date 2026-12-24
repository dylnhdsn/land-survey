# Sample files for the import tests

The real files that the format research fetched lie in one folder **beside the repository**, never inside it and in no commit: `../land-survey-samples`, seen from the root of the repository or of any worktree (on the development computer `C:/Users/work/nagatha-projects/land-survey-samples/`).

## How a test finds the folder

1. The environment variable `LANDSURVEY_SAMPLES`, if it is set.
2. Otherwise `../land-survey-samples`, from the root of the workspace. Cargo starts a test in the folder of its crate, so build the path from `CARGO_MANIFEST_DIR`, not from the current folder.

If the folder or the file is absent, the test is **skipped with a clear message** that names the file and `LANDSURVEY_SAMPLES`. It does not fail, and it does not pass in silence. **No test fetches from the web.**

## What is in it

One folder for each family: `field-jobs`, `gnss`, `exchange-cad`, `point-clouds-imagery`, `gis-control`, `records`, `public-data`. Below it stand the sub-folders and logs of the research lanes, unchanged.

`INDEX.tsv` has one row for each file:

| Column | Meaning |
|---|---|
| `path`, `bytes`, `sha256` | the file, from the samples folder |
| `format` | row name in `docs/research/formats/00-index.md`; `-` if none fits |
| `format entry` | where a format file names it, by hash or by name; empty if none does |
| `source address`, `date fetched` | where it came from; the date is that of the file |
| `private` | `yes`: names persons, or holds e-mail addresses or phone numbers; `why private` gives the reason |
| `barred` | `yes`: came from a server or path that robots.txt closes to us |
| `kind` | `sample`, `schema`, `web answer`, `picture`, `licence`, `metadata` or `log` |

Some files hold only the first bytes of a larger one, mostly named `.part`, `.head` or `.mid`. `LEFT-OUT.tsv` lists what was not copied, with the reason.

## Rules

- Tests may read files marked `private` from the samples folder. Such files never go into the repository, and no test, test vector, error text or message copies a name, address or e-mail out of them.
- Files marked `barred` are not used by any test.
- Where no other sample exists, an import unit makes its own file by hand after the published format, or takes one from an open source named in `docs/research/data/01-public-data.md`, and the test says which of the two it is.
- **No file marked `private`, and no file without a stated licence, ever goes into the repository.** The index does not state licences. Look the licence up in the format entry or at the source, and name it beside the file.
- Do not change or delete a file in the folder. A new file gets its row in `INDEX.tsv`, with its hash, in the same step.
- A test checks the hash of a file before it relies on exact values from it.
