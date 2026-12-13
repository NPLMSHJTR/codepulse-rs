//! 46-Language Registry with Lexical Comment Specs and Official Accent Colors.

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct LangSpec {
    pub name: &'static str,
    pub color: &'static str,
    pub line_comment: &'static str,
    pub block_start: &'static str,
    pub block_end: &'static str,
    pub nested_block: bool,
    pub is_code_lang: bool,
}

const fn c_like(name: &'static str, color: &'static str, nested: bool) -> LangSpec {
    LangSpec {
        name,
        color,
        line_comment: "//",
        block_start: "/*",
        block_end: "*/",
        nested_block: nested,
        is_code_lang: true,
    }
}

const fn hash_like(name: &'static str, color: &'static str, is_code: bool) -> LangSpec {
    LangSpec {
        name,
        color,
        line_comment: "#",
        block_start: "",
        block_end: "",
        nested_block: false,
        is_code_lang: is_code,
    }
}

const fn markup_like(name: &'static str, color: &'static str, is_code: bool) -> LangSpec {
    LangSpec {
        name,
        color,
        line_comment: "",
        block_start: "<!--",
        block_end: "-->",
        nested_block: false,
        is_code_lang: is_code,
    }
}

/// Identify language specification from a file path or filename.
pub fn detect_language(path: &str) -> Option<LangSpec> {
    let fname = path
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(path);
    let fname_lower = fname.to_ascii_lowercase();

    match fname_lower.as_str() {
        "dockerfile" | "containerfile" => return Some(hash_like("Dockerfile", "#384d54", false)),
        "makefile" | "gnumakefile" => return Some(hash_like("Makefile", "#427819", false)),
        "cmakelists.txt" => return Some(hash_like("CMake", "#da3434", false)),
        "jenkinsfile" => return Some(c_like("Groovy", "#4298b8", false)),
        _ => {}
    }

    let (_, ext) = fname_lower.rsplit_once('.')?;
    let spec = match ext {
        "rs" => c_like("Rust", "#dea584", true),
        "py" | "pyi" | "pyw" => hash_like("Python", "#3572a5", true),
        "ts" | "mts" | "cts" => c_like("TypeScript", "#3178c6", false),
        "tsx" => c_like("TSX", "#3178c6", false),
        "js" | "mjs" | "cjs" => c_like("JavaScript", "#f1e05a", false),
        "jsx" => c_like("JSX", "#f1e05a", false),
        "go" => c_like("Go", "#00add8", false),
        "c" | "h" => c_like("C", "#555555", false),
        "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" => c_like("C++", "#f34b7d", false),
        "cs" => c_like("C#", "#178600", false),
        "java" => c_like("Java", "#b07219", false),
        "kt" | "kts" => c_like("Kotlin", "#a97bff", true),
        "swift" => c_like("Swift", "#f05138", true),
        "dart" => c_like("Dart", "#00b4ab", false),
        "scala" | "sc" => c_like("Scala", "#c22d40", true),
        "zig" => LangSpec {
            name: "Zig",
            color: "#ec915c",
            line_comment: "//",
            block_start: "",
            block_end: "",
            nested_block: false,
            is_code_lang: true,
        },
        "php" => c_like("PHP", "#4f5d95", false),
        "sol" => c_like("Solidity", "#aa6746", false),
        "proto" => c_like("Protobuf", "#7b8cde", false),
        "rb" | "rake" => hash_like("Ruby", "#701516", true),
        "sh" | "bash" | "zsh" => hash_like("Shell", "#89e051", true),
        "ps1" | "psm1" => LangSpec {
            name: "PowerShell",
            color: "#012456",
            line_comment: "#",
            block_start: "<#",
            block_end: "#>",
            nested_block: false,
            is_code_lang: true,
        },
        "pl" | "pm" => hash_like("Perl", "#0298c3", true),
        "r" => hash_like("R", "#198ce7", true),
        "jl" => LangSpec {
            name: "Julia",
            color: "#a270ba",
            line_comment: "#",
            block_start: "#=",
            block_end: "=#",
            nested_block: true,
            is_code_lang: true,
        },
        "ex" | "exs" => hash_like("Elixir", "#6e4a7e", true),
        "nim" => hash_like("Nim", "#ffc200", true),
        "lua" => LangSpec {
            name: "Lua",
            color: "#000080",
            line_comment: "--",
            block_start: "--[[",
            block_end: "]]",
            nested_block: false,
            is_code_lang: true,
        },
        "sql" => LangSpec {
            name: "SQL",
            color: "#e38c00",
            line_comment: "--",
            block_start: "/*",
            block_end: "*/",
            nested_block: false,
            is_code_lang: true,
        },
        "hs" => LangSpec {
            name: "Haskell",
            color: "#5e5086",
            line_comment: "--",
            block_start: "{-",
            block_end: "-}",
            nested_block: true,
            is_code_lang: true,
        },
        "ml" | "mli" => LangSpec {
            name: "OCaml",
            color: "#3be133",
            line_comment: "",
            block_start: "(*",
            block_end: "*)",
            nested_block: true,
            is_code_lang: true,
        },
        "s" | "asm" => LangSpec {
            name: "Assembly",
            color: "#6e4c13",
            line_comment: ";",
            block_start: "/*",
            block_end: "*/",
            nested_block: false,
            is_code_lang: true,
        },
        "html" | "htm" => markup_like("HTML", "#e34c26", false),
        "xml" | "svg" => markup_like("XML/SVG", "#0060ac", false),
        "vue" => markup_like("Vue", "#41b883", true),
        "svelte" => markup_like("Svelte", "#ff3e00", true),
        "css" => LangSpec {
            name: "CSS",
            color: "#563d7c",
            line_comment: "",
            block_start: "/*",
            block_end: "*/",
            nested_block: false,
            is_code_lang: false,
        },
        "scss" | "sass" | "less" => c_like("SCSS", "#c6538c", false),
        "json" | "jsonc" => c_like("JSON", "#292929", false),
        "yaml" | "yml" => hash_like("YAML", "#cb171e", false),
        "toml" => hash_like("TOML", "#9c4221", false),
        "tf" | "hcl" => hash_like("Terraform", "#844fba", false),
        "graphql" | "gql" => hash_like("GraphQL", "#e10098", false),
        "md" | "markdown" => markup_like("Markdown", "#083fa1", false),
        _ => return None,
    };
    Some(spec)
}
