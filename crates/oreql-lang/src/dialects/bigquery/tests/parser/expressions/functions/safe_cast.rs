use super::*;

/// BigQuery SAFE_CAST returns NULL on failure instead of error
#[test]
fn bigquery__expr__functions__safe_cast__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "SAFE_CAST(x AS INT64)",
    r#"(CallExpression
  (KeywordSafeCast "SAFE_CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordInt64 "INT64")))
  (RParen ")"))"#
  );
}
