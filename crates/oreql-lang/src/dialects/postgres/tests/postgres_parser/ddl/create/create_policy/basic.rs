use super::*;

#[test]
fn postgres__create_policy__for_select_using__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE POLICY tenant_isolation ON orders FOR SELECT USING (tenant_id = 1)",
    r#"(CreatePolicyStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordPolicy "POLICY")
  (Whitespace " ")
  (Identifier "tenant_isolation")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "orders"))
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (KeywordUsing "USING")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "tenant_id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))
    (RParen ")")))"#
  );
}
