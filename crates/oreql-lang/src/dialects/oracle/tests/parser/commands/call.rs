use super::*;

/// Oracle CALL with single-char procedure name and string arg
#[test]
fn oracle__call_procedure__should_parse() {
  assert_tree!(
    OracleDialect,
    "CALL p(1, 'x')",
    r#"(CallStatement
  (KeywordCall "CALL")
  (Whitespace " ")
  (Identifier "p")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'x'"))
  (RParen ")"))"#
  );
}

/// Oracle CALL statement for invoking stored procedures (Oracle 12c+)
#[test]
fn oracle__call__procedure__should_parse() {
  assert_tree!(
    OracleDialect,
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
