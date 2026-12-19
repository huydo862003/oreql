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
  (TypeReference
    (Whitespace " ")
    (Identifier "point"))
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
