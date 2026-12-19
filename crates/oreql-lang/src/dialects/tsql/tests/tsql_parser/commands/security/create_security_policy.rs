use super::*;

#[test]
fn tsql__commands__create_security_policy__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE SECURITY POLICY sec.FilterPolicy ADD FILTER PREDICATE sec.fn_predicate(TenantId) ON dbo.Orders WITH (STATE = ON)",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSecurity "SECURITY")
  (Whitespace " ")
  (Identifier "POLICY")
  (TableReference
    (Whitespace " ")
    (Identifier "sec")
    (Dot ".")
    (Identifier "FilterPolicy"))
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordFilter "FILTER")
  (Whitespace " ")
  (Identifier "PREDICATE")
  (TableReference
    (Whitespace " ")
    (Identifier "sec")
    (Dot ".")
    (Identifier "fn_predicate"))
  (LParen "(")
  (Identifier "TenantId")
  (RParen ")")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "Orders"))
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "STATE")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (KeywordOn "ON"))
    (RParen ")")))"#
  );
}
