# Test vectors

A test vector is one worked example of a reference document, as a JSON file. The documents hold the examples for people; the vectors let the code prove itself against them.

- Place: `testdata/vectors/<crate>/<name>.json`, one file per example. `<crate>` is the name without `landsurvey-`.
- `landsurvey-testkit` loads them. It refuses unknown or missing fields.
- Every example of an entry becomes a vector when the entry is implemented. If the code and the document disagree, find out who is wrong, by a second way of computing. If it is the document, the vector gets the right value, `notes` says what the document prints, and the coordinator is told. Never widen a tolerance to pass.

## Form

```json
{
  "format": "landsurvey-vector/1",
  "title": "State plane easting in US survey feet to metres and international feet",
  "operation": "convert-length",
  "reference": {
    "document": "docs/research/math/01-geodesy.md",
    "entry": "G.1",
    "example": "Example 2"
  },
  "kind": "derived",
  "source": "[NISTF], [NISTB]",
  "inputs": { "value": 2963503.91, "unit": "foot-us-survey", "to": "foot-international" },
  "expected": { "metres": 903277.7983, "converted": 2963509.837 },
  "tolerance": {
    "metres": { "absolute": 5e-05, "why": "half a unit of the last printed digit, metre" },
    "converted": { "absolute": 0.0005, "why": "half a unit of the last printed digit, foot" }
  },
  "notes": "The two feet differ by 5.927 ft here: the wrong foot cannot pass."
}
```

| Field | Meaning |
|---|---|
| `format` | always `landsurvey-vector/1` |
| `title` | what the example shows, one line |
| `operation` | name of the computation; the test of the crate knows what to call for it |
| `reference` | document, entry and which example of the entry |
| `kind` | `published`: input and result are copied from the cited source. `derived`: computed for the document. Take the mark from the document. If only a part is published, say so in `notes` |
| `source` | the source as the document cites it |
| `inputs` | by name; text, numbers, lists or objects |
| `expected` | by name; numbers, whole numbers or text |
| `tolerance` | one for each expected name: `absolute` in the unit of the value, and `why`. Without `absolute` the value must agree exactly, which is the only choice for text and whole numbers |
| `notes` | optional |

## Rules

- **Units** are in the name (`azimuth_degrees`, `variance_mm2`) or in an input of their own. Metres, radians and seconds need no suffix.
- **Tolerance:** half a unit of the last digit that the document prints, so that a change of that digit fails. Another size needs its reason in `why`, for example a source that rounds its input. A tolerance of the program ("it comes out like that") is no reason.
- **Text stays text:** packed angles, dates and long decimals are strings, because a float would change them.
- A vector and a list of numbers: give each number a name (`x_m`, `y_m`, `z_m`). For long lists put `inputs` in as lists and compare a few named results.

- **No test fetches anything from the web.** Everything a test needs is in the repository or computed.
- **No test data from closed servers.** A file, or an excerpt of one, from a server whose `robots.txt` bars programs or AI agents is not used as test data. The coordinator keeps the list of these servers; look there before you take a real file.

## Use

One test per crate runs all its vectors, as `crates/core/tests/vectors.rs` does:

```rust
let summary = run_all("core", compute).unwrap();
assert!(summary.failures.is_empty(), "{summary}");
```

`compute` takes a `Vector`, calls the code for its `operation` and returns the results by name as `Actual`. An unknown operation, a missing result and a result that nobody expects are failures. The second test in that file changes the last digit of expected values and checks that this is found.

`cargo test -p landsurvey-core --test vectors -- --nocapture` prints the number of vectors that ran.
