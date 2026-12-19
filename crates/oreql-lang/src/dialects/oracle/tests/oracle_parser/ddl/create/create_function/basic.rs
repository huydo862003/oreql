use super::*;

#[test]
fn oracle__create_function__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE FUNCTION f() RETURNS INT BEGIN RETURN 1; END",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (FunctionReference
    (Whitespace " ")
    (Identifier "f"))
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (Identifier "RETURN")
  (Whitespace " ")
  (Number "1")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
