use super::*;

#[test]
fn redshift__rls_policy__create__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE RLS POLICY policy1 WITH (userid INT) USING (userid = current_user::INT)",
    r#"(CreateRlsPolicyStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordRls "RLS")
  (Whitespace " ")
  (KeywordPolicy "POLICY")
  (Whitespace " ")
  (Identifier "policy1")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (LParen "(")
  (Identifier "userid")
  (Whitespace " ")
  (KeywordInt "INT")
  (RParen ")")
  (Whitespace " ")
  (KeywordUsing "USING")
  (Whitespace " ")
  (LParen "(")
  (Identifier "userid")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (KeywordCurrentUser "current_user")
  (DColon "::")
  (KeywordInt "INT")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__rls_policy__drop__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP RLS POLICY IF EXISTS policy1",
    r#"(DropRlsPolicyStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordRls "RLS")
  (Whitespace " ")
  (KeywordPolicy "POLICY")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "policy1"))"#
  );
}

#[test]
fn redshift__rls_policy__attach__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ATTACH RLS POLICY policy1 ON t TO alice",
    r#"(AttachPolicyStatement
  (KeywordAttach "ATTACH")
  (Whitespace " ")
  (KeywordRls "RLS")
  (Whitespace " ")
  (KeywordPolicy "POLICY")
  (Whitespace " ")
  (Identifier "policy1")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "alice"))"#
  );
}

#[test]
fn redshift__rls_policy__detach__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DETACH RLS POLICY policy1 ON t FROM alice",
    r#"(DetachPolicyStatement
  (KeywordDetach "DETACH")
  (Whitespace " ")
  (KeywordRls "RLS")
  (Whitespace " ")
  (KeywordPolicy "POLICY")
  (Whitespace " ")
  (Identifier "policy1")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "alice"))"#
  );
}
