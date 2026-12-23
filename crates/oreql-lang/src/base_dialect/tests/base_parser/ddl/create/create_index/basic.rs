use super::*;

#[test]
fn base__create_index__with_single_column__should_parse() {
  assert_tree!(
    "CREATE INDEX idx ON t (a)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "a"))
  (RParen ")"))"#
  );
}

/// CREATE INDEX CONCURRENTLY - non-blocking index build (high-consensus)
#[test]
fn base__create_index__concurrently__should_parse() {
  assert_tree!(
    "CREATE INDEX CONCURRENTLY idx ON t (a)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (KeywordConcurrently "CONCURRENTLY")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "a"))
  (RParen ")"))"#
  );
}

/// CREATE INDEX with INCLUDE columns - ISO SQL T056 / high-consensus covering index
#[test]
fn base__create_index__with_include_columns__should_parse() {
  assert_tree!(
    "CREATE INDEX idx ON t (a) INCLUDE (b, c)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "a"))
  (RParen ")")
  (Whitespace " ")
  (KeywordInclude "INCLUDE")
  (Whitespace " ")
  (LParen "(")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}
