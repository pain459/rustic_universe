// src/app.ts
function countWords(text) {
  const trimmed = text.trim();
  if (trimmed === "") return 0;
  return trimmed.split(/\s+/).length;
}
function computeStats(md) {
  const lines = md.split("\n");
  const headings = { 1: 0, 2: 0, 3: 0, 4: 0, 5: 0, 6: 0 };
  let links = 0;
  let codeBlocks = 0;
  let inCodeBlock = false;
  for (const line of lines) {
    if (line.trimStart().startsWith("```")) {
      if (!inCodeBlock) {
        codeBlocks++;
        inCodeBlock = true;
      } else {
        inCodeBlock = false;
      }
      continue;
    }
    if (inCodeBlock) continue;
    const headingMatch = line.match(/^(#{1,6})\s+(.*)/);
    if (headingMatch) {
      const level = headingMatch[1].length;
      headings[level] = (headings[level] ?? 0) + 1;
    }
    const linkMatches = line.match(/\[([^\]]*)\]\(([^)]+)\)/g);
    if (linkMatches) links += linkMatches.length;
  }
  return {
    words: countWords(md),
    chars: md.length,
    lines: lines.length,
    headings,
    links,
    codeBlocks
  };
}
function extractOutline(md) {
  const lines = md.split("\n");
  const items = [];
  let inCodeBlock = false;
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    if (line.trimStart().startsWith("```")) {
      inCodeBlock = !inCodeBlock;
      continue;
    }
    if (inCodeBlock) continue;
    const match = line.match(/^(#{1,6})\s+(.*)/);
    if (match) {
      items.push({
        level: match[1].length,
        text: match[2].replace(/[*_`~]/g, ""),
        line: i + 1
      });
    }
  }
  return items;
}
function lintMarkdown(md) {
  const lines = md.split("\n");
  const issues = [];
  let inCodeBlock = false;
  const listMarkers = /* @__PURE__ */ new Set();
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    const lineNum = i + 1;
    if (line.trimStart().startsWith("```")) {
      inCodeBlock = !inCodeBlock;
      continue;
    }
    if (inCodeBlock) continue;
    const headingMatch = line.match(/^(#{1,6})(\S)/);
    if (headingMatch) {
      issues.push({
        line: lineNum,
        message: `Missing space after ${headingMatch[1]}`,
        severity: "warning"
      });
    }
    const listMatch = line.match(/^\s*([*-+])\s+/);
    if (listMatch) {
      listMarkers.add(listMatch[1]);
    }
    if (line.length > 200) {
      issues.push({
        line: lineNum,
        message: `Line is ${line.length} chars (max 200)`,
        severity: "warning"
      });
    }
    if (line === "" && i + 1 < lines.length && lines[i + 1] === "" && i + 2 < lines.length && lines[i + 2] === "") {
      issues.push({
        line: lineNum,
        message: "Multiple consecutive blank lines",
        severity: "warning"
      });
    }
    const boldCount = (line.match(/\*\*/g) || []).length;
    if (boldCount % 2 !== 0) {
      issues.push({
        line: lineNum,
        message: "Unclosed bold (**)",
        severity: "warning"
      });
    }
  }
  if (listMarkers.size > 1) {
    issues.push({
      line: 1,
      message: `Inconsistent list markers: ${[...listMarkers].join(", ")}`,
      severity: "warning"
    });
  }
  if (inCodeBlock) {
    issues.push({
      line: lines.length,
      message: "Unclosed code block (```)",
      severity: "error"
    });
  }
  return issues;
}
function escapeHtml(s) {
  return s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
}
function inlineMd(text) {
  let s = escapeHtml(text);
  s = s.replace(/!\[([^\]]*)\]\(([^)]+)\)/g, '<img src="$2" alt="$1" />');
  s = s.replace(/\[([^\]]+)\]\(([^)]+)\)/g, '<a href="$2">$1</a>');
  s = s.replace(/\*\*\*([^*]+)\*\*\*/g, "<strong><em>$1</em></strong>");
  s = s.replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>");
  s = s.replace(/__([^_]+)__/g, "<strong>$1</strong>");
  s = s.replace(/\*([^*]+)\*/g, "<em>$1</em>");
  s = s.replace(/_([^_]+)_/g, "<em>$1</em>");
  s = s.replace(/`([^`]+)`/g, "<code>$1</code>");
  return s;
}
function mdToHtml(md) {
  const lines = md.split("\n");
  const html = [];
  let i = 0;
  let inList = false;
  let listType = "";
  function closeList() {
    if (inList) {
      html.push(listType === "ul" ? "</ul>" : "</ol>");
      inList = false;
      listType = "";
    }
  }
  while (i < lines.length) {
    const line = lines[i];
    if (line.trimStart().startsWith("```")) {
      closeList();
      const lang = line.trim().slice(3);
      const codeLines = [];
      i++;
      while (i < lines.length && !lines[i].trimStart().startsWith("```")) {
        codeLines.push(lines[i]);
        i++;
      }
      i++;
      const langAttr = lang ? ` class="language-${escapeHtml(lang)}"` : "";
      html.push(`<pre><code${langAttr}>${escapeHtml(codeLines.join("\n"))}</code></pre>`);
      continue;
    }
    const headingMatch = line.match(/^(#{1,6})\s+(.*)/);
    if (headingMatch) {
      closeList();
      const level = headingMatch[1].length;
      html.push(`<h${level}>${inlineMd(headingMatch[2])}</h${level}>`);
      i++;
      continue;
    }
    if (/^(\s*)(---+|\*\*\*+|___+)\s*$/.test(line)) {
      closeList();
      html.push("<hr />");
      i++;
      continue;
    }
    if (line.startsWith(">")) {
      closeList();
      const quoteLines = [];
      while (i < lines.length && lines[i].startsWith(">")) {
        quoteLines.push(lines[i].slice(1).trimStart());
        i++;
      }
      html.push(`<blockquote>${quoteLines.map((l) => inlineMd(l)).join("<br />")}</blockquote>`);
      continue;
    }
    const ulMatch = line.match(/^\s*[-*+]\s+(.*)/);
    if (ulMatch) {
      if (!inList || listType !== "ul") {
        closeList();
        html.push("<ul>");
        inList = true;
        listType = "ul";
      }
      html.push(`<li>${inlineMd(ulMatch[1])}</li>`);
      i++;
      continue;
    }
    const olMatch = line.match(/^\s*\d+\.\s+(.*)/);
    if (olMatch) {
      if (!inList || listType !== "ol") {
        closeList();
        html.push("<ol>");
        inList = true;
        listType = "ol";
      }
      html.push(`<li>${inlineMd(olMatch[1])}</li>`);
      i++;
      continue;
    }
    if (line.trim() === "") {
      closeList();
      i++;
      continue;
    }
    closeList();
    const paraLines = [];
    while (i < lines.length && lines[i].trim() !== "" && !lines[i].match(/^#{1,6}\s/) && !lines[i].trimStart().startsWith("```") && !lines[i].startsWith(">") && !lines[i].match(/^\s*[-*+]\s+/) && !lines[i].match(/^\s*\d+\.\s+/) && !/^(\s*)(---+|\*\*\*+|___+)\s*$/.test(lines[i])) {
      paraLines.push(lines[i]);
      i++;
    }
    if (paraLines.length > 0) {
      html.push(`<p>${paraLines.map((l) => inlineMd(l)).join("<br />")}</p>`);
    }
  }
  closeList();
  return html.join("\n");
}
var TOOLBAR_ACTIONS = [
  { label: "B", insert: "**bold**", title: "Bold" },
  { label: "I", insert: "*italic*", title: "Italic" },
  { label: "H1", insert: "# Heading", title: "Heading 1" },
  { label: "H2", insert: "## Heading", title: "Heading 2" },
  { label: "H3", insert: "### Heading", title: "Heading 3" },
  { label: "", insert: "", title: "" },
  { label: "`code`", insert: "`code`", title: "Inline code" },
  { label: "```", insert: "```\ncode\n```", title: "Code block" },
  { label: "", insert: "", title: "" },
  { label: "[link]", insert: "[text](url)", title: "Link" },
  { label: "![img]", insert: "![alt](url)", title: "Image" },
  { label: "> quote", insert: "> quote", title: "Blockquote" },
  { label: "", insert: "", title: "" },
  { label: "- list", insert: "- item", title: "Unordered list" },
  { label: "1. list", insert: "1. item", title: "Ordered list" },
  { label: "---", insert: "---", title: "Horizontal rule" }
];
function buildToolbar(toolbar, editor) {
  for (const action of TOOLBAR_ACTIONS) {
    if (action.insert === "") {
      const sep = document.createElement("div");
      sep.className = "sep";
      toolbar.appendChild(sep);
      continue;
    }
    const btn = document.createElement("button");
    btn.textContent = action.label;
    btn.title = action.title;
    btn.addEventListener("click", () => {
      const start = editor.selectionStart;
      const end = editor.selectionEnd;
      const selected = editor.value.substring(start, end);
      const insert = selected ? selected : action.insert.replace(/\*\*/g, "").replace(/\*/g, "").replace(/`/g, "").replace(/\[.*?\]\(.*?\)/g, "text").replace(/!\[.*?\]\(.*?\)/g, "alt");
      const replacement = action.insert.includes("**") && selected ? `**${selected}**` : action.insert.includes("*") && !action.insert.includes("**") && selected ? `*${selected}*` : action.insert;
      editor.value = editor.value.substring(0, start) + replacement + editor.value.substring(end);
      editor.focus();
      editor.selectionStart = start;
      editor.selectionEnd = start + replacement.length;
      editor.dispatchEvent(new Event("input"));
    });
    toolbar.appendChild(btn);
  }
}
function updatePreview(md, preview, statusBar) {
  preview.innerHTML = mdToHtml(md);
  const stats = computeStats(md);
  const headingCount = Object.values(stats.headings).reduce((a, b) => a + b, 0);
  statusBar.innerHTML = `
    <div>
      <span>${stats.words} words</span>
      <span>${stats.chars} chars</span>
      <span>${stats.lines} lines</span>
      <span>${headingCount} headings</span>
      <span>${stats.links} links</span>
      <span>${stats.codeBlocks} code blocks</span>
    </div>
    <div id="lint-issues"></div>
  `;
  const issues = lintMarkdown(md);
  const lintEl = statusBar.querySelector("#lint-issues");
  if (lintEl) {
    if (issues.length === 0) {
      lintEl.innerHTML = '<span style="color:#56d364">\u2713 No issues</span>';
    } else {
      lintEl.innerHTML = issues.slice(0, 3).map((iss) => `<span style="color:${iss.severity === "error" ? "#f85149" : "#ffbe5a"}">\u26A0 L${iss.line}: ${iss.message}</span>`).join(" ");
    }
  }
}
function init() {
  const editor = document.getElementById("editor");
  const preview = document.getElementById("preview");
  const toolbar = document.getElementById("toolbar");
  const statusBar = document.getElementById("status-bar");
  buildToolbar(toolbar, editor);
  editor.addEventListener("input", () => {
    updatePreview(editor.value, preview, statusBar);
  });
  editor.addEventListener("keydown", (e) => {
    if (e.key === "Tab") {
      e.preventDefault();
      const start = editor.selectionStart;
      editor.value = editor.value.substring(0, start) + "  " + editor.value.substring(editor.selectionEnd);
      editor.selectionStart = editor.selectionEnd = start + 2;
      editor.dispatchEvent(new Event("input"));
    }
  });
  editor.value = `# Welcome to Markdown Editor

Type markdown on the **left** and see the *live preview* on the right.

## Features

- Live preview as you type
- Word/character/line counts
- Heading, link, and code block statistics
- Lint warnings for common issues
- Toolbar for quick formatting

## Code Example

\`\`\`rust
fn main() {
    println!("Hello, world!");
}
\`\`\`

> This is a blockquote. It supports *inline formatting* too.

1. Ordered lists work
2. And they maintain order
3. Just like this

---

[Visit the docs](https://example.com) for more information.
`;
  updatePreview(editor.value, preview, statusBar);
}
if (typeof document !== "undefined") {
  document.addEventListener("DOMContentLoaded", init);
}
export {
  computeStats,
  extractOutline,
  inlineMd,
  lintMarkdown,
  mdToHtml
};
