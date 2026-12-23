use super::*;

#[test]
fn redshift__upper__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "UPPER(col)",
    r#"(CallExpression
  (Identifier "UPPER")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__lower__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "LOWER(col)",
    r#"(CallExpression
  (Identifier "LOWER")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__initcap__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "INITCAP(col)",
    r#"(CallExpression
  (Identifier "INITCAP")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}
