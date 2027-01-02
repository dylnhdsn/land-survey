//! Self-contained HTML/CSS shell for the offline Component Library Viewer.

use crate::viewer_script::VIEWER_SCRIPT;

/// Wraps an already-escaped JSON catalog string in the complete standalone HTML viewer.
pub fn assemble_viewer_html(safe_catalog_json: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>landsurvey-docs — Component Library Viewer</title>
<style>
:root {{
  --bg: #f4f5f6;
  --panel: #ffffff;
  --ink: #111315;
  --muted: #5a6069;
  --border: #d5d9df;
  --accent: #1b365d;
  --ok: #146c43;
  --warn: #8a5a00;
  --mono: "Consolas", "SFMono-Regular", "Liberation Mono", monospace;
  --sans: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
}}
* {{ box-sizing: border-box; }}
html, body {{ margin: 0; padding: 0; height: 100%; background: var(--bg); color: var(--ink); font-family: var(--sans); font-size: 13px; }}
.app {{ display: grid; grid-template-columns: 248px 1fr; height: 100vh; overflow: hidden; }}
aside {{ background: #14171c; color: #e8ecf2; display: flex; flex-direction: column; border-right: 1px solid #262b33; overflow-y: auto; }}
.brand {{ padding: 16px 16px 12px; border-bottom: 1px solid #262b33; }}
.brand h1 {{ margin: 0; font-size: 15px; font-weight: 700; letter-spacing: 0.2px; color: #fff; }}
.brand p {{ margin: 4px 0 0; font-size: 11px; color: #9aa3b2; }}
nav {{ padding: 10px 8px; display: flex; flex-direction: column; gap: 3px; }}
nav button {{ appearance: none; background: transparent; border: 0; color: #cbd3df; text-align: left; padding: 9px 12px; border-radius: 6px; font-size: 13px; font-weight: 500; cursor: pointer; display: flex; justify-content: space-between; align-items: center; }}
nav button:hover {{ background: #222730; color: #fff; }}
nav button.active {{ background: #2a4d7d; color: #fff; }}
nav .badge {{ font-family: var(--mono); font-size: 10px; background: rgba(255,255,255,0.14); padding: 1px 6px; border-radius: 99px; }}
.side-meta {{ margin-top: auto; padding: 12px 16px; border-top: 1px solid #262b33; font-size: 11px; color: #8c96a6; line-height: 1.5; }}
.side-meta code {{ font-family: var(--mono); color: #dce3ee; font-size: 10.5px; }}
main {{ display: flex; flex-direction: column; overflow: hidden; }}
header.topbar {{ background: var(--panel); border-bottom: 1px solid var(--border); padding: 10px 18px; display: flex; justify-content: space-between; align-items: center; gap: 12px; flex-wrap: wrap; }}
header.topbar h2 {{ margin: 0; font-size: 15px; font-weight: 700; }}
header.topbar .sub {{ color: var(--muted); font-size: 12px; margin-left: 8px; }}
.controls {{ display: flex; gap: 8px; align-items: center; flex-wrap: wrap; }}
.btn {{ appearance: none; background: #fff; border: 1px solid var(--border); color: var(--ink); padding: 5px 10px; border-radius: 5px; font-size: 12px; cursor: pointer; }}
.btn:hover {{ border-color: #9aa3b2; background: #fafbfc; }}
.btn.active {{ background: var(--accent); border-color: var(--accent); color: #fff; }}
input.search {{ border: 1px solid var(--border); border-radius: 5px; padding: 5px 9px; font-size: 12px; width: 210px; }}
.content {{ flex: 1; overflow-y: auto; padding: 18px; }}
.metrics {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(135px, 1fr)); gap: 10px; margin-bottom: 14px; }}
.metric {{ background: var(--panel); border: 1px solid var(--border); border-radius: 6px; padding: 9px 12px; }}
.metric .k {{ font-size: 10.5px; text-transform: uppercase; letter-spacing: 0.4px; color: var(--muted); }}
.metric .v {{ font-family: var(--mono); font-size: 14px; font-weight: 700; margin-top: 2px; }}
.v.ok {{ color: var(--ok); }}
.v.warn {{ color: var(--warn); }}
.stage-wrap {{ background: #e3e6eb; border: 1px solid var(--border); border-radius: 6px; padding: 18px; overflow: auto; max-height: 68vh; display: flex; justify-content: center; align-items: flex-start; }}
.sheet-stage {{ position: relative; background: #fff; box-shadow: 0 8px 28px rgba(0,0,0,0.16); transform-origin: top center; }}
.sheet-stage > svg:not(.audit-overlay) {{ display: block; width: 100%; height: auto; }}
.audit-overlay {{ position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }}
.grid-2 {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 340px), 1fr)); gap: 14px; }}
.grid-3 {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 280px), 1fr)); gap: 14px; }}
.table-wrap {{ width: 100%; overflow-x: auto; -webkit-overflow-scrolling: touch; border-radius: 6px; }}
.card {{ background: var(--panel); border: 1px solid var(--border); border-radius: 6px; overflow: hidden; display: flex; flex-direction: column; }}
.card-head {{ padding: 10px 14px; border-bottom: 1px solid var(--border); display: flex; justify-content: space-between; align-items: baseline; gap: 8px; }}
.card-head h3 {{ margin: 0; font-size: 13.5px; font-weight: 700; }}
.card-head .dim {{ font-family: var(--mono); font-size: 10.5px; color: var(--muted); }}
.card-body {{ padding: 12px 14px; background: #f8f9fb; display: flex; justify-content: center; align-items: center; min-height: 120px; }}
.card-body svg {{ max-width: 100%; height: auto; border: 1px solid #e1e4e9; background: #fff; }}
.card-foot {{ padding: 10px 14px; border-top: 1px solid var(--border); font-size: 12px; color: var(--muted); line-height: 1.45; }}
.card-foot code {{ font-family: var(--mono); font-size: 10.5px; color: var(--ink); background: #eef1f5; padding: 1px 4px; border-radius: 3px; }}
details {{ margin-top: 12px; background: var(--panel); border: 1px solid var(--border); border-radius: 6px; overflow: hidden; }}
details summary {{ cursor: pointer; padding: 9px 14px; font-weight: 600; font-size: 12.5px; background: #fafbfc; user-select: none; }}
pre.code {{ margin: 0; padding: 12px 14px; background: #14171c; color: #dbe2ec; font-family: var(--mono); font-size: 11px; line-height: 1.45; overflow: auto; max-height: 320px; }}
table.data {{ width: 100%; border-collapse: collapse; background: var(--panel); border: 1px solid var(--border); border-radius: 6px; overflow: hidden; font-size: 12px; }}
table.data th {{ background: #f1f3f6; text-align: left; padding: 8px 10px; border-bottom: 1px solid var(--border); font-size: 11px; text-transform: uppercase; letter-spacing: 0.3px; color: var(--muted); }}
table.data td {{ padding: 7px 10px; border-bottom: 1px solid #ebedf0; vertical-align: middle; }}
table.data td.mono {{ font-family: var(--mono); font-size: 11.5px; }}
.swatch {{ display: inline-block; width: 13px; height: 13px; border-radius: 2px; border: 1px solid rgba(0,0,0,0.28); vertical-align: middle; margin-right: 6px; }}
.pill {{ display: inline-block; padding: 1px 7px; border-radius: 99px; font-size: 10.5px; font-weight: 600; }}
.pill.plot {{ background: #e6f4ea; color: #146c43; }}
.pill.nplt {{ background: #f3e8fd; color: #6a1b9a; }}
.pill.warn {{ background: #fff4db; color: #8a5a00; }}
iframe.report-frame {{ width: 100%; height: 640px; border: 1px solid var(--border); border-radius: 6px; background: #fff; }}
.prof-grid {{ display: grid; grid-template-columns: 280px 1fr; gap: 14px; }}
.prof-list {{ display: flex; flex-direction: column; gap: 6px; }}
.prof-btn {{ text-align: left; background: var(--panel); border: 1px solid var(--border); border-radius: 6px; padding: 10px 12px; cursor: pointer; }}
.prof-btn:hover {{ border-color: #9aa3b2; }}
.prof-btn.active {{ border-color: var(--accent); background: #eef3fa; }}
.prof-btn .pid {{ font-family: var(--mono); font-size: 11px; color: var(--accent); font-weight: 700; }}
.prof-btn .pname {{ font-size: 12.5px; font-weight: 600; margin-top: 2px; color: var(--ink); }}
.stmt-box {{ border: 1px solid var(--border); border-radius: 5px; padding: 10px 12px; background: #fafbfc; margin-bottom: 8px; }}
.stmt-box h4 {{ margin: 0 0 4px; font-size: 11.5px; letter-spacing: 0.3px; }}
.stmt-box pre {{ margin: 0; font-family: var(--mono); font-size: 11px; white-space: pre-wrap; color: #222; }}
.hidden {{ display: none !important; }}
.toast {{ position: fixed; bottom: 16px; right: 16px; background: #14171c; color: #fff; padding: 8px 14px; border-radius: 6px; font-size: 12px; opacity: 0; transition: opacity 0.18s; pointer-events: none; }}
.toast.show {{ opacity: 1; }}
@media (max-width: 900px) {{
  html, body {{ height: auto; min-height: 100%; overflow-x: hidden; overflow-y: auto; -webkit-overflow-scrolling: touch; }}
  .app {{ display: block; height: auto; min-height: 100dvh; overflow: visible; }}
  aside {{ overflow: visible; border-right: 0; border-bottom: 1px solid #262b33; position: sticky; top: 0; z-index: 20; }}
  .brand {{ padding: 10px 14px 6px; }}
  nav {{ flex-direction: row; flex-wrap: nowrap; overflow-x: auto; -webkit-overflow-scrolling: touch; gap: 6px; padding: 6px 10px 10px; }}
  nav button {{ white-space: nowrap; flex: 0 0 auto; padding: 7px 10px; font-size: 12px; gap: 6px; }}
  .side-meta {{ display: none; }}
  main {{ display: block; overflow: visible; }}
  header.topbar {{ padding: 10px 12px; }}
  header.topbar .sub {{ display: block; margin-left: 0; margin-top: 2px; }}
  .content {{ overflow: visible; padding: 12px; }}
  .stage-wrap {{ max-height: none; padding: 8px; overflow-x: auto; -webkit-overflow-scrolling: touch; }}
  input.search {{ width: 100%; }}
  .prof-grid {{ grid-template-columns: 1fr; }}
  iframe.report-frame {{ height: 70vh; }}
}}
</style>
</head>
<body>
<div class="app">
  <aside>
    <div class="brand">
      <h1>landsurvey-docs</h1>
      <p>Component Library Viewer</p>
    </div>
    <nav id="nav"></nav>
    <div class="side-meta">
      Generated directly by Rust:<br>
      <code>landsurvey doc viewer</code><br><br>
      100% offline &bull; live SVG/HTML/DXF<br>
      Zero external CDN dependencies.
    </div>
  </aside>
  <main>
    <header class="topbar">
      <div><h2 id="view-title">Sheet Presets</h2><span class="sub" id="view-sub"></span></div>
      <div class="controls" id="view-controls"></div>
    </header>
    <section class="content" id="content"></section>
  </main>
</div>
<div class="toast" id="toast">Copied</div>
<script id="catalog-data" type="application/json">{safe_catalog_json}</script>
<script>
{VIEWER_SCRIPT}
</script>
</body>
</html>
"#
    )
}
