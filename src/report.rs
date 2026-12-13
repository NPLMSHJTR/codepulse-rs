//! Terminal Table, GitHub Markdown, JSON & Shields-Style SVG Badge Exporters (Zero Deps).

use std::fmt::Write as _;

use crate::analyzer::{grade_for_complexity, RepoReport};

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 4);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

pub fn format_table(report: &RepoReport, elapsed_ms: f64, show_debt: bool) -> String {
    let mut out = String::with_capacity(1024);
    out.push_str("================================================================================\n");
    out.push_str(" Language         Files       Code   Comments     Blanks   Max CC   Avg CC  Grd\n");
    out.push_str("--------------------------------------------------------------------------------\n");
    for l in &report.languages {
        let avg = l.total_complexity.checked_div(l.files).unwrap_or(0);
        let grade = grade_for_complexity(avg);
        let _ = writeln!(
            out,
            " {:<15} {:>6} {:>10} {:>10} {:>10} {:>8} {:>8}   {}",
            l.language, l.files, l.code, l.comments, l.blanks, l.max_complexity, avg, grade
        );
    }
    out.push_str("--------------------------------------------------------------------------------\n");
    let _ = writeln!(
        out,
        " {:<15} {:>6} {:>10} {:>10} {:>10} {:>8} {:>8}   {}",
        "TOTAL",
        report.total_files,
        report.total_code,
        report.total_comments,
        report.total_blanks,
        report.max_complexity,
        "-",
        report.overall_grade
    );
    out.push_str("================================================================================\n");

    if !report.hotspots.is_empty() {
        out.push_str("\nTop Complexity Hotspots:\n");
        for h in &report.hotspots {
            if h.complexity == 0 {
                continue;
            }
            let _ = writeln!(
                out,
                "  [{}] CC={:<4} {:>5} LOC  ({:<10})  {}",
                h.grade, h.complexity, h.code, h.language, h.path
            );
        }
    }

    if show_debt && !report.debt_items.is_empty() {
        out.push_str("\nTech-Debt Markers:\n");
        for d in &report.debt_items {
            let _ = writeln!(out, "  [{:<5}] {}:{}  {}", d.tag, d.file, d.line, d.text);
        }
    }

    let _ = writeln!(
        out,
        "\ncodepulse: {} files, {} code lines, {} tech-debt markers, Grade {} ({:.1} ms)",
        report.total_files,
        report.total_code,
        report.debt_items.len(),
        report.overall_grade,
        elapsed_ms
    );
    out
}

pub fn format_markdown(report: &RepoReport) -> String {
    let mut out = String::with_capacity(1024);
    out.push_str("## CodePulse Codebase Audit\n\n");
    let _ = writeln!(
        out,
        "- **Files**: {} | **Code LOC**: {} | **Comments**: {} | **Tech-Debt Markers**: {} | **Health Grade**: **{}**\n",
        report.total_files,
        report.total_code,
        report.total_comments,
        report.debt_items.len(),
        report.overall_grade
    );
    out.push_str("| Language | Files | Code | Comments | Blanks | Max CC | Grade |\n");
    out.push_str("| :--- | ---: | ---: | ---: | ---: | ---: | :---: |\n");
    for l in &report.languages {
        let avg = l.total_complexity.checked_div(l.files).unwrap_or(0);
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} | **{}** |",
            l.language,
            l.files,
            l.code,
            l.comments,
            l.blanks,
            l.max_complexity,
            grade_for_complexity(avg)
        );
    }
    if !report.hotspots.is_empty() {
        out.push_str("\n### Top Complexity Hotspots\n\n");
        out.push_str("| Grade | CC | Code LOC | Language | File |\n");
        out.push_str("| :---: | ---: | ---: | :--- | :--- |\n");
        for h in report.hotspots.iter().take(8) {
            if h.complexity == 0 {
                continue;
            }
            let _ = writeln!(
                out,
                "| **{}** | {} | {} | {} | `{}` |",
                h.grade, h.complexity, h.code, h.language, h.path
            );
        }
    }
    out
}

pub fn format_json(report: &RepoReport, elapsed_ms: f64) -> String {
    let mut out = String::with_capacity(1024);
    let _ = write!(
        out,
        "{{\"total_files\":{},\"total_code\":{},\"total_comments\":{},\"total_blanks\":{},\"max_complexity\":{},\"overall_grade\":\"{}\",\"elapsed_ms\":{elapsed_ms:.3},\"languages\":[",
        report.total_files,
        report.total_code,
        report.total_comments,
        report.total_blanks,
        report.max_complexity,
        report.overall_grade
    );
    for (i, l) in report.languages.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let avg = l.total_complexity.checked_div(l.files).unwrap_or(0);
        let _ = write!(
            out,
            "{{\"language\":\"{}\",\"color\":\"{}\",\"files\":{},\"code\":{},\"comments\":{},\"blanks\":{},\"max_cc\":{},\"avg_cc\":{},\"grade\":\"{}\"}}",
            json_escape(l.language),
            l.color,
            l.files,
            l.code,
            l.comments,
            l.blanks,
            l.max_complexity,
            avg,
            grade_for_complexity(avg)
        );
    }
    out.push_str("],\"hotspots\":[");
    for (i, h) in report.hotspots.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{{\"path\":\"{}\",\"language\":\"{}\",\"code\":{},\"comments\":{},\"cc\":{},\"grade\":\"{}\"}}",
            json_escape(&h.path),
            json_escape(h.language),
            h.code,
            h.comments,
            h.complexity,
            h.grade
        );
    }
    out.push_str("],\"debt\":[");
    for (i, d) in report.debt_items.iter().take(100).enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{{\"file\":\"{}\",\"line\":{},\"tag\":\"{}\",\"text\":\"{}\"}}",
            json_escape(&d.file),
            d.line,
            d.tag,
            json_escape(&d.text)
        );
    }
    out.push_str("]}");
    out
}

/// Generate a crisp shields.io-compatible flat SVG badge directly in pure Rust.
pub fn render_svg_badge(report: &RepoReport) -> String {
    let loc_label = if report.total_code >= 1_000_000 {
        format!("{:.1}M LOC", (report.total_code as f64) / 1_000_000.0)
    } else if report.total_code >= 1_000 {
        format!("{:.1}k LOC", (report.total_code as f64) / 1_000.0)
    } else {
        format!("{} LOC", report.total_code)
    };
    let right_text = format!("{loc_label} · Grade {}", report.overall_grade);
    let badge_color = match report.overall_grade {
        'A' => "#10b981",
        'B' => "#22c55e",
        'C' => "#eab308",
        'D' => "#f97316",
        _ => "#ef4444",
    };

    let left_w = 78usize;
    let right_w = (right_text.len() * 7 + 18).max(96);
    let total_w = left_w + right_w;
    let left_cx = left_w / 2;
    let right_cx = left_w + right_w / 2;

    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{total_w}\" height=\"20\" role=\"img\" aria-label=\"codepulse: {right_text}\">\
         <linearGradient id=\"g\" x2=\"0\" y2=\"100%\"><stop offset=\"0\" stop-color=\"#fff\" stop-opacity=\".12\"/><stop offset=\"1\" stop-opacity=\".12\"/></linearGradient>\
         <clipPath id=\"r\"><rect width=\"{total_w}\" height=\"20\" rx=\"3\" fill=\"#fff\"/></clipPath>\
         <g clip-path=\"url(#r)\"><rect width=\"{left_w}\" height=\"20\" fill=\"#1e293b\"/><rect x=\"{left_w}\" width=\"{right_w}\" height=\"20\" fill=\"{badge_color}\"/><rect width=\"{total_w}\" height=\"20\" fill=\"url(#g)\"/></g>\
         <g fill=\"#fff\" text-anchor=\"middle\" font-family=\"Verdana,Geneva,DejaVu Sans,sans-serif\" font-size=\"11\">\
         <text x=\"{left_cx}\" y=\"14\">codepulse</text><text x=\"{right_cx}\" y=\"14\">{right_text}</text></g></svg>"
    )
}
