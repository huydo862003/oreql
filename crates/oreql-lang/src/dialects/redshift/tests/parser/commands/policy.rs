use super::*;

/// Redshift ATTACH RLS POLICY attaches a row-level security policy to a table
#[test]
fn redshift__attach_policy__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ATTACH RLS POLICY my_policy ON t TO PUBLIC",
    r#"(AttachPolicyStatement
  (KeywordAttach "ATTACH")
  (Whitespace " ")
  (KeywordRls "RLS")
  (Whitespace " ")
  (KeywordPolicy "POLICY")
  (Whitespace " ")
  (Identifier "my_policy")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (KeywordPublic "PUBLIC"))"#
  );
}

/// Redshift DETACH RLS POLICY detaches a row-level security policy from a table
#[test]
fn redshift__detach_policy__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DETACH RLS POLICY my_policy ON t FROM PUBLIC",
    r#"(DetachPolicyStatement
  (KeywordDetach "DETACH")
  (Whitespace " ")
  (KeywordRls "RLS")
  (Whitespace " ")
  (KeywordPolicy "POLICY")
  (Whitespace " ")
  (Identifier "my_policy")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (KeywordPublic "PUBLIC"))"#
  );
}
