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
  (Whitespace " ")
  (Identifier "orders")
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

#[test]
fn postgres__create_policy__with_check__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE POLICY owner_policy ON records USING (user_id = current_user) WITH CHECK (user_id = current_user)",
    r#"(CreatePolicyStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordPolicy "POLICY")
  (Whitespace " ")
  (Identifier "owner_policy")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "records")
  (Whitespace " ")
  (KeywordUsing "USING")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "user_id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (CallExpression
        (Whitespace " ")
        (KeywordCurrentUser "current_user")))
    (RParen ")"))
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordCheck "CHECK")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "user_id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (CallExpression
        (Whitespace " ")
        (KeywordCurrentUser "current_user")))
    (RParen ")")))"#
  );
}

#[test]
fn postgres__create_policy__restrictive__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE POLICY p ON t AS RESTRICTIVE USING (active = true)",
    r#"(CreatePolicyStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordPolicy "POLICY")
  (Whitespace " ")
  (Identifier "p")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "RESTRICTIVE")
  (Whitespace " ")
  (KeywordUsing "USING")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "active")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (BooleanLiteral
        (Whitespace " ")
        (KeywordTrue "true")))
    (RParen ")")))"#
  );
}
