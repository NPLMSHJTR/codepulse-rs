//! `codepulse-rs` — Zero-Dependency Polyglot Codebase Analyzer & Complexity Auditor.

pub mod analyzer;
pub mod lang;
pub mod report;
pub mod wasm_api;

#[cfg(test)]
mod tests {
    use crate::analyzer::{aggregate_report, analyze_source};
    use crate::lang::detect_language;
    use crate::report::{format_json, format_markdown, render_svg_badge};
    use crate::wasm_api::{
        cp_alloc_path, cp_alloc_source, cp_build_report, cp_create, cp_destroy, cp_output_len,
        cp_output_ptr, cp_push_file,
    };

    #[test]
    fn rust_nested_block_comments_strings_and_complexity_are_accurate() {
        let src = r#"
/* outer /* nested if while && */ still comment TODO: refactor */
fn check(a: i32, b: i32) -> i32 {
    let s = "if for while && // not a comment";
    // FIXME: handle negative values
    if a > 0 && b > 0 {
        for i in 0..a {
            if i == b { return i; }
        }
    }
    0
}
"#;
        let m = analyze_source("src/demo.rs", src).expect("rust recognized");
        assert_eq!(m.language, "Rust");
        assert_eq!(m.comments, 2); // nested block line + FIXME line
        assert_eq!(m.code, 9);
        // Base 1 + `if` + `&&` + `for` + `if` = 5 (keywords inside string & nested comment ignored!)
        assert_eq!(m.complexity, 5);
        assert_eq!(m.debt.len(), 2);
        assert_eq!(m.debt[0].tag, "TODO");
        assert_eq!(m.debt[1].tag, "FIXME");
    }

    #[test]
    fn python_docstrings_comments_and_elif_complexity() {
        let src = r#"
"""
Module docstring
TODO: add async support
"""
def classify(x):
    # comment line
    if x < 0:
        return "neg"
    elif x == 0:
        return "zero"
    return "pos"
"#;
        let m = analyze_source("app/main.py", src).expect("python recognized");
        assert_eq!(m.language, "Python");
        assert_eq!(m.comments, 5); // 4 docstring lines + 1 `#` comment
        assert_eq!(m.code, 6);
        assert_eq!(m.complexity, 3); // base 1 + if + elif
        assert_eq!(m.debt.len(), 1);
    }

    #[test]
    fn polyglot_detection_markdown_json_and_svg_badge() {
        assert_eq!(detect_language("Dockerfile").unwrap().name, "Dockerfile");
        assert_eq!(detect_language("pkg/server.go").unwrap().name, "Go");
        assert_eq!(detect_language("web/App.tsx").unwrap().name, "TSX");
        assert_eq!(detect_language("infra/main.tf").unwrap().name, "Terraform");

        let f1 = analyze_source("a.go", "package main\nfunc main() { if true {} }\n").unwrap();
        let f2 = analyze_source("b.ts", "// TODO: ship\nexport const x = a && b ? 1 : 2;\n").unwrap();
        let rep = aggregate_report(vec![f1, f2], 5);
        assert_eq!(rep.total_files, 2);
        assert_eq!(rep.languages.len(), 2);

        let md = format_markdown(&rep);
        assert!(md.contains("| Go |"));
        let json = format_json(&rep, 1.2);
        assert!(json.contains("\"total_files\":2"));
        let svg = render_svg_badge(&rep);
        assert!(svg.starts_with("<svg ") && svg.contains("Grade A"));
    }

    #[test]
    fn wasm_c_abi_multi_file_session() {
        // SAFETY: Exercise exact WASM C-ABI lifecycle
        unsafe {
            let cp = cp_create();
            assert!(!cp.is_null());
            let path = b"hello.rs";
            let src = b"// TODO: optimize\nfn main() { if true {} }\n";
            std::ptr::copy_nonoverlapping(path.as_ptr(), cp_alloc_path(cp, path.len()), path.len());
            std::ptr::copy_nonoverlapping(src.as_ptr(), cp_alloc_source(cp, src.len()), src.len());
            assert_eq!(cp_push_file(cp), 1);

            let jlen = cp_build_report(cp, 0);
            assert!(jlen > 40);
            let out = std::slice::from_raw_parts(cp_output_ptr(cp), cp_output_len(cp));
            let s = std::str::from_utf8(out).expect("utf8");
            assert!(s.contains("\"Rust\""));
            assert!(cp_build_report(cp, 2) > 100);
            cp_destroy(cp);
        }
    }
}
