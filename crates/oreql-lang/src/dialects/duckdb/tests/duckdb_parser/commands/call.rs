use super::*;

#[test]
fn duckdb__call__procedure__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CALL my_proc(1, 'a')",
    r#"(CallStatement
  (KeywordCall "CALL")
  (Whitespace " ")
  (Identifier "my_proc")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'a'"))
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__call__procedure__no_args__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CALL my_proc()",
    r#"(CallStatement
  (KeywordCall "CALL")
  (Whitespace " ")
  (Identifier "my_proc")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__call__procedure__schema_qualified__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CALL main.my_proc()",
    r#"(CallStatement
  (KeywordCall "CALL")
  (DotExpression
    (Whitespace " ")
    (Identifier "main")
    (Dot ".")
    (Identifier "my_proc"))
  (LParen "(")
  (RParen ")"))"#
  );
}
