use super::*;

/// BigQuery CALL with identifier arguments
#[test]
fn bigquery__call__with_identifier_args__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CALL my_procedure(arg1, arg2)",
    r#"(CallStatement
  (KeywordCall "CALL")
  (Whitespace " ")
  (Identifier "my_procedure")
  (LParen "(")
  (Identifier "arg1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "arg2")
  (RParen ")"))"#
  );
}

/// BigQuery CALL statement for invoking stored procedures
#[test]
fn bigquery__call__procedure__should_parse() {
  assert_tree!(
    BigqueryDialect,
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
