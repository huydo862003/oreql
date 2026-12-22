use super::*;

/// NORMALIZE(string) - ISO SQL T011 Unicode normalization, default form
#[test]
fn base__normalize__simple__should_parse() {
  assert_expression!(
    "NORMALIZE(name)",
    r#"(NormalizeExpression
  (KeywordNormalize "NORMALIZE")
  (LParen "(")
  (Identifier "name")
  (RParen ")"))"#
  );
}

/// NORMALIZE(string, NFC) - ISO SQL T011 Unicode normalization with explicit form
#[test]
fn base__normalize__with_form__should_parse() {
  assert_expression!(
    "NORMALIZE(name, NFC)",
    r#"(NormalizeExpression
  (KeywordNormalize "NORMALIZE")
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
fn base__normalize__nfd_form__should_parse() {
  assert_expression!(
    "NORMALIZE(col, NFD)",
    r#"(NormalizeExpression
  (KeywordNormalize "NORMALIZE")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (Whitespace " ")
  (Identifier "NFD")
  (RParen ")"))"#
  );
}
