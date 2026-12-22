use super::*;

#[test]
fn redshift__convert_timezone__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CONVERT_TIMEZONE('UTC', 'PST', dt)",
    r#"(CallExpression
  (Identifier "CONVERT_TIMEZONE")
  (LParen "(")
  (StringLiteral
    (String "'UTC'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'PST'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "dt")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__trunc_date__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TRUNC(GETDATE())",
    r#"(CallExpression
  (Identifier "TRUNC")
  (LParen "(")
  (CallExpression
    (Identifier "GETDATE")
    (LParen "(")
    (RParen ")"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__convert__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CONVERT(VARCHAR, col)",
    r#"(CallExpression
  (Identifier "CONVERT")
  (LParen "(")
  (KeywordVarchar "VARCHAR")
  (Comma ",")
  (Whitespace " ")
  (Identifier "col")
  (RParen ")"))"#
  );
}
