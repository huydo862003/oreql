use super::*;

#[test]
fn redshift__len__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "LEN(col)",
    r#"(CallExpression
  (Identifier "LEN")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__length__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "LENGTH(col)",
    r#"(CallExpression
  (Identifier "LENGTH")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__octet_length__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "OCTET_LENGTH(col)",
    r#"(CallExpression
  (Identifier "OCTET_LENGTH")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__textlen__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TEXTLEN(col)",
    r#"(CallExpression
  (Identifier "TEXTLEN")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__char_length__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CHAR_LENGTH(col)",
    r#"(CallExpression
  (Identifier "CHAR_LENGTH")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__character_length__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CHARACTER_LENGTH(col)",
    r#"(CallExpression
  (Identifier "CHARACTER_LENGTH")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__bit_length__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "BIT_LENGTH(col)",
    r#"(CallExpression
  (Identifier "BIT_LENGTH")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}
