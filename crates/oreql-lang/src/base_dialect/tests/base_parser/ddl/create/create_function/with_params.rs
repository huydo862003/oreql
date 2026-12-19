use super::*;

#[test]
fn base__create_function__with_params__should_parse() {
  assert_tree!(
    "CREATE FUNCTION f(x INTEGER) RETURNS INTEGER BEGIN RETURN x; END",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (FunctionReference
    (Whitespace " ")
    (Identifier "f"))
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordInt "INTEGER")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordInt "INTEGER"))
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (Identifier "RETURN")
  (Whitespace " ")
  (Identifier "x")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
