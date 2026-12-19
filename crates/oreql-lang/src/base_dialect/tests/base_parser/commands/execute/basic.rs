use super::*;

#[test]
fn base__execute__with_procedure_call__should_parse() {
  assert_tree!(
    "EXECUTE my_proc(1, 'a')",
    r#"(ExecuteStatement
  (KeywordExecute "EXECUTE")
  (FunctionReference
    (Whitespace " ")
    (Identifier "my_proc"))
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
fn base__execute__with_immediate__should_parse() {
  assert_tree!(
    "EXECUTE IMMEDIATE 'SELECT 1'",
    r#"(ExecuteStatement
  (KeywordExecute "EXECUTE")
  (Whitespace " ")
  (KeywordImmediate "IMMEDIATE")
  (StringLiteral
    (Whitespace " ")
    (String "'SELECT 1'")))"#
  );
}
