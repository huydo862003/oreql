use super::*;

/// CREATE TYPE AS base_type - ISO SQL distinct type (SQL:1999 UDT)
#[test]
fn base__create_type__as_distinct__should_parse() {
  assert_tree!(
    "CREATE TYPE euro AS FLOAT",
    r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "euro")
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (KeywordFloat "FLOAT")))"#
  );
}

/// CREATE TYPE AS base_type with precision - ISO SQL distinct type
#[test]
fn base__create_type__as_distinct_with_precision__should_parse() {
  assert_tree!(
    "CREATE TYPE currency AS NUMERIC(18,2)",
    r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "currency")
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (KeywordNumeric "NUMERIC")
    (DataTypeParameter
      (LParen "(")
      (NumberLiteral
        (Number "18"))
      (Comma ",")
      (NumberLiteral
        (Number "2"))
      (RParen ")"))))"#
  );
}

#[test]
fn base__create_type__with_enum_values__should_parse() {
  assert_tree!(
    "CREATE TYPE mood AS ENUM ('sad', 'happy')",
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
  (String "'sad'")
  (Comma ",")
  (Whitespace " ")
  (String "'happy'")
  (RParen ")"))"#
  );
}
