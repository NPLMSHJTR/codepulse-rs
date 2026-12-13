//! State-Machine Polyglot Lexer, McCabe Cyclomatic Complexity Engine & Tech-Debt Extractor.

use std::collections::BTreeMap;

use crate::lang::{detect_language, LangSpec};

const DECISION_KEYWORDS: &[&str] = &[
    "if", "elif", "elseif", "for", "while", "loop", "match", "case", "catch", "except", "when",
    "guard", "until", "unless",
];

const DEBT_TAGS: &[&str] = &["FIXME", "TODO", "HACK", "BUG", "XXX"];

#[derive(Clone, Debug)]
pub struct DebtItem {
    pub file: String,
    pub line: usize,
    pub tag: &'static str,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct FileMetrics {
    pub path: String,
    pub language: &'static str,
    pub color: &'static str,
    pub code: usize,
    pub comments: usize,
    pub blanks: usize,
    pub complexity: usize,
    pub grade: char,
    pub debt: Vec<DebtItem>,
}

#[derive(Clone, Debug, Default)]
pub struct LangSummary {
    pub language: &'static str,
    pub color: &'static str,
    pub files: usize,
    pub code: usize,
    pub comments: usize,
    pub blanks: usize,
    pub total_complexity: usize,
    pub max_complexity: usize,
}

#[derive(Clone, Debug, Default)]
pub struct RepoReport {
    pub languages: Vec<LangSummary>,
    pub hotspots: Vec<FileMetrics>,
    pub debt_items: Vec<DebtItem>,
    pub total_files: usize,
    pub total_code: usize,
    pub total_comments: usize,
    pub total_blanks: usize,
    pub max_complexity: usize,
    pub overall_grade: char,
}

pub fn grade_for_complexity(cc: usize) -> char {
    match cc {
        0..=10 => 'A',
        11..=22 => 'B',
        23..=38 => 'C',
        39..=60 => 'D',
        _ => 'F',
    }
}

fn extract_debt_from_comment(file: &str, line_no: usize, comment_text: &str, out: &mut Vec<DebtItem>) {
    let upper = comment_text.to_ascii_uppercase();
    for &tag in DEBT_TAGS {
        let Some(pos) = upper.find(tag) else {
            continue;
        };
        let bytes = upper.as_bytes();
        let before_ok = pos == 0 || !bytes[pos - 1].is_ascii_alphanumeric();
        let after_pos = pos + tag.len();
        let after_ok = after_pos >= bytes.len() || !bytes[after_pos].is_ascii_alphanumeric();
        if before_ok && after_ok {
            let snippet = comment_text[pos..].trim();
            let clipped = if snippet.len() > 84 {
                let mut end = 84;
                while end > 0 && !snippet.is_char_boundary(end) {
                    end -= 1;
                }
                format!("{}...", &snippet[..end])
            } else {
                snippet.to_string()
            };
            out.push(DebtItem {
                file: file.to_string(),
                line: line_no,
                tag,
                text: clipped,
            });
            break;
        }
    }
}

fn count_code_decisions(code_chunk: &str) -> usize {
    let bytes = code_chunk.as_bytes();
    let mut decisions = 0usize;
    let mut i = 0usize;

    while i < bytes.len() {
        let b = bytes[i];
        // Boolean short-circuit operators && and ||
        if i + 1 < bytes.len() && ((b == b'&' && bytes[i + 1] == b'&') || (b == b'|' && bytes[i + 1] == b'|')) {
            decisions += 1;
            i += 2;
            continue;
        }
        if b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let ident = &code_chunk[start..i];
            if DECISION_KEYWORDS.contains(&ident) {
                decisions += 1;
            }
            continue;
        }
        i += 1;
    }
    decisions
}

/// Analyze a single source file using its language's exact lexical comment & string state machine.
pub fn analyze_source(path: &str, source: &str) -> Option<FileMetrics> {
    let spec = detect_language(path)?;
    Some(analyze_with_spec(path, source, spec))
}

pub fn analyze_with_spec(path: &str, source: &str, spec: LangSpec) -> FileMetrics {
    let mut code = 0usize;
    let mut comments = 0usize;
    let mut blanks = 0usize;
    let mut complexity = usize::from(spec.is_code_lang);
    let mut debt = Vec::new();

    let mut block_depth: usize = 0;
    let mut py_triple: Option<u8> = None; // b'"' or b'\'' for Python """ / '''
    let is_python = spec.name == "Python";

    let lc = spec.line_comment.as_bytes();
    let bs = spec.block_start.as_bytes();
    let be = spec.block_end.as_bytes();

    for (idx, raw_line) in source.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            blanks += 1;
            continue;
        }

        let bytes = trimmed.as_bytes();
        let mut i = 0usize;
        let mut in_string: Option<u8> = None;
        let mut has_code = false;
        let mut has_comment = false;
        let mut code_buf = String::new();
        let mut comment_buf = String::new();

        while i < bytes.len() {
            // Handle active Python triple-quoted block string/docstring
            if let Some(q) = py_triple {
                has_comment = true;
                if i + 2 < bytes.len() && bytes[i] == q && bytes[i + 1] == q && bytes[i + 2] == q {
                    py_triple = None;
                    i += 3;
                } else {
                    comment_buf.push(bytes[i] as char);
                    i += 1;
                }
                continue;
            }

            // Handle active multi-line block comment
            if block_depth > 0 {
                has_comment = true;
                if spec.nested_block && !bs.is_empty() && bytes[i..].starts_with(bs) {
                    block_depth += 1;
                    i += bs.len();
                    continue;
                }
                if !be.is_empty() && bytes[i..].starts_with(be) {
                    block_depth -= 1;
                    i += be.len();
                    continue;
                }
                comment_buf.push(bytes[i] as char);
                i += 1;
                continue;
            }

            // Handle active single-line string literal
            if let Some(q) = in_string {
                has_code = true;
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    i += 2;
                    continue;
                }
                if bytes[i] == q {
                    in_string = None;
                }
                i += 1;
                continue;
            }

            // Check Python triple-quote opening when not in code/string
            if is_python
                && !has_code
                && i + 2 < bytes.len()
                && ((bytes[i] == b'"' && bytes[i + 1] == b'"' && bytes[i + 2] == b'"')
                    || (bytes[i] == b'\'' && bytes[i + 1] == b'\'' && bytes[i + 2] == b'\''))
            {
                has_comment = true;
                py_triple = Some(bytes[i]);
                i += 3;
                continue;
            }

            // Check block comment start BEFORE line comment (handles Lua `--[[` vs `--`)
            if !bs.is_empty() && bytes[i..].starts_with(bs) {
                has_comment = true;
                block_depth = 1;
                i += bs.len();
                continue;
            }

            // Check single-line comment start
            if !lc.is_empty() && bytes[i..].starts_with(lc) {
                has_comment = true;
                let rest = &trimmed[i + lc.len()..];
                comment_buf.push_str(rest);
                break;
            }

            // Check string literal opening (avoid Rust lifetimes like `'a` by checking char quote rules)
            let b = bytes[i];
            if b == b'"' || b == b'`' || (b == b'\'' && spec.name != "Rust") {
                has_code = true;
                in_string = Some(b);
                code_buf.push(' ');
                i += 1;
                continue;
            }

            if !b.is_ascii_whitespace() {
                has_code = true;
            }
            code_buf.push(b as char);
            i += 1;
        }

        if has_code {
            code += 1;
            if spec.is_code_lang {
                complexity += count_code_decisions(&code_buf);
            }
        } else if has_comment {
            comments += 1;
        }

        if !comment_buf.is_empty() {
            extract_debt_from_comment(path, line_no, &comment_buf, &mut debt);
        }
    }

    FileMetrics {
        path: path.to_string(),
        language: spec.name,
        color: spec.color,
        code,
        comments,
        blanks,
        complexity,
        grade: grade_for_complexity(complexity),
        debt,
    }
}

/// Aggregate per-file metrics into a full repository report sorted by LOC and complexity hotspots.
pub fn aggregate_report(mut files: Vec<FileMetrics>, top_hotspots: usize) -> RepoReport {
    let mut by_lang: BTreeMap<&'static str, LangSummary> = BTreeMap::new();
    let mut debt_items = Vec::new();
    let mut total_code = 0usize;
    let mut total_comments = 0usize;
    let mut total_blanks = 0usize;
    let mut max_complexity = 0usize;
    let mut total_cc_sum = 0usize;
    let mut code_file_count = 0usize;

    for f in &mut files {
        total_code += f.code;
        total_comments += f.comments;
        total_blanks += f.blanks;
        max_complexity = max_complexity.max(f.complexity);
        if f.complexity > 0 {
            total_cc_sum += f.complexity;
            code_file_count += 1;
        }
        debt_items.append(&mut f.debt);

        let entry = by_lang.entry(f.language).or_insert_with(|| LangSummary {
            language: f.language,
            color: f.color,
            ..LangSummary::default()
        });
        entry.files += 1;
        entry.code += f.code;
        entry.comments += f.comments;
        entry.blanks += f.blanks;
        entry.total_complexity += f.complexity;
        entry.max_complexity = entry.max_complexity.max(f.complexity);
    }

    let mut languages: Vec<LangSummary> = by_lang.into_values().collect();
    languages.sort_by(|a, b| b.code.cmp(&a.code).then(a.language.cmp(b.language)));

    let total_files = files.len();
    files.sort_by(|a, b| b.complexity.cmp(&a.complexity).then(b.code.cmp(&a.code)));
    files.truncate(top_hotspots);

    let avg_cc = total_cc_sum.checked_div(code_file_count).unwrap_or(0);
    let overall_grade = grade_for_complexity(avg_cc);

    RepoReport {
        languages,
        hotspots: files,
        debt_items,
        total_files,
        total_code,
        total_comments,
        total_blanks,
        max_complexity,
        overall_grade,
    }
}
