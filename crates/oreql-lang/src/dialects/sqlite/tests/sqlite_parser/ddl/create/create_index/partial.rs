use super::*;

/// CREATE INDEX with WHERE clause creates a partial index covering only matching rows
#[test]
fn sqlite__create_index_statement__with_partial_where_clause__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE INDEX idx ON t (a) WHERE a > 0",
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
  (RParen ")")
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))))"#
  );
}

/// CREATE UNIQUE INDEX with WHERE clause creates a partial unique index
#[test]
fn sqlite__create_index_statement__with_unique_modifier_and_partial_where_clause__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE UNIQUE INDEX idx ON t (a) WHERE a IS NOT NULL",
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
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "a"))
  (RParen ")")
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (IsExpression
      (Whitespace " ")
      (Identifier "a")
      (Whitespace " ")
      (KeywordIs "IS")
      (Whitespace " ")
      (KeywordNot "NOT")
      (NullLiteral
        (Whitespace " ")
        (KeywordNull "NULL")))))"#
  );
}
