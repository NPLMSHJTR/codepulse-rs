/**
 * codepulse-rs Offline WebAssembly Polyglot Auditor Bridge
 */

const SKIP_SEGMENTS = new Set(["node_modules", ".git", "target", "dist", "build", ".venv", "__pycache__", "vendor"]);

const DEMO_REPO = [
  {
    path: "src/engine.rs",
    source: `/* Core streaming scheduler /* nested comment */ */
// TODO: add SIMD acceleration for batch frames
pub fn dispatch(jobs: &[u32], limit: u32) -> u32 {
    let mut active = 0;
    for &job in jobs {
        if job == 0 || job > limit {
            continue;
        }
        match job % 3 {
            0 => active += 1,
            1 if active < 8 => active += 2,
            _ => active += 1,
        }
    }
    active
}
`,
  },
  {
    path: "ml/pipeline.py",
    source: `"""
Feature normalization pipeline
FIXME: handle NaN columns before scaling
"""

def normalize_batch(rows, clip=3.0):
    out = []
    for row in rows:
        if not row:
            continue
        elif len(row) == 1:
            out.append(row)
        else:
            out.append([min(max(v, -clip), clip) for v in row])
    return out
`,
  },
  {
    path: "service/router.ts",
    source: `// HTTP Request Router
export function routeRequest(method: string, path: string, auth: boolean): number {
  if (!auth && path.startsWith("/admin")) {
    return 401;
  }
  // HACK: temporary legacy redirect until v2 launch
  if (method === "GET" && (path === "/" || path === "/health")) {
    return 200;
  }
  switch (method) {
    case "POST":
      return path === "/items" ? 201 : 404;
    case "DELETE":
      return 204;
    default:
      return 405;
  }
}
`,
  },
  {
    path: "cmd/worker.go",
    source: `package main

// TODO: expose Prometheus metrics endpoint
func retryPolicy(attempt int, transient bool) bool {
	if attempt >= 5 || !transient {
		return false
	}
	for i := 0; i < attempt; i++ {
		if i > 2 {
			return true
		}
	}
	return true
}
`,
  },
  {
    path: "Dockerfile",
    source: `# Multi-stage slim production image
FROM rust:1.85-slim AS builder
WORKDIR /app
COPY . .
RUN cargo build --release
`,
  },
];

const encoder = new TextEncoder();
const decoder = new TextDecoder("utf-8");

const teleLoc = document.getElementById("tele-loc");
const teleGrade = document.getElementById("tele-grade");
const teleMs = document.getElementById("tele-ms");
const badgePreview = document.getElementById("badge-preview");
const langBar = document.getElementById("lang-bar");
const langTbody = document.getElementById("lang-tbody");
const hotspotsList = document.getElementById("hotspots-list");
const debtList = document.getElementById("debt-list");
const debtBadge = document.getElementById("debt-badge");
const snippetName = document.getElementById("snippet-name");
const snippetCode = document.getElementById("snippet-code");

const state = { wasm: null, cp: 0, lastSvg: "", lastMd: "" };

function readOut() {
  const ptr = state.wasm.cp_output_ptr(state.cp);
  const len = state.wasm.cp_output_len(state.cp);
  return decoder.decode(new Uint8Array(state.wasm.memory.buffer, ptr, len));
}

function pushFile(path, text) {
  const pb = encoder.encode(path);
  const sb = encoder.encode(text);
  const pPtr = state.wasm.cp_alloc_path(state.cp, pb.length);
  new Uint8Array(state.wasm.memory.buffer, pPtr, pb.length).set(pb);
  const sPtr = state.wasm.cp_alloc_source(state.cp, sb.length);
  new Uint8Array(state.wasm.memory.buffer, sPtr, sb.length).set(sb);
  return state.wasm.cp_push_file(state.cp);
}

function renderReport(elapsedMs) {
  state.wasm.cp_build_report(state.cp, 0);
  const data = JSON.parse(readOut());
  state.wasm.cp_build_report(state.cp, 1);
  state.lastMd = readOut();
  state.wasm.cp_build_report(state.cp, 2);
  state.lastSvg = readOut();

  teleLoc.textContent = `${data.total_code.toLocaleString()} LOC · ${data.total_files} 文件`;
  teleGrade.textContent = `Max CC ${data.max_complexity} · Grade ${data.overall_grade}`;
  teleMs.textContent = `${elapsedMs.toFixed(2)} ms`;
  badgePreview.innerHTML = state.lastSvg;

  // Language bar
  langBar.innerHTML = "";
  const total = Math.max(1, data.total_code);
  for (const l of data.languages) {
    const seg = document.createElement("div");
    seg.style.width = `${Math.max(1.5, (l.code / total) * 100)}%`;
    seg.style.background = l.color;
    seg.title = `${l.language}: ${l.code} LOC`;
    langBar.appendChild(seg);
  }

  // Language breakdown table
  langTbody.innerHTML = "";
  for (const l of data.languages) {
    const tr = document.createElement("tr");
    tr.innerHTML = `
      <td><span class="lang-dot" style="background:${l.color}"></span>${l.language}</td>
      <td>${l.files}</td>
      <td>${l.code.toLocaleString()}</td>
      <td>${l.comments.toLocaleString()}</td>
      <td>${l.blanks.toLocaleString()}</td>
      <td>${l.max_cc}</td>
      <td>${l.avg_cc}</td>
      <td><span class="grade-pill grade-${l.grade}">${l.grade}</span></td>
    `;
    langTbody.appendChild(tr);
  }

  // Hotspots
  hotspotsList.innerHTML = "";
  for (const h of data.hotspots) {
    if (h.cc === 0) continue;
    const div = document.createElement("div");
    div.className = "row-item";
    div.innerHTML = `
      <span><span class="grade-pill grade-${h.grade}">${h.grade}</span> <code class="mono" style="margin-left:6px;">${h.path}</code></span>
      <span class="mono" style="color:#94a3b8;">CC=${h.cc} · ${h.code} LOC</span>
    `;
    hotspotsList.appendChild(div);
  }

  // Tech debt
  debtBadge.textContent = `${data.debt.length} items`;
  debtList.innerHTML = "";
  if (data.debt.length === 0) {
    debtList.innerHTML = `<div class="row-item" style="color:#34d399;">✅ 未发现 TODO / FIXME / HACK 技术债标记</div>`;
  } else {
    for (const d of data.debt) {
      const div = document.createElement("div");
      div.className = "row-item";
      div.innerHTML = `
        <span><strong class="mono" style="color:#fbbf24;">[${d.tag}]</strong> <span class="mono" style="color:#93c5fd;">${d.file}:${d.line}</span></span>
        <span style="color:#cbd5e1;">${d.text}</span>
      `;
      debtList.appendChild(div);
    }
  }
}

function analyzeDemoRepo() {
  if (!state.wasm) return;
  const t0 = performance.now();
  state.wasm.cp_reset(state.cp);
  for (const f of DEMO_REPO) pushFile(f.path, f.source);
  renderReport(performance.now() - t0);
}

document.getElementById("btn-demo-repo").addEventListener("click", analyzeDemoRepo);

document.getElementById("btn-analyze-snippet").addEventListener("click", () => {
  if (!state.wasm) return;
  const t0 = performance.now();
  state.wasm.cp_reset(state.cp);
  pushFile(snippetName.value.trim() || "snippet.rs", snippetCode.value);
  renderReport(performance.now() - t0);
});

document.getElementById("folder-input").addEventListener("change", async (ev) => {
  const files = Array.from(ev.target.files || []);
  if (!files.length || !state.wasm) return;
  const t0 = performance.now();
  state.wasm.cp_reset(state.cp);
  for (const file of files) {
    const rel = file.webkitRelativePath || file.name;
    if (rel.split("/").some((seg) => SKIP_SEGMENTS.has(seg))) continue;
    if (file.size > 2 * 1024 * 1024) continue;
    try {
      const txt = await file.text();
      if (!txt.includes("\u0000")) pushFile(rel, txt);
    } catch {
      // Skip unreadable file
    }
  }
  renderReport(performance.now() - t0);
});

document.getElementById("btn-copy-md").addEventListener("click", async () => {
  if (!state.lastMd) return;
  await navigator.clipboard.writeText(state.lastMd);
  const btn = document.getElementById("btn-copy-md");
  btn.textContent = "✅ 已复制 Markdown";
  setTimeout(() => { btn.textContent = "📋 复制 Markdown 报告"; }, 1800);
});

document.getElementById("btn-dl-svg").addEventListener("click", () => {
  if (!state.lastSvg) return;
  const blob = new Blob([state.lastSvg], { type: "image/svg+xml" });
  const a = document.createElement("a");
  a.download = "codepulse-badge.svg";
  a.href = URL.createObjectURL(blob);
  a.click();
});

async function init() {
  snippetCode.value = DEMO_REPO[2].source;
  const resp = await fetch("./codepulse.wasm");
  if (!resp.ok) throw new Error(`HTTP ${resp.status} loading codepulse.wasm`);
  let inst;
  if (WebAssembly.instantiateStreaming) {
    try {
      inst = await WebAssembly.instantiateStreaming(resp.clone(), {});
    } catch {
      inst = await WebAssembly.instantiate(await resp.arrayBuffer(), {});
    }
  } else {
    inst = await WebAssembly.instantiate(await resp.arrayBuffer(), {});
  }
  state.wasm = inst.instance.exports;
  state.cp = state.wasm.cp_create();
  analyzeDemoRepo();
}

init().catch((err) => {
  teleLoc.textContent = `WASM Error: ${err.message}`;
});
