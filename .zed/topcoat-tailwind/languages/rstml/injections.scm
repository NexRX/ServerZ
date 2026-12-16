; Keep quoted attribute values in the markup scope for completion filtering.
((rust_expression) @injection.content
  (#not-match? @injection.content "^(r#*)?\"")
  (#set! injection.language "rust"))

((block) @injection.content
  (#set! injection.language "rust"))
