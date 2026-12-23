use super::*;

#[test]
fn redshift__md5__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "MD5(col)",
    r#"(CallExpression
  (Identifier "MD5")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__sha1__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "SHA1(col)",
    r#"(CallExpression
  (Identifier "SHA1")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__sha2__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "SHA2(col, 256)",
    r#"(CallExpression
  (Identifier "SHA2")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "256"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__url_encode__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "URL_ENCODE(col)",
    r#"(CallExpression
  (Identifier "URL_ENCODE")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__url_decode__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "URL_DECODE(col)",
    r#"(CallExpression
  (Identifier "URL_DECODE")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__to_hex__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TO_HEX(255)",
    r#"(CallExpression
  (Identifier "TO_HEX")
  (LParen "(")
  (NumberLiteral
    (Number "255"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__strtol__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "STRTOL('ff', 16)",
    r#"(CallExpression
  (Identifier "STRTOL")
  (LParen "(")
  (StringLiteral
    (String "'ff'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "16"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__to_ascii__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TO_ASCII(col, 'UTF8')",
    r#"(CallExpression
  (Identifier "TO_ASCII")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'UTF8'"))
  (RParen ")"))"#
  );
}
