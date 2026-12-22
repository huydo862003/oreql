use super::*;

/// CREATE OR REPLACE FUNCTION
#[test]
fn postgres__create_function__or_replace__should_parse() {
  assert_tree!(
    PostgresDialect,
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
  (Identifier "RETURN")
  (Whitespace " ")
  (Number "1")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

#[test]
fn postgres__create_function__or_replace_with_params__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE OR REPLACE FUNCTION f(x INTEGER) RETURNS TEXT AS $$ SELECT x::TEXT $$ LANGUAGE SQL",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "SQL"))"#
  );
}

#[test]
fn postgres__create_function__or_replace_trigger__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE OR REPLACE FUNCTION trg_fn() RETURNS TRIGGER AS $$ BEGIN RETURN NEW; END $$ LANGUAGE plpgsql",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "plpgsql"))"#
  );
}
