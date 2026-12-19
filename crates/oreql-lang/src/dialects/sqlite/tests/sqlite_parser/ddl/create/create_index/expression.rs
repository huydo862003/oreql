use super::*;

/// CREATE INDEX with a function call expression indexes a computed value
#[test]
fn sqlite__create_index_statement__with_function_call_expression__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE INDEX idx ON t (lower(a))",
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
    (CallExpression
      (Identifier "lower")
      (LParen "(")
      (Identifier "a")
      (RParen ")")))
  (RParen ")"))"#
  );
}

/// CREATE INDEX with COLLATE specification controls sort order for the indexed column
#[test]
fn sqlite__create_index_statement__with_collate_specification__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE INDEX idx ON t (a COLLATE NOCASE)",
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
    (BinaryExpression
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (KeywordCollate "COLLATE"))
      (Whitespace " ")
      (Identifier "NOCASE")))
  (RParen ")"))"#
  );
}
