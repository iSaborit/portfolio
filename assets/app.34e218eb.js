const body = document.body;
const i18n = JSON.parse(body.dataset.i18n || "{}");
const langs = JSON.parse(body.dataset.langs || "[]");
const searchIndexUrl = body.dataset.searchIndex || "";
const wasmUrl = body.dataset.wasmUrl || "";

// ---------------------------------------------------------------------------
// 1. Theme Toggle (Rosé Pine Dark <-> Rosé Pine Dawn)
// ---------------------------------------------------------------------------
function toggleTheme() {
  const current = document.documentElement.getAttribute("data-theme") || "dark";
  const next = current === "dark" ? "dawn" : "dark";
  document.documentElement.setAttribute("data-theme", next);
  try {
    localStorage.setItem("theme", next);
  } catch (_) {}
}

document.getElementById("theme-toggle")?.addEventListener("click", toggleTheme);

// ---------------------------------------------------------------------------
// 2. Copy Email, Copy Code Blocks & Print CV
// ---------------------------------------------------------------------------
document.querySelectorAll("[data-copy-email]").forEach((btn) => {
  btn.addEventListener("click", async () => {
    const email = btn.getAttribute("data-copy-email");
    if (!email) return;
    const original = btn.textContent;
    try {
      await navigator.clipboard.writeText(email);
      btn.textContent = i18n.copied || "Copied!";
      setTimeout(() => {
        btn.textContent = original;
      }, 1800);
    } catch (_) {}
  });
});

document.querySelectorAll("[data-copy-code]").forEach((btn) => {
  btn.addEventListener("click", async () => {
    const pre = btn.closest(".code-block")?.querySelector("pre");
    if (!pre) return;
    try {
      await navigator.clipboard.writeText(pre.textContent || "");
      btn.textContent = i18n.codeCopied || "Copied";
      setTimeout(() => {
        btn.textContent = i18n.copyCode || "Copy";
      }, 1600);
    } catch (_) {}
  });
});

document.getElementById("print-cv")?.addEventListener("click", () => window.print());

// ---------------------------------------------------------------------------
// 3. Reading Progress Bar (Articles)
// ---------------------------------------------------------------------------
const progressBar = document.getElementById("reading-progress");
if (progressBar) {
  const updateProgress = () => {
    const doc = document.documentElement;
    const scrollable = doc.scrollHeight - doc.clientHeight;
    const pct = scrollable > 0 ? Math.min(100, (window.scrollY / scrollable) * 100) : 0;
    progressBar.style.width = `${pct}%`;
  };
  window.addEventListener("scroll", updateProgress, { passive: true });
  updateProgress();
}

// ---------------------------------------------------------------------------
// 4. Command Palette (⌘K / Ctrl+K) powered by Rust/WASM SearchEngine
// ---------------------------------------------------------------------------
const backdrop = document.getElementById("palette-backdrop");
const input = document.getElementById("palette-input");
const resultsEl = document.getElementById("palette-results");

let searchEngine = null;
let fallbackItems = null;
let loadPromise = null;
let flatEntries = [];
let selectedIndex = 0;

function builtInActions() {
  const actions = [
    {
      title: i18n.actionToggleTheme || "Toggle Dark / Light Theme",
      description: "Rosé Pine Dark ↔ Dawn",
      kind: "action",
      run: () => {
        toggleTheme();
        closePalette();
      },
    },
    {
      title: i18n.actionCopyEmail || "Copy Email",
      description: i18n.email || "",
      kind: "action",
      run: async () => {
        if (i18n.email) {
          try {
            await navigator.clipboard.writeText(i18n.email);
          } catch (_) {}
        }
        closePalette();
      },
    },
    {
      title: i18n.actionPrintCv || "Open & Print CV",
      description: "PDF",
      kind: "action",
      run: () => {
        if (window.location.pathname.endsWith("/cv/")) {
          closePalette();
          window.print();
        } else if (i18n.cvUrl) {
          window.location.href = i18n.cvUrl;
        }
      },
    },
  ];

  for (const lang of langs) {
    actions.push({
      title: `${i18n.actionSwitchLang || "Switch language to"} ${lang.name}`,
      description: lang.code.toUpperCase(),
      kind: "action",
      run: () => {
        window.location.href = lang.url;
      },
    });
  }
  return actions;
}

async function ensureSearchLoaded() {
  if (searchEngine || fallbackItems) return;
  if (!loadPromise) {
    loadPromise = (async () => {
      const resp = await fetch(searchIndexUrl);
      const rawJson = await resp.text();
      fallbackItems = JSON.parse(rawJson);

      if (wasmUrl) {
        try {
          const mod = await import(wasmUrl);
          await mod.default();
          searchEngine = new mod.SearchEngine(rawJson);
        } catch (_) {
          // Graceful JS fallback if WASM fails to load
        }
      }
    })();
  }
  await loadPromise;
}

function queryItems(q) {
  let contentHits = [];
  if (searchEngine) {
    contentHits = JSON.parse(searchEngine.search(q, 10));
  } else if (fallbackItems) {
    const needle = q.trim().toLowerCase();
    contentHits = !needle
      ? fallbackItems.slice(0, 8)
      : fallbackItems
          .filter((item) => {
            const hay = `${item.title} ${item.description} ${(item.tags || []).join(" ")}`.toLowerCase();
            return needle.split(/\s+/).every((t) => hay.includes(t));
          })
          .slice(0, 10);
  }

  const needle = q.trim().toLowerCase();
  const actions = builtInActions().filter((a) => {
    if (!needle) return true;
    return `${a.title} ${a.description}`.toLowerCase().includes(needle);
  });

  return [...contentHits, ...actions];
}

function renderResults(q) {
  if (!resultsEl) return;
  flatEntries = queryItems(q);
  selectedIndex = 0;

  if (flatEntries.length === 0) {
    resultsEl.innerHTML = `<div class="palette-empty">${i18n.noResults || "No results."}</div>`;
    return;
  }

  const groupNames = {
    page: i18n.groupPages || "Pages",
    project: i18n.groupProjects || "Projects",
    blog: i18n.groupBlog || "Writing",
    action: i18n.groupActions || "Actions",
  };

  let html = "";
  let lastKind = "";
  flatEntries.forEach((item, idx) => {
    if (item.kind !== lastKind) {
      html += `<div class="palette-group-label">${groupNames[item.kind] || item.kind}</div>`;
      lastKind = item.kind;
    }
    html += `
      <button type="button" class="palette-item" role="option" data-idx="${idx}" aria-selected="${idx === 0}">
        <span>
          <span class="palette-item-title">${escapeHtml(item.title)}</span>
          <span class="palette-item-desc">${escapeHtml(item.description || "")}</span>
        </span>
        <span class="palette-item-kind">${escapeHtml(item.kind)}</span>
      </button>`;
  });
  resultsEl.innerHTML = html;

  resultsEl.querySelectorAll(".palette-item").forEach((el) => {
    el.addEventListener("click", () => {
      const idx = Number(el.getAttribute("data-idx"));
      activateEntry(idx);
    });
  });
}

function escapeHtml(s) {
  return String(s)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function updateSelection() {
  if (!resultsEl) return;
  resultsEl.querySelectorAll(".palette-item").forEach((el, idx) => {
    el.setAttribute("aria-selected", String(idx === selectedIndex));
    if (idx === selectedIndex) {
      el.scrollIntoView({ block: "nearest" });
    }
  });
}

function activateEntry(idx) {
  const entry = flatEntries[idx];
  if (!entry) return;
  if (typeof entry.run === "function") {
    entry.run();
  } else if (entry.url) {
    window.location.href = entry.url;
  }
}

async function openPalette() {
  if (!backdrop || !input) return;
  backdrop.hidden = false;
  input.value = "";
  input.focus();
  await ensureSearchLoaded();
  renderResults("");
}

function closePalette() {
  if (!backdrop) return;
  backdrop.hidden = true;
}

document.getElementById("open-palette")?.addEventListener("click", openPalette);
backdrop?.addEventListener("click", (e) => {
  if (e.target === backdrop) closePalette();
});

input?.addEventListener("input", () => renderResults(input.value));

document.addEventListener("keydown", (e) => {
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
    e.preventDefault();
    if (backdrop?.hidden) openPalette();
    else closePalette();
    return;
  }

  if (backdrop && !backdrop.hidden) {
    if (e.key === "Escape") {
      e.preventDefault();
      closePalette();
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      if (flatEntries.length > 0) {
        selectedIndex = (selectedIndex + 1) % flatEntries.length;
        updateSelection();
      }
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      if (flatEntries.length > 0) {
        selectedIndex = (selectedIndex - 1 + flatEntries.length) % flatEntries.length;
        updateSelection();
      }
    } else if (e.key === "Enter") {
      e.preventDefault();
      activateEntry(selectedIndex);
    }
  }
});
