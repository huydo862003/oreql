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
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordStruct "STRUCT")
  (LParen "(")
  (Identifier "x")
  (Whitespace " ")
  (KeywordFloat "FLOAT")
  (Comma ",")
  (Whitespace " ")
  (Identifier "y")
  (Whitespace " ")
  (KeywordFloat "FLOAT")
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__create_type__union__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE TYPE many_types AS UNION(num INTEGER, str VARCHAR)",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordUnion "UNION")
  (LParen "(")
  (Identifier "num")
  (Whitespace " ")
  (KeywordInt "INTEGER")
  (Comma ",")
  (Whitespace " ")
  (Identifier "str")
  (Whitespace " ")
  (KeywordVarchar "VARCHAR")
  (RParen ")"))"#
  );
}
