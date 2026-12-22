use super::*;

/// BigQuery ALTER VIEW v SET OPTIONS (...)
#[test]
fn bigquery__alter_view__set_options__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "ALTER VIEW v SET OPTIONS (description='text')",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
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
        (Eq "="))
      (StringLiteral
        (String "'text'")))
    (RParen ")")))"#
  );
}

/// BigQuery ALTER MATERIALIZED VIEW v SET OPTIONS (...)
#[test]
fn bigquery__alter_materialized_view__set_options__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "ALTER MATERIALIZED VIEW v SET OPTIONS (enable_refresh=TRUE)",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordMaterialized "MATERIALIZED")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordOptions "OPTIONS")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "enable_refresh")
      (Operator
        (Eq "="))
      (BooleanLiteral
        (KeywordTrue "TRUE")))
    (RParen ")")))"#
  );
}
