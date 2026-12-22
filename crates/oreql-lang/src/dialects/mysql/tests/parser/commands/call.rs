use super::*;

#[test]
fn mysql__call__procedure__should_parse() {
  assert_tree!(
    MysqlDialect,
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
fn mysql__call__schema_qualified__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CALL myschema.my_proc(1, 2)",
    r#"(CallStatement
  (KeywordCall "CALL")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "my_proc"))
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}
