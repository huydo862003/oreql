use super::*;

#[test]
fn duckdb__create_macro__scalar__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE MACRO add(a, b) AS a + b",
    r#"(CreateMacroStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordMacro "MACRO")
  (Whitespace " ")
  (KeywordAdd "add")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "a")
    (Operator
      (Whitespace " ")
      (Plus "+"))
    (Whitespace " ")
    (Identifier "b")))"#
  );
}

#[test]
fn duckdb__create_macro__scalar_or_replace__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE OR REPLACE MACRO add(a, b) AS a + b",
    r#"(CreateMacroStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordMacro "MACRO")
  (Whitespace " ")
  (KeywordAdd "add")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "a")
    (Operator
      (Whitespace " ")
      (Plus "+"))
    (Whitespace " ")
    (Identifier "b")))"#
  );
}

#[test]
fn duckdb__create_macro__with_default_param__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE MACRO greet(name := 'World') AS 'Hello ' || name",
    r#"(CreateMacroStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordMacro "MACRO")
  (Whitespace " ")
  (Identifier "greet")
  (LParen "(")
  (Identifier "name")
  (Whitespace " ")
  (ColonEq ":=")
  (StringLiteral
    (Whitespace " ")
    (String "'World'"))
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (BinaryExpression
    (StringLiteral
      (Whitespace " ")
      (String "'Hello '"))
    (Operator
      (Whitespace " ")
      (DPipe "||"))
    (Whitespace " ")
    (Identifier "name")))"#
  );
}
