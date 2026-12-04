// ─── Markdown Engine (TypeScript mirror of Rust calc) ────────────────────────

interface Stats {
  words: number;
  chars: number;
  lines: number;
  headings: Record<number, number>;
  links: number;
  codeBlocks: number;
}

interface OutlineItem {
  level: number;
  text: string;
  line: number;
}

interface LintIssue {
  line: number;
  message: string;
  severity: "warning" | "error";
}

function countWords(text: string): number {
  const trimmed = text.trim();
  if (trimmed === "") return 0;
  return trimmed.split(/\s+/).length;
}

function computeStats(md: string): Stats {
  const lines = md.split("\n");
  const headings: Record<number, number> = { 1: 0, 2: 0, 3: 0, 4: 0, 5: 0, 6: 0 };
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
    codeBlocks,
  };
}

function extractOutline(md: string): OutlineItem[] {
  const lines = md.split("\n");
  const items: OutlineItem[] = [];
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
        line: i + 1,
      });
    }
  }

  return items;
}

function lintMarkdown(md: string): LintIssue[] {
  const lines = md.split("\n");
  const issues: LintIssue[] = [];
  let inCodeBlock = false;
  const listMarkers: Set<string> = new Set();

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    const lineNum = i + 1;

    if (line.trimStart().startsWith("```")) {
      inCodeBlock = !inCodeBlock;
      continue;
    }
    if (inCodeBlock) continue;

    // Missing space after #
    const headingMatch = line.match(/^(#{1,6})(\S)/);
    if (headingMatch) {
      issues.push({
        line: lineNum,
        message: `Missing space after ${headingMatch[1]}`,
        severity: "warning",
      });
    }

    // Track list markers
    const listMatch = line.match(/^\s*([*-+])\s+/);
    if (listMatch) {
      listMarkers.add(listMatch[1]);
    }

    // Long lines
    if (line.length > 200) {
      issues.push({
        line: lineNum,
        message: `Line is ${line.length} chars (max 200)`,
        severity: "warning",
      });
    }

    // Multiple consecutive blank lines
    if (line === "" && i + 1 < lines.length && lines[i + 1] === "" && i + 2 < lines.length && lines[i + 2] === "") {
      issues.push({
        line: lineNum,
        message: "Multiple consecutive blank lines",
        severity: "warning",
      });
    }

    // Unclosed bold/italic (simple check: odd number of ** or *)
    const boldCount = (line.match(/\*\*/g) || []).length;
    if (boldCount % 2 !== 0) {
      issues.push({
        line: lineNum,
        message: "Unclosed bold (**)",
        severity: "warning",
      });
    }
  }

  // Inconsistent list markers
  if (listMarkers.size > 1) {
    issues.push({
      line: 1,
      message: `Inconsistent list markers: ${[...listMarkers].join(", ")}`,
      severity: "warning",
    });
  }

  // Unclosed code block
  if (inCodeBlock) {
    issues.push({
      line: lines.length,
      message: "Unclosed code block (```)",
      severity: "error",
    });
  }

  return issues;
}

// ─── Markdown → HTML ─────────────────────────────────────────────────────────

function escapeHtml(s: string): string {
  return s
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function inlineMd(text: string): string {
  let s = escapeHtml(text);

  // Images: ![alt](url)
  s = s.replace(/!\[([^\]]*)\]\(([^)]+)\)/g, '<img src="$2" alt="$1" />');
  // Links: [text](url)
  s = s.replace(/\[([^\]]+)\]\(([^)]+)\)/g, '<a href="$2">$1</a>');
  // Bold+italic: ***text***
  s = s.replace(/\*\*\*([^*]+)\*\*\*/g, "<strong><em>$1</em></strong>");
  // Bold: **text** or __text__
  s = s.replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>");
  s = s.replace(/__([^_]+)__/g, "<strong>$1</strong>");
  // Italic: *text* or _text_
  s = s.replace(/\*([^*]+)\*/g, "<em>$1</em>");
  s = s.replace(/_([^_]+)_/g, "<em>$1</em>");
  // Inline code: `code`
  s = s.replace(/`([^`]+)`/g, "<code>$1</code>");

  return s;
}

function mdToHtml(md: string): string {
  const lines = md.split("\n");
  const html: string[] = [];
  let i = 0;
  let inList = false;
  let listType = "";

  function closeList(): void {
    if (inList) {
      html.push(listType === "ul" ? "</ul>" : "</ol>");
      inList = false;
      listType = "";
    }
  }

  while (i < lines.length) {
    const line = lines[i];

    // Code block
    if (line.trimStart().startsWith("```")) {
      closeList();
      const lang = line.trim().slice(3);
      const codeLines: string[] = [];
      i++;
      while (i < lines.length && !lines[i].trimStart().startsWith("```")) {
        codeLines.push(lines[i]);
        i++;
      }
      i++; // skip closing ```
      const langAttr = lang ? ` class="language-${escapeHtml(lang)}"` : "";
      html.push(`<pre><code${langAttr}>${escapeHtml(codeLines.join("\n"))}</code></pre>`);
      continue;
    }

    // Heading
    const headingMatch = line.match(/^(#{1,6})\s+(.*)/);
    if (headingMatch) {
      closeList();
      const level = headingMatch[1].length;
      html.push(`<h${level}>${inlineMd(headingMatch[2])}</h${level}>`);
      i++;
      continue;
    }

    // Horizontal rule
    if (/^(\s*)(---+|\*\*\*+|___+)\s*$/.test(line)) {
      closeList();
      html.push("<hr />");
      i++;
      continue;
    }

    // Blockquote
    if (line.startsWith(">")) {
      closeList();
      const quoteLines: string[] = [];
      while (i < lines.length && lines[i].startsWith(">")) {
        quoteLines.push(lines[i].slice(1).trimStart());
        i++;
      }
      html.push(`<blockquote>${quoteLines.map((l) => inlineMd(l)).join("<br />")}</blockquote>`);
      continue;
    }

    // Unordered list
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

    // Ordered list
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

    // Blank line
    if (line.trim() === "") {
      closeList();
      i++;
      continue;
    }

    // Paragraph
    closeList();
    const paraLines: string[] = [];
    while (
      i < lines.length &&
      lines[i].trim() !== "" &&
      !lines[i].match(/^#{1,6}\s/) &&
      !lines[i].trimStart().startsWith("```") &&
      !lines[i].startsWith(">") &&
      !lines[i].match(/^\s*[-*+]\s+/) &&
      !lines[i].match(/^\s*\d+\.\s+/) &&
      !/^(\s*)(---+|\*\*\*+|___+)\s*$/.test(lines[i])
    ) {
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

// ─── UI ──────────────────────────────────────────────────────────────────────

const TOOLBAR_ACTIONS: Array<{ label: string; insert: string; title: string }> = [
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
  { label: "---", insert: "---", title: "Horizontal rule" },
];

function buildToolbar(toolbar: HTMLElement, editor: HTMLTextAreaElement): void {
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
      const replacement = action.insert.includes("**") && selected
        ? `**${selected}**`
        : action.insert.includes("*") && !action.insert.includes("**") && selected
          ? `*${selected}*`
          : action.insert;
      editor.value = editor.value.substring(0, start) + replacement + editor.value.substring(end);
      editor.focus();
      editor.selectionStart = start;
      editor.selectionEnd = start + replacement.length;
      editor.dispatchEvent(new Event("input"));
    });
    toolbar.appendChild(btn);
  }
}

function updatePreview(md: string, preview: HTMLElement, statusBar: HTMLElement): void {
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
      lintEl.innerHTML = '<span style="color:#56d364">✓ No issues</span>';
    } else {
      lintEl.innerHTML = issues
        .slice(0, 3)
        .map((iss) => `<span style="color:${iss.severity === "error" ? "#f85149" : "#ffbe5a"}">⚠ L${iss.line}: ${iss.message}</span>`)
        .join(" ");
    }
  }
}

function init(): void {
  const editor = document.getElementById("editor") as HTMLTextAreaElement;
  const preview = document.getElementById("preview") as HTMLElement;
  const toolbar = document.getElementById("toolbar") as HTMLElement;
  const statusBar = document.getElementById("status-bar") as HTMLElement;

  buildToolbar(toolbar, editor);

  editor.addEventListener("input", () => {
    updatePreview(editor.value, preview, statusBar);
  });

  // Tab key inserts spaces
  editor.addEventListener("keydown", (e) => {
    if (e.key === "Tab") {
      e.preventDefault();
      const start = editor.selectionStart;
      editor.value = editor.value.substring(0, start) + "  " + editor.value.substring(editor.selectionEnd);
      editor.selectionStart = editor.selectionEnd = start + 2;
      editor.dispatchEvent(new Event("input"));
    }
  });

  // Initial content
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

export { mdToHtml, computeStats, extractOutline, lintMarkdown, inlineMd };
