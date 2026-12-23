use super::*;

#[test]
fn duckdb__create_type__enum__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TYPE mood AS ENUM ('happy', 'sad', 'neutral')",
    r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "mood")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordEnum "ENUM")
  (Whitespace " ")
  (LParen "(")
  (String "'happy'")
  (Comma ",")
  (Whitespace " ")
  (String "'sad'")
  (Comma ",")
  (Whitespace " ")
  (String "'neutral'")
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__create_type__struct__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TYPE point AS STRUCT(x FLOAT, y FLOAT)",
    r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "point")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordStruct "STRUCT")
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
fn duckdb__create_type__union__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TYPE many_types AS UNION(num INTEGER, str VARCHAR)",
    r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "many_types")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordUnion "UNION")
  (LParen "(")
  (ColumnDefinition
    (Identifier "num")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "str")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")))
  (RParen ")"))"#
  );
}
