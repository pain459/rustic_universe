import { mdToHtml, computeStats, extractOutline, lintMarkdown } from "../src/app.ts";

let passed = 0;
let failed = 0;

function assert(name: string, cond: boolean, detail?: string): void {
  if (cond) {
    passed++;
  } else {
    failed++;
    console.error(`  FAIL: ${name}${detail ? ` — ${detail}` : ""}`);
  }
}

function assertEq(name: string, actual: unknown, expected: unknown): void {
  const ok = JSON.stringify(actual) === JSON.stringify(expected);
  assert(name, ok, ok ? undefined : `expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`);
}

console.log("mdToHtml:");
assertEq("heading h1", mdToHtml("# Hello"), "<h1>Hello</h1>");
assertEq("heading h2", mdToHtml("## World"), "<h2>World</h2>");
assertEq("heading h6", mdToHtml("###### Deep"), "<h6>Deep</h6>");
assertEq("paragraph", mdToHtml("Hello world"), "<p>Hello world</p>");
assertEq("bold", mdToHtml("**bold**"), "<p><strong>bold</strong></p>");
assertEq("italic", mdToHtml("*italic*"), "<p><em>italic</em></p>");
assertEq("bold+italic", mdToHtml("***both***"), "<p><strong><em>both</em></strong></p>");
assertEq("inline code", mdToHtml("`code`"), "<p><code>code</code></p>");
assertEq("link", mdToHtml("[text](url)"), '<p><a href="url">text</a></p>');
assertEq("image", mdToHtml("![alt](img.png)"), '<p><img src="img.png" alt="alt" /></p>');
assertEq("code block", mdToHtml("```\nlet x = 1;\n```"), '<pre><code>let x = 1;</code></pre>');
assertEq("code block with lang", mdToHtml("```rust\nfn main() {}\n```"), '<pre><code class="language-rust">fn main() {}</code></pre>');
assertEq("unordered list", mdToHtml("- a\n- b"), "<ul>\n<li>a</li>\n<li>b</li>\n</ul>");
assertEq("ordered list", mdToHtml("1. a\n2. b"), "<ol>\n<li>a</li>\n<li>b</li>\n</ol>");
assertEq("blockquote", mdToHtml("> quote"), "<blockquote>quote</blockquote>");
assertEq("hr", mdToHtml("---"), "<hr />");
assertEq("hr alt", mdToHtml("***"), "<hr />");
assertEq("multiline paragraph", mdToHtml("line1\nline2"), "<p>line1<br />line2</p>");
assertEq("html escape", mdToHtml("<script>"), "<p>&lt;script&gt;</p>");
assertEq("empty", mdToHtml(""), "");
assertEq("blank lines", mdToHtml("a\n\nb"), "<p>a</p>\n<p>b</p>");

console.log("computeStats:");
const stats1 = computeStats("# Hello\n\nWorld **bold** [link](x)\n\n```\ncode\n```\n");
assertEq("words", stats1.words, 8);
assertEq("lines", stats1.lines, 8);
assertEq("h1 count", stats1.headings[1], 1);
assertEq("links", stats1.links, 1);
assertEq("code blocks", stats1.codeBlocks, 1);

const stats2 = computeStats("");
assertEq("empty words", stats2.words, 0);
assertEq("empty lines", stats2.lines, 1);

console.log("extractOutline:");
const outline = extractOutline("# A\n\n## B\n\n### C\n\n## D");
assertEq("outline count", outline.length, 4);
assertEq("outline[0]", outline[0], { level: 1, text: "A", line: 1 });
assertEq("outline[1]", outline[1], { level: 2, text: "B", line: 3 });
assertEq("outline[2]", outline[2], { level: 3, text: "C", line: 5 });
assertEq("outline[3]", outline[3], { level: 2, text: "D", line: 7 });

const outlineEmpty = extractOutline("no headings here");
assertEq("empty outline", outlineEmpty.length, 0);

const outlineCode = extractOutline("```\n# not a heading\n```\n# real");
assertEq("code block excluded", outlineCode.length, 1);
assertEq("code block heading text", outlineCode[0].text, "real");

console.log("lintMarkdown:");
const lint1 = lintMarkdown("#no space");
assert(lint1.some((i) => i.message.includes("Missing space")), "missing space detected");

const lint2 = lintMarkdown("- a\n* b");
assert(lint2.some((i) => i.message.includes("Inconsistent")), "inconsistent markers detected");

const lint3 = lintMarkdown("```\nunclosed");
assert(lint3.some((i) => i.message.includes("Unclosed code")), "unclosed code block detected");

const lint4 = lintMarkdown("**unclosed");
assert(lint4.some((i) => i.message.includes("Unclosed bold")), "unclosed bold detected");

const lint5 = lintMarkdown("a\n\n\n\nb");
assert(lint5.some((i) => i.message.includes("blank lines")), "multiple blank lines detected");

const lint6 = lintMarkdown("x".repeat(250));
assert(lint6.some((i) => i.message.includes("chars")), "long line detected");

const lint7 = lintMarkdown("# ok\n\n- a\n- b\n\n**bold** *italic* [link](x)\n");
assertEq("clean doc no issues", lint7.length, 0);

console.log(`\n${passed} passed, ${failed} failed`);
if (failed > 0) process.exit(1);
