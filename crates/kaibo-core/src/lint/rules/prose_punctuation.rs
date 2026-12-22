//! No em dash, en dash or `--` standing in for a dash, in prose. Code spans,
//! fenced and indented code, link targets, URLs, autolinks and HTML comments
//! are not prose. House style rather than structure, so a corpus with its own
//! style disables it by id.

use std::sync::LazyLock;

use regex::Regex;

use super::{LintedFile, Rule, violation};
use crate::lint::Violation;

pub(crate) struct ProsePunctuationRule;

static FENCE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^ {0,3}(`{3,}|~{3,})").unwrap());
static LIST_MARKER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^( *)(?:[-*+]|\d{1,9}[.)])( +|$)").unwrap());
static DELIMITER_ROW: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*\|?\s*:?-+:?\s*(\|\s*:?-+:?\s*)*\|?\s*$").unwrap());
static MARKUP: LazyLock<[Regex; 5]> = LazyLock::new(|| {
    [
        Regex::new(r"<!--.*?-->").unwrap(),
        Regex::new(r"\]\([^)]*\)").unwrap(),
        Regex::new(r"^\s*\[[^\]]+\]:\s+\S+.*$").unwrap(),
        Regex::new(r"(?i)<[a-z][a-z0-9+.-]*:[^>\s]*>").unwrap(),
        Regex::new(r"(?i)\b[a-z][a-z0-9+.-]*://\S+").unwrap(),
    ]
});

const DASHES: [(&[&str], &str); 3] = [
    (
        &["\u{2014}", "&mdash;"],
        "an em dash as punctuation: use a comma, colon, parentheses or a new sentence",
    ),
    (
        &["\u{2013}", "&ndash;"],
        "an en dash as punctuation: use a comma, colon, parentheses or a new sentence",
    ),
    (
        &["--"],
        "\"--\" standing in for a dash: backtick it when it is a CLI flag or a literal",
    ),
];

impl Rule for ProsePunctuationRule {
    fn id(&self) -> &'static str {
        "prose-punctuation"
    }

    fn check(&self, file: &LintedFile) -> Vec<Violation> {
        let mut out = Vec::new();
        let mut in_comment = false;
        for (number, line) in prose_lines(&file.body) {
            let mut prose = line.as_str();
            if in_comment {
                let Some(end) = prose.find("-->") else {
                    continue;
                };
                prose = &prose[end + 3..];
                in_comment = false;
            }
            let mut prose = prose.to_string();
            for markup in MARKUP.iter() {
                prose = markup.replace_all(&prose, " ").into_owned();
            }
            if let Some(open) = prose.find("<!--") {
                prose.truncate(open);
                in_comment = true;
            }
            if DELIMITER_ROW.is_match(&prose) {
                continue;
            }
            for (patterns, message) in DASHES {
                if patterns.iter().any(|p| prose.contains(p)) {
                    out.push(violation(
                        self,
                        &file.repo_relative_path,
                        format!("line {}: {message}", number + file.body_line_offset),
                    ));
                }
            }
        }
        out
    }
}

/// The lines a reader sees as prose, numbered from 1: no fenced or indented
/// code, code spans blanked. An indented line is code only after a blank line
/// and outside a list item.
fn prose_lines(body: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut fence: Option<(char, usize)> = None;
    let mut list_content: Option<usize> = None;
    let mut after_blank = true;
    let mut in_indented_code = false;
    let mut paragraph: Vec<(usize, &str)> = Vec::new();

    let flush = |paragraph: &mut Vec<(usize, &str)>, out: &mut Vec<(usize, String)>| {
        let joined = paragraph
            .iter()
            .map(|(_, text)| *text)
            .collect::<Vec<_>>()
            .join("\n");
        let masked = mask_code_spans(&joined);
        for ((number, _), text) in paragraph.iter().zip(masked.split('\n')) {
            out.push((*number, text.to_string()));
        }
        paragraph.clear();
    };

    for (index, line) in body.split('\n').enumerate() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if fence.is_none() && line.trim().is_empty() {
            flush(&mut paragraph, &mut out);
            after_blank = true;
            continue;
        }
        let opener = FENCE
            .captures(line)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str());
        match fence {
            None => {
                let marker = LIST_MARKER
                    .find(line)
                    .filter(|_| list_content.is_some() || indent_width(line) < 4)
                    .map(|m| m.as_str().chars().count());
                if let Some(content) = list_content
                    && marker.is_none()
                    && indent_width(line) < content
                    && after_blank
                {
                    list_content = None;
                }
                let code = opener.is_none()
                    && marker.is_none()
                    && indent_width(line) >= list_content.unwrap_or(0) + 4
                    && (after_blank || in_indented_code);
                in_indented_code = code;
                if code {
                    flush(&mut paragraph, &mut out);
                    after_blank = false;
                    continue;
                }
                if marker.is_some() || opener.is_some() {
                    flush(&mut paragraph, &mut out);
                }
                if marker.is_some() {
                    list_content = marker;
                }
                after_blank = false;
                match opener {
                    Some(run) => fence = run.chars().next().map(|c| (c, run.chars().count())),
                    None => paragraph.push((index + 1, line)),
                }
            }
            Some((open_char, open_len)) => {
                if let Some(run) = opener
                    && run.starts_with(open_char)
                    && run.chars().count() >= open_len
                    && line.trim() == run
                {
                    fence = None;
                }
            }
        }
    }
    flush(&mut paragraph, &mut out);
    out
}

fn indent_width(line: &str) -> usize {
    line.chars()
        .take_while(|c| *c == ' ' || *c == '\t')
        .map(|c| if c == '\t' { 4 } else { 1 })
        .sum()
}

fn mask_code_spans(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let run_at = |at: usize| chars[at..].iter().take_while(|c| **c == '`').count();
    let find_run = |from: usize, run: usize| {
        let mut at = from;
        while at + run <= chars.len() {
            if chars[at..at + run].iter().all(|c| *c == '`') {
                return Some(at);
            }
            at += 1;
        }
        None
    };
    let mut out = String::with_capacity(text.len());
    let mut index = 0;
    while index < chars.len() {
        if chars[index] != '`' {
            out.push(chars[index]);
            index += 1;
            continue;
        }
        let run = run_at(index);
        let mut close = find_run(index + run, run);
        while let Some(at) = close {
            if chars.get(at + run) != Some(&'`') {
                break;
            }
            close = find_run(at + run_at(at), run);
        }
        match close {
            None => {
                out.extend(std::iter::repeat_n('`', run));
                index += run;
            }
            Some(at) => {
                out.extend(
                    chars[index..at + run]
                        .iter()
                        .map(|c| if *c == '\n' { '\n' } else { ' ' }),
                );
                index = at + run;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frontmatter::Frontmatter;

    fn lines(body: &str) -> Vec<String> {
        ProsePunctuationRule
            .check(&LintedFile {
                repo_relative_path: "d/reference/a.md".to_string(),
                frontmatter: Ok(Frontmatter::default()),
                body: body.to_string(),
                body_line_offset: 5,
            })
            .into_iter()
            .map(|v| v.message)
            .collect()
    }

    #[test]
    fn each_dash_kind_is_reported_with_its_file_line() {
        let out = lines("An em \u{2014} dash.\n\nAn en \u{2013} dash.\n\nA -- dash.");
        assert_eq!(out.len(), 3);
        assert!(out[0].starts_with("line 6: an em dash"));
        assert!(out[1].starts_with("line 8: an en dash"));
        assert!(out[2].starts_with("line 10: \"--\""));
    }

    #[test]
    fn html_entities_count_as_dashes() {
        assert_eq!(lines("a &mdash; b &ndash; c").len(), 2);
    }

    #[test]
    fn code_spans_fences_and_indented_code_are_not_prose() {
        let body = "Run `kaibo --json` now.\n\n```\na -- b\n```\n\n    indented -- code\n\nok";
        assert!(lines(body).is_empty());
    }

    #[test]
    fn a_code_span_across_lines_of_one_paragraph_is_not_prose() {
        assert!(lines("start `a\n--b` end").is_empty());
    }

    #[test]
    fn an_indented_list_continuation_is_prose() {
        assert_eq!(lines("- item\n\n    more \u{2014} prose").len(), 1);
    }

    #[test]
    fn link_targets_urls_and_comments_are_not_prose() {
        let body = "[a](x--y.md) https://e.com/a--b <!-- a -- b -->\n<!--\nx -- y\n-->\n\n[r]: https://e.com/--";
        assert!(lines(body).is_empty());
    }

    #[test]
    fn a_table_delimiter_row_is_not_a_dash() {
        assert!(lines("| a | b |\n|---|:--:|\n| 1 | 2 |").is_empty());
    }
}
