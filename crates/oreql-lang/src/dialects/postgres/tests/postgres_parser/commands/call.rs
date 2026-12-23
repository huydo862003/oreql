use super::*;

#[test]
fn postgres__call__procedure__should_parse() {
  assert_tree!(
    PostgresDialect,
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
fn postgres__call_procedure__schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CALL public.my_proc()",
    r#"(CallStatement
  (KeywordCall "CALL")
  (DotExpression
    (Whitespace " ")
    (KeywordPublic "public")
    (Dot ".")
    (Identifier "my_proc"))
  (LParen "(")
  (RParen ")"))"#
  );
}
