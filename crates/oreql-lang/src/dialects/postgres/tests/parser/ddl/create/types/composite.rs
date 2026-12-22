use super::*;

/// CREATE TYPE AS composite (row type)
#[test]
fn postgres__create_type__composite__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TYPE point AS (x FLOAT, y FLOAT)",
    r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "point")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordFloat "FLOAT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "y")
    (DataType
      (Whitespace " ")
      (KeywordFloat "FLOAT")))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__create_type__composite_multi__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TYPE mycomposite AS (a INTEGER, b TEXT, c BOOLEAN)",
    r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "mycomposite")
  (Whitespace " ")
  (KeywordAs "AS")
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
      (KeywordText "TEXT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType
      (Whitespace " ")
      (KeywordBoolean "BOOLEAN")))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__create_type__composite_schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TYPE myschema.mytype AS (a INTEGER)",
    r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "mytype"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
  (RParen ")"))"#
  );
}
