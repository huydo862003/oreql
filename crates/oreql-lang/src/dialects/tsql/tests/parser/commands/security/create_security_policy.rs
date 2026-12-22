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
  (DotExpression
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
  (DotExpression
    (Whitespace " ")
    (Identifier "sec")
    (Dot ".")
    (Identifier "fn_predicate"))
  (LParen "(")
  (Identifier "TenantId")
  (RParen ")")
  (Whitespace " ")
  (KeywordOn "ON")
  (DotExpression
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

#[test]
fn tsql__commands__security__create_security_policy__schema_qualified__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE SECURITY POLICY hr.SalaryPolicy ADD FILTER PREDICATE hr.fn_salary(EmployeeId) ON hr.Salary",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSecurity "SECURITY")
  (Whitespace " ")
  (Identifier "POLICY")
  (DotExpression
    (Whitespace " ")
    (Identifier "hr")
    (Dot ".")
    (Identifier "SalaryPolicy"))
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordFilter "FILTER")
  (Whitespace " ")
  (Identifier "PREDICATE")
  (DotExpression
    (Whitespace " ")
    (Identifier "hr")
    (Dot ".")
    (Identifier "fn_salary"))
  (LParen "(")
  (Identifier "EmployeeId")
  (RParen ")")
  (Whitespace " ")
  (KeywordOn "ON")
  (DotExpression
    (Whitespace " ")
    (Identifier "hr")
    (Dot ".")
    (Identifier "Salary")))"#
  );
}
