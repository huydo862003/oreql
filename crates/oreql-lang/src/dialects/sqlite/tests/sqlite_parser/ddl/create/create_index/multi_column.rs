use super::*;

/// CREATE INDEX on multiple columns
#[test]
fn sqlite__create_index_statement__with_multiple_columns__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE INDEX idx ON t (a, b)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "a"))
  (Comma ",")
  (OrderedExpression
    (Whitespace " ")
    (Identifier "b"))
  (RParen ")"))"#
  );
}

/// CREATE INDEX with explicit ASC and DESC ordering on each column
#[test]
fn sqlite__create_index_statement__with_mixed_asc_desc_column_ordering__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE INDEX idx ON t (a ASC, b DESC)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "a")
    (Whitespace " ")
    (KeywordAsc "ASC"))
  (Comma ",")
  (OrderedExpression
    (Whitespace " ")
    (Identifier "b")
    (Whitespace " ")
    (KeywordDesc "DESC"))
  (RParen ")"))"#
  );
}
