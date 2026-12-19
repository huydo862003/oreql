use super::*;

#[test]
fn base__create_type__as_composite__should_parse() {
  assert_tree!(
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
