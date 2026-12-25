# Findings of the fetch crate

What the research and the conventions leave open, and what the code does.

## Decisions

| Point | What | What the code does |
|---|---|---|
| Sources without https | Two sources (WHU by FTP, the navigation office of ESA by http) are open, but not over https. | State `closed`, with this reason. |
| Agents named in robots.txt | A robots.txt may bar AI agents by name, and this program can be called by one. | Bars for known AI agents count for us, whoever calls. |
| robots.txt that fails | The unit says that a refused robots.txt closes the server; RFC 9309 would allow access after a 403. | The stricter one: 401, 403, 429, 5xx and a redirect to another server all close it for the run. Other 4xx bar nothing. |
| Sizes | "Size asked first" costs one more request (HEAD) for each file. | HEAD for all files first, so that the limit of the run is known before the first file. Each HEAD keeps the pause. |
| Plan | "Sizes where the server states them", but "fetches nothing". | `data plan` asks no server by default; `ask_server` asks for robots.txt and the sizes of files that may be fetched. |
| Several runs at once | Two runs would each keep their own pause. | One small file for each server, with a lock, in a shared folder. A second run gets `server-busy`. |
| Later runs after a refusal | A run must be able to know the refusals of earlier ones. | A file in the target folder, see the README. |
| Clock and network | `CONVENTIONS.md` does not say how a library gets time or uses the network. | The caller gives a `Clock`; the program has the real one. |
| Part of a run fails | – | The files that came stay, with their records. The answer is `ok` with `complete: false`; only when nothing is there is it an error. |

## Open

- Whether an agent may give the "yes" for terms, or only a person. The record holds the answer and its time, not who gave it.
- Commercial use of the products of the IGS and of CODE. Until there is an answer their state stays `terms-to-accept`.
- `file_add` in the record does not say `private`. A file may name persons, as the header of the observation file of the proof does; the caller has to look and to add `"private": true`.
- Pauses are kept in whole seconds, and rounded up by one.
- Files packed with `compress` (`.Z`), as in old archives, are not unpacked.
- Linux and macOS are not tested.

## The real proof, 2026-12-25

Made once by hand with the built program: `data plan`, then `data fetch`, for station P473 in California on 2026-12-01. One server (`noaa-cors-pds.s3.amazonaws.com`), five requests (robots.txt, two sizes, two files), 66 s. The files are not in the repository.

| File | Bytes | SHA-256 |
|---|---|---|
| `p4733350.26d.gz` | 1 974 214 | `89a72ca43b36773ed79f4243a4b183a51ae3df88abbda2e5c80ba59cb6830ea4` |
| `brdc3350.26n.gz` | 70 600 | `df975accc18942ffd13f8cd8ef9b6cb7778e1a1c9de013a69c77cf43921aec55` |

- The same call again found both files and sent no request at all, not for robots.txt either.
- `gnss-file summary` reads both: 2880 epochs, 481 messages of 32 satellites. It reports one place: the file writes INTERVAL one column too far to the right.
- `gnss position` against the position that NGS publishes (antenna reference point, ITRF2020 at 2020.0, moved to the day with the published velocity). Written down before: the mean of the day within 0.5 m level and 1 m in height.

| Mean of 2880 epochs, GPS, broadcast orbits | East | North | Up | As expected |
|---|---|---|---|---|
| default: one frequency, broadcast ionosphere | +0.05 m | +0.57 m | −1.65 m | no |
| `C1+P2`, ionosphere removed | +0.12 m | +0.07 m | +0.28 m | yes |

The second row was computed after the first, to find the cause: only the codes and the treatment of the ionosphere differ. This points to the broadcast ionosphere model, but does not prove it; the cause is left to the GNSS part. The point computed is the phase centre, not reduced to the reference point (up to about 0.1 m).
