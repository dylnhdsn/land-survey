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
- Pauses are kept in whole seconds, and rounded up by one.
- Files packed with `compress` (`.Z`), as in old archives, are not unpacked.
- Linux and macOS are not tested.
