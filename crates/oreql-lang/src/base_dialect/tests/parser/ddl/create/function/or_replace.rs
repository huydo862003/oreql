use super::*;

#[test]
fn base__create_function__with_or_replace__should_parse() {
  assert_tree!(
    "CREATE OR REPLACE FUNCTION f() RETURNS INT BEGIN RETURN 1; END",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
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
  (KeywordReturn "RETURN")
  (Whitespace " ")
  (Number "1")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

#[test]
fn base__create_function__or_replace_with_params__should_parse() {
  assert_tree!(
    "CREATE OR REPLACE FUNCTION get_sum(a INT, b INT) RETURNS INT BEGIN RETURN a + b; END",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "get_sum")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "b")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordReturn "RETURN")
  (Whitespace " ")
  (Identifier "a")
  (Whitespace " ")
  (Plus "+")
  (Whitespace " ")
  (Identifier "b")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

#[test]
fn base__create_function__or_replace_no_params__should_parse() {
  assert_tree!(
    "CREATE OR REPLACE FUNCTION now_ts() RETURNS TIMESTAMP BEGIN RETURN CURRENT_TIMESTAMP; END",
    r#"(CreateFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "now_ts")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (DataType
    (Whitespace " ")
    (KeywordTimestamp "TIMESTAMP"))
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordReturn "RETURN")
  (Whitespace " ")
  (KeywordCurrentTimestamp "CURRENT_TIMESTAMP")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
