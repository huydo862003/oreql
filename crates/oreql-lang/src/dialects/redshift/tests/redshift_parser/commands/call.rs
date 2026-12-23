use super::*;

#[test]
fn redshift__call__with_args__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CALL myproc(1, 'hello')",
    r#"(CallStatement
  (KeywordCall "CALL")
  (Whitespace " ")
  (Identifier "myproc")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'hello'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__call__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CALL my_proc(1, 'arg')",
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
    (String "'arg'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__call__out_param__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CALL get_result(1, 'hello', NULL)",
    r#"(CallStatement
  (KeywordCall "CALL")
  (Whitespace " ")
  (Identifier "get_result")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'hello'"))
  (Comma ",")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL"))
  (RParen ")"))"#
  );
}
