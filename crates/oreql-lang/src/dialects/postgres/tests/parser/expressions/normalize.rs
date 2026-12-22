use super::*;

/// NORMALIZE(string) - ISO SQL T011 Unicode normalization, default form
#[test]
fn postgres__normalize__simple__should_parse() {
  assert_expression!(
    PostgresDialect,
    "NORMALIZE(name)",
    r#"(CallExpression
  (Identifier "NORMALIZE")
  (LParen "(")
  (Identifier "name")
  (RParen ")"))"#
  );
}

/// NORMALIZE(string, NFC) - ISO SQL T011 Unicode normalization with explicit form
#[test]
fn postgres__normalize__with_form__should_parse() {
  assert_expression!(
    PostgresDialect,
    "NORMALIZE(name, NFC)",
    r#"(CallExpression
  (Identifier "NORMALIZE")
  (LParen "(")
  (Identifier "name")
  (Comma ",")
  (Whitespace " ")
  (Identifier "NFC")
  (RParen ")"))"#
  );
}

/// NORMALIZE with NFD form - ISO SQL T011
#[test]
fn postgres__normalize__nfd_form__should_parse() {
  assert_expression!(
    PostgresDialect,
    "NORMALIZE(col, NFD)",
    r#"(CallExpression
  (Identifier "NORMALIZE")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (Whitespace " ")
  (Identifier "NFD")
  (RParen ")"))"#
  );
}
