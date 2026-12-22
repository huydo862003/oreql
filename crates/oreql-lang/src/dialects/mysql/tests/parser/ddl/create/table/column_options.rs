use super::*;

/// MySQL column INVISIBLE constraint
#[test]
fn mysql__create_table__column_invisible__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (id INT INVISIBLE)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (VisibilityConstraint
      (Whitespace " ")
      (KeywordInvisible "INVISIBLE")))
  (RParen ")"))"#
  );
}

/// MySQL column ON UPDATE CURRENT_TIMESTAMP - auto-update on row change
#[test]
fn mysql__create_table__column_on_update__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (updated_at DATETIME ON UPDATE CURRENT_TIMESTAMP)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "updated_at")
    (DataType
      (Whitespace " ")
      (KeywordDatetime "DATETIME"))
    (OnUpdateConstraint
      (Whitespace " ")
      (KeywordOn "ON")
      (Whitespace " ")
      (KeywordUpdate "UPDATE")
      (CallExpression
        (Whitespace " ")
        (KeywordCurrentTimestamp "CURRENT_TIMESTAMP"))))
  (RParen ")"))"#
  );
}

/// MySQL generated column AS (expr) VIRTUAL
#[test]
fn mysql__create_table__column_generated_virtual__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (a INT, b INT AS (a * 2) VIRTUAL)",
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
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (GeneratedExpressionConstraint
      (Whitespace " ")
      (KeywordAs "AS")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (BinaryExpression
          (Identifier "a")
          (Operator
            (Whitespace " ")
            (Star "*"))
          (NumberLiteral
            (Whitespace " ")
            (Number "2")))
        (RParen ")"))
      (Whitespace " ")
      (KeywordVirtual "VIRTUAL")))
  (RParen ")"))"#
  );
}

/// MySQL generated column GENERATED ALWAYS AS (expr) STORED
#[test]
fn mysql__create_table__column_generated_always_stored__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (a INT, b INT GENERATED ALWAYS AS (a * 2) STORED)",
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
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (GeneratedExpressionConstraint
      (Whitespace " ")
      (KeywordGenerated "GENERATED")
      (Whitespace " ")
      (KeywordAlways "ALWAYS")
      (Whitespace " ")
      (KeywordAs "AS")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (BinaryExpression
          (Identifier "a")
          (Operator
            (Whitespace " ")
            (Star "*"))
          (NumberLiteral
            (Whitespace " ")
            (Number "2")))
        (RParen ")"))
      (Whitespace " ")
      (KeywordStored "STORED")))
  (RParen ")"))"#
  );
}
