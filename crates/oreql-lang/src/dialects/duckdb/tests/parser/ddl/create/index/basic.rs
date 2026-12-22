use super::*;

/// DuckDB CREATE INDEX basic
#[test]
fn duckdb__create_index__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE INDEX idx ON t (col)",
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
    (Identifier "col"))
  (RParen ")"))"#
  );
}

/// DuckDB CREATE UNIQUE INDEX
#[test]
fn duckdb__create_index__unique__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE UNIQUE INDEX idx ON t (col)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUnique "UNIQUE")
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
    (Identifier "col"))
  (RParen ")"))"#
  );
}

/// DuckDB DROP INDEX
#[test]
fn duckdb__drop_index__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DROP INDEX idx",
    r#"(DropIndexStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx"))"#
  );
}

/// DuckDB CREATE INDEX using ART index type
#[test]
fn duckdb__create_index__using_art__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE INDEX idx ON t USING ART (col)",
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
  (KeywordUsing "USING")
  (Whitespace " ")
  (Identifier "ART")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "col"))
  (RParen ")"))"#
  );
}
