fn main() {
    let block_dir = std::path::Path::new("tree-sitter-markdown").join("src");
    let inline_dir = std::path::Path::new("tree-sitter-markdown-inline").join("src");

    let mut c_config = cc::Build::new();
    c_config.std("c11").include(&block_dir);

    #[cfg(target_env = "msvc")]
    c_config.flag("-utf-8");

    // wasm32-unknown-unknown has no libc. tree-sitter-language ships a
    // freestanding header set for it and exports the path as build metadata;
    // the libc functions themselves come from the tree-sitter runtime (0.27+
    // ships its own wasm libc). The C files tree-sitter-language advertises as
    // `wasm-src` are not compiled here: from 0.1.9 they are a hard error, kept
    // only to stop the 0.26 runtime, which compiled them itself.
    if let Ok(wasm_headers) = std::env::var("DEP_TREE_SITTER_LANGUAGE_WASM_HEADERS") {
        c_config.include(wasm_headers);
    }

    for path in &[
        block_dir.join("parser.c"),
        block_dir.join("scanner.c"),
        inline_dir.join("parser.c"),
        inline_dir.join("scanner.c"),
    ] {
        c_config.file(path);
        println!("cargo:rerun-if-changed={}", path.to_str().unwrap());
    }

    c_config.compile("tree-sitter-markdown");

    println!("cargo:rustc-check-cfg=cfg(with_highlights_query)");
    if !"tree-sitter-markdown/queries/highlights.scm".is_empty()
        && std::path::Path::new("tree-sitter-markdown/queries/highlights.scm").exists()
    {
        println!("cargo:rustc-cfg=with_highlights_query");
    }
    println!("cargo:rustc-check-cfg=cfg(with_injections_query)");
    if !"tree-sitter-markdown/queries/injections.scm".is_empty()
        && std::path::Path::new("tree-sitter-markdown/queries/injections.scm").exists()
    {
        println!("cargo:rustc-cfg=with_injections_query");
    }
    println!("cargo:rustc-check-cfg=cfg(with_locals_query)");
    if !"queries/locals.scm".is_empty() && std::path::Path::new("queries/locals.scm").exists() {
        println!("cargo:rustc-cfg=with_locals_query");
    }
    println!("cargo:rustc-check-cfg=cfg(with_tags_query)");
    if !"queries/tags.scm".is_empty() && std::path::Path::new("queries/tags.scm").exists() {
        println!("cargo:rustc-cfg=with_tags_query");
    }
}
