//! Embedded ES6 JavaScript driving the offline Component Library Viewer.

/// Self-contained vanilla ES6 script rendering all 6 interactive viewer tabs.
pub const VIEWER_SCRIPT: &str = r##"(function () {
  "use strict";
  const data = JSON.parse(document.getElementById("catalog-data").textContent);

  const ACI_HEX = {
    1: "#e53935", 2: "#eab308", 3: "#2e7d32", 4: "#00acc1",
    5: "#1e40af", 6: "#c026d3", 7: "#111315", 8: "#6b7280", 9: "#9ca3af"
  };

  const state = {
    tab: "sheets",
    sheetIdx: 0,
    themeId: data.themes && data.themes.length ? data.themes[0].id : "sonoma_modern_archival",
    zoom: "fit",
    showAudit: false,
    inspected: null,
    reportSub: "html",
    reportTheme: "caltrans_monochrome_report",
    themeCat: "All",
    cadIdx: 0,
    cadFilter: "",
    profIdx: 0
  };

  const navItems = [
    { id: "sheets", label: "Sheet Presets", count: data.presets.length },
    { id: "themes", label: "Themes & Semantics", count: data.themes.length },
    { id: "components", label: "Plat Components", count: data.plat_specimens.length },
    { id: "report", label: "Report & Charts", count: data.chart_specimens.length + 1 },
    { id: "cad", label: "CAD Layer Standards", count: data.cad_standards.length },
    { id: "profiles", label: "Jurisdiction Profiles", count: data.profiles.length }
  ];

  const elNav = document.getElementById("nav");
  const elTitle = document.getElementById("view-title");
  const elSub = document.getElementById("view-sub");
  const elCtrl = document.getElementById("view-controls");
  const elContent = document.getElementById("content");
  const elToast = document.getElementById("toast");

  function esc(s) {
    return String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
  }
  function toast(msg) {
    elToast.textContent = msg; elToast.classList.add("show");
    clearTimeout(toast._t); toast._t = setTimeout(() => elToast.classList.remove("show"), 1500);
  }
  function copyText(txt, label) {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(txt).then(() => toast("Copied " + label)).catch(() => toast("Copy failed"));
    } else { toast("Clipboard unavailable"); }
  }
  function dashPreviewSvg(lt) {
    const map = { CONTINUOUS: "", DASHED: "8,4", CENTER: "14,3,3,3", PHANTOM: "14,3,3,3,3,3", DASHDOT: "8,3,1,3" };
    const da = map[lt] || "";
    return '<svg width="78" height="12" viewBox="0 0 78 12"><line x1="2" y1="6" x2="76" y2="6" stroke="#111" stroke-width="1.6"' + (da ? ' stroke-dasharray="' + da + '"' : "") + '/></svg>';
  }
  function buildAuditOverlaySvg(layout) {
    const w = layout.sheet_w_pt, h = layout.sheet_h_pt;
    const boxes = [
      { r: layout.border, color: "#1b365d", label: "BORDER" },
      { r: layout.map_viewport, color: "#0284c7", label: "MAP VIEWPORT" },
      { r: layout.right_col, color: "#7c3aed", label: "RIGHT COL" },
      { r: layout.statutory_strip, color: "#b45309", label: "STATUTORY STRIP" },
      { r: layout.title_block, color: "#be123c", label: "TITLE BLOCK" }
    ];
    let inner = "";
    for (const b of boxes) {
      const r = b.r;
      inner += `<rect x="${r.x}" y="${r.y}" width="${r.w}" height="${r.h}" fill="none" stroke="${b.color}" stroke-width="1.6" stroke-dasharray="6,4"/>`;
      inner += `<text x="${r.x + 5}" y="${r.y + 11}" font-family="Consolas,monospace" font-size="8.5" font-weight="700" fill="${b.color}">${esc(b.label)}</text>`;
    }
    const sz = layout.seal_zone, cx = sz.x + sz.w * 0.5, cy = sz.y + sz.h * 0.5, rad = Math.min(sz.w, sz.h) * 0.5;
    inner += `<circle cx="${cx}" cy="${cy}" r="${rad}" fill="rgba(20,108,67,0.10)" stroke="#146c43" stroke-width="1.6"/>`;
    inner += `<text x="${cx}" y="${cy + 3}" text-anchor="middle" font-family="Consolas,monospace" font-size="8" font-weight="700" fill="#146c43">SEAL ${(rad * 2 / 72).toFixed(2)}" CLR</text>`;
    return `<svg class="audit-overlay" viewBox="0 0 ${w} ${h}" preserveAspectRatio="none">${inner}</svg>`;
  }

  function renderNav() {
    elNav.innerHTML = navItems.map(n =>
      `<button data-tab="${n.id}" class="${state.tab === n.id ? "active" : ""}"><span>${esc(n.label)}</span><span class="badge">${n.count}</span></button>`
    ).join("");
    elNav.querySelectorAll("button").forEach(btn => btn.addEventListener("click", () => { state.tab = btn.dataset.tab; render(); }));
  }

  function renderSheets() {
    const p = data.presets[state.sheetIdx];
    elTitle.textContent = "Sheet Presets — " + p.title;
    elSub.textContent = `${p.sheet_w_in}" x ${p.sheet_h_in}" • profile: ${p.profile_id} • theme: ${state.themeId}`;
    const themeOpts = data.themes.map(t => `<option value="${esc(t.id)}" ${t.id === state.themeId ? "selected" : ""}>${esc(t.name)}</option>`).join("");
    elCtrl.innerHTML =
      data.presets.map((pr, i) => `<button class="btn ${i === state.sheetIdx ? "active" : ""}" data-sidx="${i}">${esc(pr.short_label)}</button>`).join("") +
      `<select class="btn" id="theme-sel" title="Live Theme Switcher">${themeOpts}</select>` +
      `<button class="btn ${state.showAudit ? "active" : ""}" id="toggle-audit">Audit Overlay</button>`;

    const a = p.audit, m = a.metrics;
    const svgMarkup = (p.themed_svgs && p.themed_svgs[state.themeId]) || p.svg;
    const insp = state.inspected
      ? `<div class="card" style="padding:8px 12px;margin-bottom:10px;background:#eef3fa;border-color:#93b4dc;font-family:var(--mono);font-size:11px;"><strong>Semantic Inspector:</strong> component=<code>${esc(state.inspected.component)}</code> &bull; role=<code>${esc(state.inspected.role)}</code> &bull; source=<code>${esc(state.inspected.source)}</code>${state.inspected.entity ? " &bull; id=<code>" + esc(state.inspected.entity) + "</code>" : ""}${state.inspected.statute ? " &bull; statute=<code>" + esc(state.inspected.statute) + "</code>" : ""}</div>`
      : `<div style="font-size:11.5px;color:var(--muted);margin-bottom:8px;">Tip: click any component, parcel, line, or statement on the sheet below to inspect its semantic metadata.</div>`;
    elContent.innerHTML = `
      <div class="metrics">
        <div class="metric"><div class="k">Audit Status</div><div class="v ${a.passed ? "ok" : "warn"}">${a.passed ? "PASS (0 err)" : a.errors.length + " ERROR(S)"}</div></div>
        <div class="metric"><div class="k">Sheet Size</div><div class="v">${p.sheet_w_in}" x ${p.sheet_h_in}"</div></div>
        <div class="metric"><div class="k">Scale</div><div class="v">1" = ${m.scale_units_per_inch}'</div></div>
        <div class="metric"><div class="k">Margin</div><div class="v">${m.margin_in.toFixed(2)}"</div></div>
        <div class="metric"><div class="k">Seal Clear Dia.</div><div class="v ok">${m.seal_clear_diameter_in.toFixed(2)}"</div></div>
        <div class="metric"><div class="k">Theme</div><div class="v" style="font-size:11px;">${esc(state.themeId)}</div></div>
      </div>${insp}
      <div class="stage-wrap"><div class="sheet-stage" id="svg-stage" style="width:100%;max-width:980px;">${svgMarkup}${state.showAudit ? buildAuditOverlaySvg(p.layout) : ""}</div></div>
      <details><summary>CLI Command &amp; JSON Spec (${esc(p.preset_id)})</summary>
        <div style="padding:10px 14px;border-bottom:1px solid var(--border);display:flex;gap:8px;justify-content:space-between;align-items:center;">
          <code style="font-family:var(--mono);font-size:11px;">${esc(p.cli_cmd)}</code>
          <button class="btn" id="copy-spec">Copy JSON Spec</button>
        </div><pre class="code">${esc(p.spec_json)}</pre></details>`;

    elCtrl.querySelectorAll("[data-sidx]").forEach(b => b.addEventListener("click", () => { state.sheetIdx = Number(b.dataset.sidx); state.inspected = null; renderSheets(); }));
    document.getElementById("theme-sel").addEventListener("change", (e) => { state.themeId = e.target.value; renderSheets(); });
    document.getElementById("toggle-audit").addEventListener("click", () => { state.showAudit = !state.showAudit; renderSheets(); });
    document.getElementById("copy-spec").addEventListener("click", () => copyText(p.spec_json, "JSON spec"));
    const stage = document.getElementById("svg-stage");
    stage.style.cursor = "pointer";
    stage.addEventListener("click", (ev) => {
      const g = ev.target.closest("[data-role]");
      if (g) {
        state.inspected = {
          component: g.getAttribute("data-component") || g.tagName,
          role: g.getAttribute("data-role") || "",
          source: g.getAttribute("data-source") || "",
          entity: g.getAttribute("data-entity-id") || "",
          statute: g.getAttribute("data-statute") || ""
        };
        renderSheets();
      }
    });
  }

  function renderThemesAndSemantics() {
    elTitle.textContent = "Themes & Semantic Component Tree";
    elSub.textContent = `${data.themes.length} built-in survey styles • ${data.semantic_audit.node_count} semantic nodes verified`;
    const cats = ["All", "Archival Print", "Public Works & DOT", "Client Exhibits", "Screen & QA"];
    elCtrl.innerHTML = cats.map(c => `<button class="btn ${state.themeCat === c ? "active" : ""}" data-tcat="${esc(c)}">${esc(c)}</button>`).join("") +
      `<button class="btn" id="copy-tree">Copy Tree JSON</button>`;
    const filtered = data.themes.filter(t => state.themeCat === "All" || t.category === state.themeCat);
    const themeCards = filtered.map(t => {
      const sw = [t.palette.paper, t.palette.ink, t.palette.boundary_ink, t.palette.control_ink, t.palette.easement_ink, t.palette.gis_ink]
        .map(c => `<span class="swatch" title="${esc(c)}" style="background:${esc(c)};width:20px;height:20px;"></span>`).join("");
      return `<div class="card"><div class="card-head"><h3>${esc(t.name)}</h3><span class="pill plot">${esc(t.category || t.framing)}</span></div>
        <div class="card-foot" style="border-top:0;">
          <div style="margin-bottom:8px;">${sw}</div>
          <div style="margin-bottom:6px;">${esc(t.description)}</div>
          <code>border: ${esc(t.border_style || "single")}</code> &bull; <code>arrow: ${esc(t.north_arrow_style || "classic_split")}</code> &bull; <code>title: ${esc(t.title_layout || "open_serif")}</code>
          <div style="margin-top:8px;display:flex;gap:6px;flex-wrap:wrap;align-items:center;"><button class="btn active" data-apply-theme="${esc(t.id)}">Preview on Sheet</button><code style="font-size:10px;">${esc(t.id)}</code></div>
        </div></div>`;
    }).join("");
    const nodeRows = data.resolved_nodes.map(n => `<tr>
      <td class="mono">${"&nbsp;".repeat(n.depth * 2)}${esc(n.component)}</td>
      <td class="mono">${esc(n.semantics.role)}</td>
      <td class="mono">${esc(n.semantics.source)}</td>
      <td class="mono">${esc(n.semantics.statute || "—")}</td>
      <td class="mono">${(n.rect.w / 72).toFixed(2)}" x ${(n.rect.h / 72).toFixed(2)}"</td>
    </tr>`).join("");
    elContent.innerHTML = `
      <div class="grid-3" style="margin-bottom:16px;">${themeCards}</div>
      <div class="metrics">
        <div class="metric"><div class="k">Semantic Audit</div><div class="v ${data.semantic_audit.passed ? "ok" : "warn"}">${data.semantic_audit.passed ? "PASS" : "FAIL"}</div></div>
        <div class="metric"><div class="k">Nodes Verified</div><div class="v">${data.semantic_audit.node_count}</div></div>
        <div class="metric"><div class="k">Table Points Checked</div><div class="v">${data.semantic_audit.verified_table_points}</div></div>
        <div class="metric"><div class="k">Statutes Verified</div><div class="v">${data.semantic_audit.verified_statutes.length}</div></div>
      </div>
      <div class="table-wrap"><table class="data"><thead><tr><th>Component</th><th>Semantic Role</th><th>Data Source</th><th>Statute</th><th>Resolved Size</th></tr></thead><tbody>${nodeRows}</tbody></table></div>
      <details><summary>Decomposed Semantic DocNode Tree (JSON)</summary><pre class="code">${esc(JSON.stringify(data.semantic_tree, null, 2))}</pre></details>`;
    elCtrl.querySelectorAll("[data-tcat]").forEach(b => b.addEventListener("click", () => { state.themeCat = b.dataset.tcat; renderThemesAndSemantics(); }));
    elContent.querySelectorAll("[data-apply-theme]").forEach(b => b.addEventListener("click", () => { state.themeId = b.dataset.applyTheme; state.tab = "sheets"; render(); }));
    document.getElementById("copy-tree").addEventListener("click", () => copyText(JSON.stringify(data.semantic_tree, null, 2), "semantic tree JSON"));
  }

  function renderSpecimensView(title, sub, list) {
    elTitle.textContent = title; elSub.textContent = sub; elCtrl.innerHTML = "";
    elContent.innerHTML = `<div class="grid-2">` + list.map(c => `
      <div class="card"><div class="card-head"><h3>${esc(c.title)}</h3><span class="dim">${c.size_pt[0].toFixed(0)} x ${c.size_pt[1].toFixed(0)} pt</span></div>
        <div class="card-body">${c.svg}</div>
        <div class="card-foot"><div>${esc(c.notes)}</div><div style="margin-top:6px;"><code>${esc(c.api)}</code></div>
          <details><summary>JSON Snippet</summary><pre class="code">${esc(c.snippet)}</pre></details></div></div>`).join("") + `</div>`;
  }

  function renderReport() {
    elTitle.textContent = "Technical Report & Charts";
    elSub.textContent = "Themed HTML, PDF, DOCX, and Markdown exports";
    const repOpts = [
      ["caltrans_monochrome_report", "Caltrans Mono"],
      ["alta_corporate_color", "ALTA Color"],
      ["swiss_minimal_modern", "Swiss Minimal"],
      ["historic_linen_archival", "Historic Linen"]
    ];
    elCtrl.innerHTML = [["html", "HTML Report"], ["charts", "Vector Charts (3)"], ["md", "Markdown"], ["docx", "DOCX Manifest"]]
      .map(([id, lbl]) => `<button class="btn ${state.reportSub === id ? "active" : ""}" data-rsub="${id}">${lbl}</button>`).join("") +
      (state.reportSub === "html" ? `<select class="btn" id="rep-theme-sel">${repOpts.map(([k, l]) => `<option value="${k}" ${state.reportTheme === k ? "selected" : ""}>${l}</option>`).join("")}</select>` : "");
    if (state.reportSub === "charts") {
      elContent.innerHTML = `<div class="grid-2">` + data.chart_specimens.map(c => `<div class="card"><div class="card-head"><h3>${esc(c.title)}</h3><span class="dim">${c.size_pt[0]} x ${c.size_pt[1]} pt</span></div><div class="card-body">${c.svg}</div><div class="card-foot">${esc(c.notes)}</div></div>`).join("") + `</div>`;
    } else if (state.reportSub === "md") {
      elContent.innerHTML = `<div class="card"><div class="card-head"><h3>Editable Markdown Export</h3><button class="btn" id="copy-md">Copy Markdown</button></div><pre class="code" style="max-height:660px;">${esc(data.report_markdown)}</pre></div>`;
      document.getElementById("copy-md").addEventListener("click", () => copyText(data.report_markdown, "Markdown"));
    } else if (state.reportSub === "docx") {
      elContent.innerHTML = `<div class="table-wrap"><table class="data"><thead><tr><th>OOXML Entry</th><th>Purpose</th></tr></thead><tbody><tr><td class="mono">[Content_Types].xml</td><td>MIME declarations</td></tr><tr><td class="mono">word/styles.xml</td><td>Themed typography &amp; accent tokens</td></tr><tr><td class="mono">word/footer1.xml</td><td>Dynamic PAGE / NUMPAGES fields</td></tr><tr><td class="mono">word/document.xml</td><td>Body, cover, TOC, w:tblHeader tables, DrawingML PNG</td></tr></tbody></table></div>`;
    } else {
      elContent.innerHTML = `<iframe class="report-frame" id="rep-frame" sandbox="allow-same-origin"></iframe>`;
      document.getElementById("rep-frame").srcdoc = (data.report_themes && data.report_themes[state.reportTheme]) || data.report_html;
      document.getElementById("rep-theme-sel").addEventListener("change", (e) => { state.reportTheme = e.target.value; renderReport(); });
    }
    elCtrl.querySelectorAll("[data-rsub]").forEach(b => b.addEventListener("click", () => { state.reportSub = b.dataset.rsub; renderReport(); }));
  }

  function renderCad() {
    const std = data.cad_standards[state.cadIdx];
    elTitle.textContent = "CAD Layer Standards — " + std.name; elSub.textContent = std.reference;
    elCtrl.innerHTML = data.cad_standards.map((s, i) => `<button class="btn ${i === state.cadIdx ? "active" : ""}" data-cidx="${i}">${esc(s.id)}</button>`).join("") +
      `<input class="search" id="cad-search" placeholder="Filter layer or role..." value="${esc(state.cadFilter)}">`;
    const q = state.cadFilter.trim().toLowerCase();
    const rows = std.layers.filter(l => !q || l.name.toLowerCase().includes(q) || l.role.toLowerCase().includes(q));
    elContent.innerHTML = `<div class="metrics"><div class="metric"><div class="k">DXF</div><div class="v">${esc(data.dxf_summary.acad_ver)}</div></div><div class="metric"><div class="k">$INSUNITS</div><div class="v">${data.dxf_summary.insunits} (ftUS)</div></div><div class="metric"><div class="k">$AUNITS</div><div class="v">${data.dxf_summary.aunits}</div></div><div class="metric"><div class="k">Layers</div><div class="v">${std.layers.length}</div></div></div>
      <div class="table-wrap"><table class="data"><thead><tr><th>Layer</th><th>Role</th><th>ACI</th><th>Linetype</th><th>Weight</th><th>Plot</th></tr></thead><tbody>` +
      rows.map(l => `<tr><td class="mono"><strong>${esc(l.name)}</strong></td><td class="mono">${esc(l.role)}</td><td class="mono"><span class="swatch" style="background:${ACI_HEX[l.aci_color] || "#444"}"></span>${l.aci_color}</td><td class="mono">${dashPreviewSvg(l.linetype)} ${esc(l.linetype)}</td><td class="mono">${(l.lineweight_100mm / 100).toFixed(2)} mm</td><td>${l.plottable ? '<span class="pill plot">Plot</span>' : '<span class="pill nplt">No-Plot</span>'}</td></tr>`).join("") +
      `</tbody></table></div><details><summary>Sample AC1015 DXF Header (${data.dxf_bytes.toLocaleString()} bytes)</summary><pre class="code">${esc(data.dxf_snippet)}</pre></details>`;
    elCtrl.querySelectorAll("[data-cidx]").forEach(b => b.addEventListener("click", () => { state.cadIdx = Number(b.dataset.cidx); renderCad(); }));
    const inp = document.getElementById("cad-search");
    inp.addEventListener("input", () => { state.cadFilter = inp.value; renderCad(); });
  }

  function renderProfiles() {
    const p = data.profiles[state.profIdx];
    elTitle.textContent = "Jurisdiction Profiles — " + p.id; elSub.textContent = p.authority; elCtrl.innerHTML = "";
    elContent.innerHTML = `<div class="prof-grid"><div class="prof-list">` + data.profiles.map((pr, i) => `<button class="prof-btn ${i === state.profIdx ? "active" : ""}" data-pidx="${i}"><div class="pid">${esc(pr.id)}</div><div class="pname">${esc(pr.name)}</div></button>`).join("") + `</div>
      <div class="card" style="padding:14px;"><h3 style="margin:0 0 8px;">Required Statements (${p.required_statements.length})</h3>` + p.required_statements.map(s => `<div class="stmt-box"><h4>${esc(s.heading)}</h4><pre>${esc(s.default_body)}</pre></div>`).join("") +
      `<h3 style="margin:12px 0 6px;">Default Notes</h3><ul style="margin:0 0 8px 18px;padding:0;">` + p.default_notes.map(n => `<li>${esc(n)}</li>`).join("") + `</ul></div></div>`;
    elContent.querySelectorAll("[data-pidx]").forEach(b => b.addEventListener("click", () => { state.profIdx = Number(b.dataset.pidx); renderProfiles(); }));
  }

  function render() {
    renderNav();
    if (state.tab === "sheets") renderSheets();
    else if (state.tab === "themes") renderThemesAndSemantics();
    else if (state.tab === "components") renderSpecimensView("Plat Drafting Components", "Live SVG specimens rendered directly by landsurvey-docs", data.plat_specimens);
    else if (state.tab === "report") renderReport();
    else if (state.tab === "cad") renderCad();
    else if (state.tab === "profiles") renderProfiles();
  }
  render();
})();
"##;
