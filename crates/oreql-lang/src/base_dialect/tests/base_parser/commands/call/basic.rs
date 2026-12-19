use super::*;

#[test]
fn base__call__with_arguments__should_parse() {
  assert_tree!(
    "CALL my_proc(1, 2)",
    r#"(CallStatement
  (KeywordCall "CALL")
  (FunctionReference
    (Whitespace " ")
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
