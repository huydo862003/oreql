use super::*;

/// CALL with no arguments - ISO SQL F841
#[test]
fn base__call__no_args__should_parse() {
  assert_tree!(
    "CALL my_proc()",
    r#"(CallStatement
  (KeywordCall "CALL")
  (Whitespace " ")
  (Identifier "my_proc")
  (LParen "(")
  (RParen ")"))"#
  );
}

/// CALL schema-qualified procedure - ISO SQL F841
#[test]
fn base__call__schema_qualified__should_parse() {
  assert_tree!(
    "CALL schema1.my_proc(1)",
    r#"(CallStatement
  (KeywordCall "CALL")
  (DotExpression
    (Whitespace " ")
    (Identifier "schema1")
    (Dot ".")
    (Identifier "my_proc"))
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (RParen ")"))"#
  );
}

#[test]
fn base__call__with_arguments__should_parse() {
  assert_tree!(
    "CALL my_proc(1, 2)",
    r#"(CallStatement
  (KeywordCall "CALL")
  (Whitespace " ")
  (Identifier "my_proc")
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
