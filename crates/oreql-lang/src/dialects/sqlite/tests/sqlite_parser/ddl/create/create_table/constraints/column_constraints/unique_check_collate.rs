use super::*;

/// CREATE TABLE with UNIQUE column constraint
#[test]
fn sqlite__unique_constraint() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER UNIQUE)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INTEGER"))
    (UniqueConstraint
      (Whitespace " ")
      (KeywordUnique "UNIQUE")))
  (RParen ")"))"#
  );
}

/* check constraint */

/// CREATE TABLE with CHECK column constraint
#[test]
fn sqlite__check_constraint() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER CHECK(a > 0))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INTEGER"))
    (CheckConstraint
      (Whitespace " ")
      (KeywordCheck "CHECK")
      (ParenExpression
        (LParen "(")
        (BinaryExpression
          (Identifier "a")
          (Operator
            (Whitespace " ")
            (Gt ">"))
          (NumberLiteral
            (Whitespace " ")
            (Number "0")))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/* collate constraint */

/// CREATE TABLE with COLLATE column constraint
#[test]
fn sqlite__collate_constraint() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a TEXT COLLATE NOCASE)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT"))
    (CollateConstraint
      (Whitespace " ")
      (KeywordCollate "COLLATE")
      (Whitespace " ")
      (Identifier "NOCASE")))
  (RParen ")"))"#
  );
}

/* references constraint */
