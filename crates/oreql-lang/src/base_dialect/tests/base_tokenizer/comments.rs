use super::*;

/// Inline comment followed by content on next line
#[test]
fn base__inline__basic__should_parse() {
  assert_token_stream!(
    "-- comment\n42",
    r#"(LineComment "-- comment")
(Newline "\n")
(Number "42")
(Eof "")"#
  );
}

/// Inline comment at end of file (no trailing newline)
#[test]
fn base__inline_at_eof__basic__should_parse() {
  assert_token_stream!(
    "-- comment",
    r#"(LineComment "-- comment")
(Eof "")"#
  );
}

/// Inline comment without space after dashes
#[test]
fn base__inline_no_space__basic__should_parse() {
  assert_token_stream!(
    "--comment",
    r#"(LineComment "--comment")
(Eof "")"#
  );
}

/// Inline comment with nothing after dashes
#[test]
fn base__inline_empty__basic__should_parse() {
  assert_token_stream!(
    "--",
    r#"(LineComment "--")
(Eof "")"#
  );
}

/// Simple block comment
#[test]
fn base__block__basic__should_parse() {
  assert_token_stream!(
    "/* comment */",
    r#"(BlockComment "/* comment */")
(Eof "")"#
  );
}

/// Block comment with nested block comment
#[test]
fn base__block_nested__basic__should_parse() {
  assert_token_stream!(
    "/* /* nested */ */",
    r#"(BlockComment "/* /* nested */ */")
(Eof "")"#
  );
}

/// Empty block comment
#[test]
fn base__block_empty__basic__should_parse() {
  assert_token_stream!(
    "/**/",
    r#"(BlockComment "/**/")
(Eof "")"#
  );
}

/// Block comment spanning multiple lines
#[test]
fn base__block_with_newlines__basic__should_parse() {
  assert_token_stream!(
    "/* line1\nline2 */",
    r#"(BlockComment "/* line1\nline2 */")
(Eof "")"#
  );
}

/// Unterminated block comment emits diagnostic
#[test]
fn base__block_unterminated__should_emit_diagnostic() {
  let (output, diagnostics) = tokenize_and_diagnostic_snapshot::<TestDialect>("/* unterminated");
  assert!(
    output.starts_with("(BlockComment"),
    "expected BlockComment token"
  );
  assert!(
    !diagnostics.is_empty(),
    "expected diagnostic"
  );
}

/// Jinja-style block comment
#[test]
fn base__jinja__basic__should_parse() {
  assert_token_stream!(
    "{# jinja #}",
    r#"(BlockComment "{# jinja #}")
(Eof "")"#
  );
}

/// Multiple consecutive inline comments
#[test]
fn base__multiple_consecutive__basic__should_parse() {
  assert_token_stream!(
    "-- first\n-- second",
    r#"(LineComment "-- first")
(Newline "\n")
(LineComment "-- second")
(Eof "")"#
  );
}

/// Block comment followed by inline comment
#[test]
fn base__block_then_inline__basic__should_parse() {
  assert_token_stream!(
    "/* block */ -- inline",
    r#"(BlockComment "/* block */")
(Whitespace " ")
(LineComment "-- inline")
(Eof "")"#
  );
}

/// Three levels of nested block comments
#[test]
fn base__block_nested_three_deep__basic__should_parse() {
  assert_token_stream!(
    "/* /* /* deep */ */ */",
    r#"(BlockComment "/* /* /* deep */ */ */")
(Eof "")"#
  );
}

/// Unterminated jinja comment emits diagnostic
#[test]
fn base__jinja_unterminated__should_emit_diagnostic() {
  let (output, diagnostics) = tokenize_and_diagnostic_snapshot::<TestDialect>("{# no close");
  assert!(
    output.starts_with("(BlockComment"),
    "expected BlockComment token"
  );
  assert!(
    !diagnostics.is_empty(),
    "expected diagnostic"
  );
}

/// Inline comment immediately followed by newline (empty body)
#[test]
fn base__inline_empty_then_newline__basic__should_parse() {
  assert_token_stream!(
    "--\n42",
    r#"(LineComment "--")
(Newline "\n")
(Number "42")
(Eof "")"#
  );
}

/// `/*/` opens a block comment (not `/*` + `/`), closed by next `*/`
#[test]
fn base__block_comment_tricky_open__basic__should_parse() {
  assert_token_stream!(
    "1 /*/2 */",
    r#"(Number "1")
(Whitespace " ")
(BlockComment "/*/2 */")
(Eof "")"#
  );
}

/// Block comment between two numbers
#[test]
fn base__block_comment_between_numbers__basic__should_parse() {
  assert_token_stream!(
    "1/* */2",
    r#"(Number "1")
(BlockComment "/* */")
(Number "2")
(Eof "")"#
  );
}

/// Block comment between two identifiers
#[test]
fn base__block_comment_between_identifiers__basic__should_parse() {
  assert_token_stream!(
    "a/**/b",
    r#"(Identifier "a")
(BlockComment "/**/")
(Identifier "b")
(Eof "")"#
  );
}
