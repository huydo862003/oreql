use super::*;

/// CREATE INDEX on a single column
#[test]
fn create_index() {
  assert_tree!(
    SqliteDialect,
    "CREATE INDEX idx ON t (a)",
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
    (ColumnReference
      (Identifier "a")))
  (RParen ")"))"#
  );
}

/* unique index */

/// CREATE UNIQUE INDEX on a single column
#[test]
fn unique_index() {
  assert_tree!(
    SqliteDialect,
    "CREATE UNIQUE INDEX idx ON t (a)",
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
    (ColumnReference
      (Identifier "a")))
  (RParen ")"))"#
  );
}

/* if not exists */

/// CREATE INDEX with IF NOT EXISTS
#[test]
fn if_not_exists() {
  assert_tree!(
    SqliteDialect,
    "CREATE INDEX IF NOT EXISTS idx ON t (a)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (KeywordIf "IF")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordExists "EXISTS")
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
    (ColumnReference
      (Identifier "a")))
  (RParen ")"))"#
  );
}

/* partial index */

/// CREATE INDEX with WHERE clause for partial index
#[test]
fn partial_index() {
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
    (ColumnReference
      (Identifier "a")))
  (RParen ")")
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))))"#
  );
}

/* multi-column index */

/// CREATE INDEX on multiple columns
#[test]
fn multi_column() {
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
    (ColumnReference
      (Identifier "a")))
  (Comma ",")
  (OrderedExpression
    (ColumnReference
      (Whitespace " ")
      (Identifier "b")))
  (RParen ")"))"#
  );
}

/* expression index */

/// CREATE INDEX with function call expression
#[test]
fn expression_index() {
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
    (FunctionCall
      (ColumnReference
        (Identifier "lower"))
      (LParen "(")
      (ColumnReference
        (Identifier "a"))
      (RParen ")")))
  (RParen ")"))"#
  );
}

/* collation in index */

/// CREATE INDEX with COLLATE on indexed column
#[test]
fn collation_index() {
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
      (ColumnReference
        (Identifier "a"))
      (Operator
        (Whitespace " ")
        (KeywordCollate "COLLATE"))
      (ColumnReference
        (Whitespace " ")
        (Identifier "NOCASE"))))
  (RParen ")"))"#
  );
}
