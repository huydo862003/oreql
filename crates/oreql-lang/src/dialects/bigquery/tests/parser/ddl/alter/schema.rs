use super::*;

/// BigQuery ALTER SCHEMA ... SET OPTIONS (...)
#[test]
fn bigquery__alter_schema__set_options__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "ALTER SCHEMA my_dataset SET OPTIONS (description = 'desc')",
    r#"(AlterSchemaStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "my_dataset")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordOptions "OPTIONS")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "description")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'desc'")))
    (RParen ")")))"#
  );
}
