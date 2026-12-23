use super::*;

/// CREATE TABLE with UNIQUE column constraint
#[test]
fn sqlite__create_table__unique_constraint__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER UNIQUE)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER"))
    (UniqueConstraint
      (Whitespace " ")
      (KeywordUnique "UNIQUE")))
  (RParen ")"))"#
  );
}

/* check constraint */

/// CREATE TABLE with CHECK column constraint
#[test]
fn sqlite__create_table__check_constraint__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER CHECK(a > 0))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER"))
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
fn sqlite__create_table__collate_constraint__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a TEXT COLLATE NOCASE)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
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
