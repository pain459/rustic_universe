//! Markdown editor engine: parser, statistics, outline, and lint.
//!
//! Zero-dependency, pure Rust. Mirrors the TypeScript engine in
//! `web/src/app.ts` so the web UI works without a Rust backend.

use std::fmt::Write;

// ─── Types ───────────────────────────────────────────────────────────────────

/// Statistics about a markdown document.
#[derive(Debug, Clone, Default)]
pub struct Stats {
    pub words: usize,
    pub chars: usize,
    pub lines: usize,
    /// Heading counts by level (index 0 = H1, index 5 = H6).
    pub headings: [usize; 6],
    pub links: usize,
    pub code_blocks: usize,
}

/// A single heading in the document outline.
#[derive(Debug, Clone)]
pub struct OutlineItem {
    pub level: usize,
    pub text: String,
    pub line: usize,
}

/// Severity of a lint issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Warning,
    Error,
}

/// A lint issue found in the document.
#[derive(Debug, Clone)]
pub struct LintIssue {
    pub line: usize,
    pub message: String,
    pub severity: Severity,
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Count `#` characters at the start of a line. Returns 0 if no `#`.
fn count_hashes(line: &str) -> usize {
    line.chars().take_while(|c| *c == '#').count()
}

fn is_hr(line: &str) -> bool {
    let t = line.trim();
    if t.len() < 3 {
        return false;
    }
    let chars: Vec<char> = t.chars().collect();
    let first = chars[0];
    if first != '-' && first != '*' && first != '_' {
        return false;
    }
    chars.iter().all(|&c| c == first)
}

fn match_ul_item(trimmed: &str) -> Option<&str> {
    let bytes = trimmed.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let first = bytes[0] as char;
    if (first == '-' || first == '*' || first == '+')
        && bytes.len() > 1
        && bytes[1] == b' '
    {
        Some(&trimmed[2..])
    } else {
        None
    }
}

fn match_ol_item(trimmed: &str) -> Option<&str> {
    let bytes = trimmed.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 || i >= bytes.len() {
        return None;
    }
    if (bytes[i] == b'.' || bytes[i] == b')') && i + 1 < bytes.len() && bytes[i + 1] == b' ' {
        Some(&trimmed[i + 2..])
    } else {
        None
    }
}

// ─── Inline Markdown ─────────────────────────────────────────────────────────

/// Process inline markdown: images, links, bold+italic, bold, italic, code.
fn inline_md(text: &str) -> String {
    let escaped = escape_html(text);
    let chars: Vec<char> = escaped.chars().collect();
    let n = chars.len();
    let mut out = String::with_capacity(n);
    let mut i = 0;

    while i < n {
        // Image: ![alt](url)
        if chars[i] == '!'
            && i + 1 < n
            && chars[i + 1] == '['
        {
            if let Some(close_bracket) = find_char(&chars, i + 2, ']') {
                if close_bracket + 1 < n && chars[close_bracket + 1] == '(' {
                    if let Some(close_paren) = find_char(&chars, close_bracket + 2, ')') {
                        let alt: String = chars[i + 2..close_bracket].iter().collect();
                        let url: String = chars[close_bracket + 2..close_paren].iter().collect();
                        let _ = write!(out, "<img src=\"{url}\" alt=\"{alt}\" />");
                        i = close_paren + 1;
                        continue;
                    }
                }
            }
        }

        // Link: [text](url)
        if chars[i] == '[' {
            if let Some(close_bracket) = find_char(&chars, i + 1, ']') {
                if close_bracket + 1 < n && chars[close_bracket + 1] == '(' {
                    if let Some(close_paren) = find_char(&chars, close_bracket + 2, ')') {
                        let link_text: String = chars[i + 1..close_bracket].iter().collect();
                        let url: String = chars[close_bracket + 2..close_paren].iter().collect();
                        let _ = write!(out, "<a href=\"{url}\">{link_text}</a>");
                        i = close_paren + 1;
                        continue;
                    }
                }
            }
        }

        // Bold+italic: ***text***
        if chars[i] == '*'
            && i + 2 < n
            && chars[i + 1] == '*'
            && chars[i + 2] == '*'
        {
            if let Some(end) = find_seq(&chars, i + 3, &['*', '*', '*']) {
                let text: String = chars[i + 3..end].iter().collect();
                let _ = write!(out, "<strong><em>{text}</em></strong>");
                i = end + 3;
                continue;
            }
        }

        // Bold: **text**
        if chars[i] == '*' && i + 1 < n && chars[i + 1] == '*' {
            if let Some(end) = find_seq(&chars, i + 2, &['*', '*']) {
                let text: String = chars[i + 2..end].iter().collect();
                let _ = write!(out, "<strong>{text}</strong>");
                i = end + 2;
                continue;
            }
        }

        // Italic: *text*
        if chars[i] == '*' {
            if let Some(end) = find_char(&chars, i + 1, '*') {
                let text: String = chars[i + 1..end].iter().collect();
                let _ = write!(out, "<em>{text}</em>");
                i = end + 1;
                continue;
            }
        }

        // Inline code: `code`
        if chars[i] == '`' {
            if let Some(end) = find_char(&chars, i + 1, '`') {
                let code: String = chars[i + 1..end].iter().collect();
                let _ = write!(out, "<code>{code}</code>");
                i = end + 1;
                continue;
            }
        }

        out.push(chars[i]);
        i += 1;
    }

    out
}

fn find_char(chars: &[char], start: usize, target: char) -> Option<usize> {
    (start..chars.len()).find(|&i| chars[i] == target)
}

fn find_seq(chars: &[char], start: usize, seq: &[char]) -> Option<usize> {
    if seq.is_empty() {
        return Some(start);
    }
    for i in start..=chars.len().saturating_sub(seq.len()) {
        let mut match_found = true;
        for (j, &sc) in seq.iter().enumerate() {
            if chars[i + j] != sc {
                match_found = false;
                break;
            }
        }
        if match_found {
            return Some(i);
        }
    }
    None
}

// ─── Markdown → HTML ─────────────────────────────────────────────────────────

/// Convert markdown to HTML.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn md_to_html(md: &str) -> String {
    if md.is_empty() {
        return String::new();
    }

    let lines: Vec<&str> = md.split('\n').collect();
    let mut html: Vec<String> = Vec::new();
    let mut i = 0;
    let mut in_list = false;
    let mut list_type = String::new();

    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim_start();

        // Code block
        if let Some(stripped) = trimmed.strip_prefix("```") {
            close_list(&mut html, &mut in_list, &mut list_type);
            let lang = stripped.trim();
            let mut code_lines: Vec<&str> = Vec::new();
            i += 1;
            while i < lines.len() && !lines[i].trim_start().starts_with("```") {
                code_lines.push(lines[i]);
                i += 1;
            }
            i += 1; // skip closing ```
            let code = code_lines.join("\n");
            if lang.is_empty() {
                html.push(format!("<pre><code>{}</code></pre>", escape_html(&code)));
            } else {
                html.push(format!(
                    "<pre><code class=\"language-{}\">{}</code></pre>",
                    escape_html(lang),
                    escape_html(&code)
                ));
            }
            continue;
        }

        // Heading
        let hash_count = count_hashes(trimmed);
        if (1..=6).contains(&hash_count) && trimmed.len() > hash_count {
            let after_hashes = &trimmed[hash_count..];
            if after_hashes.starts_with(' ') || after_hashes.is_empty() {
                let text = after_hashes.trim_start();
                close_list(&mut html, &mut in_list, &mut list_type);
                html.push(format!(
                    "<h{}>{}</h{}>",
                    hash_count,
                    inline_md(text),
                    hash_count
                ));
                i += 1;
                continue;
            }
        }

        // Horizontal rule
        if is_hr(line) {
            close_list(&mut html, &mut in_list, &mut list_type);
            html.push("<hr />".to_string());
            i += 1;
            continue;
        }

        // Blockquote
        if trimmed.starts_with('>') {
            close_list(&mut html, &mut in_list, &mut list_type);
            let mut quote_lines: Vec<String> = Vec::new();
            while i < lines.len() && lines[i].trim_start().starts_with('>') {
                let content = lines[i].trim_start();
                let content = content[1..].trim_start();
                quote_lines.push(inline_md(content));
                i += 1;
            }
            html.push(format!(
                "<blockquote>{}</blockquote>",
                quote_lines.join("<br />")
            ));
            continue;
        }

        // Unordered list
        if let Some(item) = match_ul_item(trimmed) {
            if !in_list || list_type != "ul" {
                close_list(&mut html, &mut in_list, &mut list_type);
                html.push("<ul>".to_string());
                in_list = true;
                list_type = "ul".to_string();
            }
            html.push(format!("<li>{}</li>", inline_md(item)));
            i += 1;
            continue;
        }

        // Ordered list
        if let Some(item) = match_ol_item(trimmed) {
            if !in_list || list_type != "ol" {
                close_list(&mut html, &mut in_list, &mut list_type);
                html.push("<ol>".to_string());
                in_list = true;
                list_type = "ol".to_string();
            }
            html.push(format!("<li>{}</li>", inline_md(item)));
            i += 1;
            continue;
        }

        // Blank line
        if line.trim().is_empty() {
            close_list(&mut html, &mut in_list, &mut list_type);
            i += 1;
            continue;
        }

        // Paragraph
        close_list(&mut html, &mut in_list, &mut list_type);
        let mut para_lines: Vec<&str> = Vec::new();
        while i < lines.len()
            && !lines[i].trim().is_empty()
            && count_hashes(lines[i].trim_start()) == 0
            && !lines[i].trim_start().starts_with("```")
            && !lines[i].trim_start().starts_with('>')
            && match_ul_item(lines[i].trim_start()).is_none()
            && match_ol_item(lines[i].trim_start()).is_none()
            && !is_hr(lines[i])
        {
            para_lines.push(lines[i]);
            i += 1;
        }
        if !para_lines.is_empty() {
            html.push(format!(
                "<p>{}</p>",
                para_lines
                    .iter()
                    .map(|l| inline_md(l))
                    .collect::<Vec<_>>()
                    .join("<br />")
            ));
        }
    }

    close_list(&mut html, &mut in_list, &mut list_type);
    html.join("\n")
}

fn close_list(html: &mut Vec<String>, in_list: &mut bool, list_type: &mut String) {
    if *in_list {
        html.push(if list_type == "ul" {
            "</ul>".to_string()
        } else {
            "</ol>".to_string()
        });
        *in_list = false;
        list_type.clear();
    }
}

// ─── Statistics ──────────────────────────────────────────────────────────────

/// Compute document statistics.
#[must_use]
pub fn compute_stats(md: &str) -> Stats {
    let md_lines: Vec<&str> = md.split('\n').collect();
    let mut headings = [0usize; 6];
    let mut link_count = 0;
    let mut code_blocks = 0;
    let mut in_code_block = false;

    for line in &md_lines {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            if in_code_block {
                in_code_block = false;
            } else {
                code_blocks += 1;
                in_code_block = true;
            }
            continue;
        }
        if in_code_block {
            continue;
        }

        let hash_count = count_hashes(trimmed);
        if (1..=6).contains(&hash_count) && trimmed.len() > hash_count {
            let after = &trimmed[hash_count..];
            if after.starts_with(' ') || after.is_empty() {
                headings[hash_count - 1] += 1;
            }
        }

        // Count links: [text](url)
        let chars: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if chars[i] == '[' {
                if let Some(close) = find_char(&chars, i + 1, ']') {
                    if close + 1 < chars.len()
                        && chars[close + 1] == '('
                        && find_char(&chars, close + 2, ')').is_some()
                    {
                        link_count += 1;
                        i = close + 1;
                        continue;
                    }
                }
            }
            i += 1;
        }
    }

    // Word count over the entire document (mirrors TS countWords).
    let trimmed_md = md.trim();
    let words = if trimmed_md.is_empty() {
        0
    } else {
        trimmed_md.split_whitespace().count()
    };

    Stats {
        words,
        chars: md.len(),
        lines: md_lines.len(),
        headings,
        links: link_count,
        code_blocks,
    }
}

// ─── Outline ─────────────────────────────────────────────────────────────────

/// Extract the document outline (headings with level, text, line number).
#[must_use]
pub fn extract_outline(md: &str) -> Vec<OutlineItem> {
    let lines: Vec<&str> = md.split('\n').collect();
    let mut items = Vec::new();
    let mut in_code_block = false;

    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_code_block = !in_code_block;
            continue;
        }
        if in_code_block {
            continue;
        }

        let hash_count = count_hashes(trimmed);
        if (1..=6).contains(&hash_count) && trimmed.len() > hash_count {
            let after = &trimmed[hash_count..];
            if after.starts_with(' ') || after.is_empty() {
                let text = after.trim_start();
                let text = text.replace(['*', '_', '`', '~'], "");
                items.push(OutlineItem {
                    level: hash_count,
                    text,
                    line: idx + 1,
                });
            }
        }
    }

    items
}

// ─── Lint ────────────────────────────────────────────────────────────────────

/// Lint the markdown document for common issues.
#[must_use]
pub fn lint_markdown(md: &str) -> Vec<LintIssue> {
    let lines: Vec<&str> = md.split('\n').collect();
    let mut issues: Vec<LintIssue> = Vec::new();
    let mut in_code_block = false;
    let mut list_markers: Vec<char> = Vec::new();

    for (idx, line) in lines.iter().enumerate() {
        let line_num = idx + 1;
        let trimmed = line.trim_start();

        if trimmed.starts_with("```") {
            in_code_block = !in_code_block;
            continue;
        }
        if in_code_block {
            continue;
        }

        // Missing space after #
        let hash_count = count_hashes(trimmed);
        if (1..=6).contains(&hash_count) && trimmed.len() > hash_count {
            let after = &trimmed[hash_count..];
            if !after.starts_with(' ') && !after.is_empty() {
                issues.push(LintIssue {
                    line: line_num,
                    message: format!("Missing space after {}#", "#".repeat(hash_count)),
                    severity: Severity::Warning,
                });
            }
        }

        // Track list markers
        if match_ul_item(trimmed).is_some() {
            let c = trimmed.as_bytes()[0] as char;
            if !list_markers.contains(&c) {
                list_markers.push(c);
            }
        }

        // Long lines
        if line.len() > 200 {
            issues.push(LintIssue {
                line: line_num,
                message: format!("Line is {} chars (max 200)", line.len()),
                severity: Severity::Warning,
            });
        }

        // Multiple consecutive blank lines
        if line.is_empty()
            && idx + 2 < lines.len()
            && lines[idx + 1].is_empty()
            && lines[idx + 2].is_empty()
        {
            issues.push(LintIssue {
                line: line_num,
                message: "Multiple consecutive blank lines".to_string(),
                severity: Severity::Warning,
            });
        }

        // Unclosed bold
        let bold_count = line.matches("**").count();
        if bold_count % 2 != 0 {
            issues.push(LintIssue {
                line: line_num,
                message: "Unclosed bold (**)".to_string(),
                severity: Severity::Warning,
            });
        }
    }

    // Inconsistent list markers
    if list_markers.len() > 1 {
        let markers: Vec<String> = list_markers.iter().map(ToString::to_string).collect();
        issues.push(LintIssue {
            line: 1,
            message: format!("Inconsistent list markers: {}", markers.join(", ")),
            severity: Severity::Warning,
        });
    }

    // Unclosed code block
    if in_code_block {
        issues.push(LintIssue {
            line: lines.len(),
            message: "Unclosed code block (```)".to_string(),
            severity: Severity::Error,
        });
    }

    issues
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heading_h1() {
        assert_eq!(md_to_html("# Hello"), "<h1>Hello</h1>");
    }

    #[test]
    fn heading_h2() {
        assert_eq!(md_to_html("## World"), "<h2>World</h2>");
    }

    #[test]
    fn heading_h6() {
        assert_eq!(md_to_html("###### Deep"), "<h6>Deep</h6>");
    }

    #[test]
    fn paragraph() {
        assert_eq!(md_to_html("Hello world"), "<p>Hello world</p>");
    }

    #[test]
    fn bold() {
        assert_eq!(md_to_html("**bold**"), "<p><strong>bold</strong></p>");
    }

    #[test]
    fn italic() {
        assert_eq!(md_to_html("*italic*"), "<p><em>italic</em></p>");
    }

    #[test]
    fn bold_italic() {
        assert_eq!(
            md_to_html("***both***"),
            "<p><strong><em>both</em></strong></p>"
        );
    }

    #[test]
    fn inline_code() {
        assert_eq!(md_to_html("`code`"), "<p><code>code</code></p>");
    }

    #[test]
    fn link() {
        assert_eq!(
            md_to_html("[text](url)"),
            "<p><a href=\"url\">text</a></p>"
        );
    }

    #[test]
    fn image() {
        assert_eq!(
            md_to_html("![alt](img.png)"),
            "<p><img src=\"img.png\" alt=\"alt\" /></p>"
        );
    }

    #[test]
    fn code_block() {
        assert_eq!(
            md_to_html("```\nlet x = 1;\n```"),
            "<pre><code>let x = 1;</code></pre>"
        );
    }

    #[test]
    fn code_block_with_lang() {
        assert_eq!(
            md_to_html("```rust\nfn main() {}\n```"),
            "<pre><code class=\"language-rust\">fn main() {}</code></pre>"
        );
    }

    #[test]
    fn unordered_list() {
        assert_eq!(md_to_html("- a\n- b"), "<ul>\n<li>a</li>\n<li>b</li>\n</ul>");
    }

    #[test]
    fn ordered_list() {
        assert_eq!(md_to_html("1. a\n2. b"), "<ol>\n<li>a</li>\n<li>b</li>\n</ol>");
    }

    #[test]
    fn blockquote() {
        assert_eq!(md_to_html("> quote"), "<blockquote>quote</blockquote>");
    }

    #[test]
    fn hr() {
        assert_eq!(md_to_html("---"), "<hr />");
    }

    #[test]
    fn hr_alt() {
        assert_eq!(md_to_html("***"), "<hr />");
    }

    #[test]
    fn multiline_paragraph() {
        assert_eq!(md_to_html("line1\nline2"), "<p>line1<br />line2</p>");
    }

    #[test]
    fn html_escape() {
        assert_eq!(md_to_html("<script>"), "<p>&lt;script&gt;</p>");
    }

    #[test]
    fn empty() {
        assert_eq!(md_to_html(""), "");
    }

    #[test]
    fn blank_lines() {
        assert_eq!(md_to_html("a\n\nb"), "<p>a</p>\n<p>b</p>");
    }

    #[test]
    fn stats_basic() {
        let md = "# Hello\n\nWorld **bold** [link](x)\n\n```\ncode\n```\n";
        let s = compute_stats(md);
        assert_eq!(s.words, 8);
        assert_eq!(s.lines, 8);
        assert_eq!(s.headings[0], 1);
        assert_eq!(s.links, 1);
        assert_eq!(s.code_blocks, 1);
    }

    #[test]
    fn stats_empty() {
        let s = compute_stats("");
        assert_eq!(s.words, 0);
        assert_eq!(s.lines, 1);
    }

    #[test]
    fn outline_basic() {
        let items = extract_outline("# A\n\n## B\n\n### C\n\n## D");
        assert_eq!(items.len(), 4);
        assert_eq!(items[0].level, 1);
        assert_eq!(items[0].text, "A");
        assert_eq!(items[0].line, 1);
        assert_eq!(items[1].level, 2);
        assert_eq!(items[1].text, "B");
        assert_eq!(items[1].line, 3);
        assert_eq!(items[2].level, 3);
        assert_eq!(items[2].text, "C");
        assert_eq!(items[3].level, 2);
        assert_eq!(items[3].text, "D");
    }

    #[test]
    fn outline_empty() {
        assert!(extract_outline("no headings here").is_empty());
    }

    #[test]
    fn outline_code_block_excluded() {
        let items = extract_outline("```\n# not a heading\n```\n# real");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].text, "real");
    }

    #[test]
    fn lint_missing_space() {
        let issues = lint_markdown("#no space");
        assert!(issues.iter().any(|i| i.message.contains("Missing space")));
    }

    #[test]
    fn lint_inconsistent_markers() {
        let issues = lint_markdown("- a\n* b");
        assert!(issues.iter().any(|i| i.message.contains("Inconsistent")));
    }

    #[test]
    fn lint_unclosed_code() {
        let issues = lint_markdown("```\nunclosed");
        assert!(issues.iter().any(|i| i.message.contains("Unclosed code")));
    }

    #[test]
    fn lint_unclosed_bold() {
        let issues = lint_markdown("**unclosed");
        assert!(issues.iter().any(|i| i.message.contains("Unclosed bold")));
    }

    #[test]
    fn lint_multiple_blank() {
        let issues = lint_markdown("a\n\n\n\nb");
        assert!(issues.iter().any(|i| i.message.contains("blank lines")));
    }

    #[test]
    fn lint_long_line() {
        let issues = lint_markdown(&"x".repeat(250));
        assert!(issues.iter().any(|i| i.message.contains("chars")));
    }

    #[test]
    fn lint_clean() {
        let issues = lint_markdown("# ok\n\n- a\n- b\n\n**bold** *italic* [link](x)\n");
        assert!(issues.is_empty());
    }

    #[test]
    fn full_document() {
        let md = "# Title\n\nSome **bold** and *italic* text.\n\n- item 1\n- item 2\n\n> A quote\n\n```\ncode here\n```\n\n[link](http://example.com)\n";
        let html = md_to_html(md);
        assert!(html.contains("<h1>Title</h1>"));
        assert!(html.contains("<strong>bold</strong>"));
        assert!(html.contains("<em>italic</em>"));
        assert!(html.contains("<ul>"));
        assert!(html.contains("<blockquote>"));
        assert!(html.contains("<pre><code>"));
        assert!(html.contains("<a href=\"http://example.com\">"));

        let stats = compute_stats(md);
        assert_eq!(stats.headings[0], 1);
        assert_eq!(stats.links, 1);
        assert_eq!(stats.code_blocks, 1);

        let outline = extract_outline(md);
        assert_eq!(outline.len(), 1);
        assert_eq!(outline[0].text, "Title");
    }
}
