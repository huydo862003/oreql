use super::*;

/// CREATE TABLE with GENERATED ALWAYS AS VIRTUAL column constraint
#[test]
fn sqlite__create_table__generated_column_virtual__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER, b INTEGER GENERATED ALWAYS AS (a * 2) VIRTUAL)",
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
      (KeywordInteger "INTEGER")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER"))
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
      (KeywordVirtual "VIRTUAL")))
  (RParen ")"))"#
  );
}

/* generated column - shorthand AS */

/// CREATE TABLE with AS shorthand for generated column
#[test]
fn sqlite__create_table__generated_column_shorthand_as__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER, b INTEGER AS (a * 2))",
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
      (KeywordInteger "INTEGER")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER"))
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
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/* generated column */

/// CREATE TABLE with GENERATED ALWAYS AS column constraint
#[test]
fn sqlite__create_table__generated_column__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a TEXT GENERATED ALWAYS AS (upper(b)) STORED)",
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
        (CallExpression
          (Identifier "upper")
          (LParen "(")
          (Identifier "b")
          (RParen ")"))
        (RParen ")"))
      (Whitespace " ")
      (KeywordStored "STORED")))
  (RParen ")"))"#
  );
}
