use super::*;

#[test]
fn base__create_type__as_composite__should_parse() {
  assert_tree!(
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
fn base__create_type__composite_other__should_parse() {
  assert_tree!(
    "CREATE TYPE address AS (street TEXT, city TEXT, zip VARCHAR(10))",
    r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "address")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "street")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "city")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "zip")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}
