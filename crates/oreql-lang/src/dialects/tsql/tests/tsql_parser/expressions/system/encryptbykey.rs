use super::*;

#[test]
fn tsql__expressions__encryptbykey__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ENCRYPTBYKEY(KEY_GUID('MyKey'), N'secret')",
    r#"(CallExpression
  (Identifier "ENCRYPTBYKEY")
  (LParen "(")
  (CallExpression
    (Identifier "KEY_GUID")
    (LParen "(")
    (StringLiteral
      (String "'MyKey'"))
    (RParen ")"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "N'secret'"))
  (RParen ")"))"#
  );
}
