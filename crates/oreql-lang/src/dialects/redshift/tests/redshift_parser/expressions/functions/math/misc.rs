use super::*;

#[test]
fn redshift__ceiling__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CEILING(col)",
    r#"(CallExpression
  (Identifier "CEILING")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__hash__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "HASH(col)",
    r#"(CallExpression
  (Identifier "HASH")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__width_bucket__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "WIDTH_BUCKET(col, 0, 100, 10)",
    r#"(CallExpression
  (Identifier "WIDTH_BUCKET")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "100"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__checksum__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CHECKSUM(col)",
    r#"(CallExpression
  (Identifier "CHECKSUM")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__fnv_hash__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "FNV_HASH(col)",
    r#"(CallExpression
  (Identifier "FNV_HASH")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}
