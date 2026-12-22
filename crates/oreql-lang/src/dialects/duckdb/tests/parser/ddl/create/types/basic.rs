use super::*;

/// DuckDB CREATE TYPE AS ENUM
#[test]
fn duckdb__create_type__enum__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TYPE mood AS ENUM ('happy', 'sad')",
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
  (RParen ")"))"#
  );
}

/// DuckDB DROP TYPE
#[test]
fn duckdb__drop_type__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DROP TYPE IF EXISTS mood",
    r#"(DropTypeStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordType "TYPE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "mood"))"#
  );
}

/// DuckDB CREATE TYPE STRUCT
#[test]
fn duckdb__create_type__struct__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TYPE point AS STRUCT (x FLOAT, y FLOAT)",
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

/// DuckDB CREATE TYPE UNION
#[test]
fn duckdb__create_type__union__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TYPE my_union AS UNION (num INT, str VARCHAR)",
    r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "my_union")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordUnion "UNION")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "num")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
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

/// DuckDB CREATE TYPE AS ENUM for custom enum type DDL
#[test]
fn duckdb__ddl__create_type_enum__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TYPE color AS ENUM ('red', 'green', 'blue')",
    r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "color")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordEnum "ENUM")
  (Whitespace " ")
  (LParen "(")
  (String "'red'")
  (Comma ",")
  (Whitespace " ")
  (String "'green'")
  (Comma ",")
  (Whitespace " ")
  (String "'blue'")
  (RParen ")"))"#
  );
}
