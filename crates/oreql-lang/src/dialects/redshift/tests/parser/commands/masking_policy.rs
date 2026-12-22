use super::*;

#[test]
fn redshift__masking_policy__attach__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ATTACH MASKING POLICY mask_ssn ON users(ssn) TO PUBLIC",
    r#"(AttachPolicyStatement
  (KeywordAttach "ATTACH")
  (Whitespace " ")
  (KeywordMasking "MASKING")
  (Whitespace " ")
  (KeywordPolicy "POLICY")
  (Whitespace " ")
  (Identifier "mask_ssn")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "users")
  (LParen "(")
  (Identifier "ssn")
  (RParen ")")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (KeywordPublic "PUBLIC"))"#
  );
}

#[test]
fn redshift__attach_masking_policy__with_priority__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ATTACH MASKING POLICY mask_ssn ON users(ssn) TO ROLE analyst PRIORITY 10",
    r#"(AttachPolicyStatement
  (KeywordAttach "ATTACH")
  (Whitespace " ")
  (KeywordMasking "MASKING")
  (Whitespace " ")
  (KeywordPolicy "POLICY")
  (Whitespace " ")
  (Identifier "mask_ssn")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "users")
  (LParen "(")
  (Identifier "ssn")
  (RParen ")")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "analyst")
  (Whitespace " ")
  (Identifier "PRIORITY")
  (Whitespace " ")
  (Number "10"))"#
  );
}

#[test]
fn redshift__masking_policy__detach__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DETACH MASKING POLICY mask_ssn ON users(ssn) FROM PUBLIC",
    r#"(DetachPolicyStatement
  (KeywordDetach "DETACH")
  (Whitespace " ")
  (KeywordMasking "MASKING")
  (Whitespace " ")
  (KeywordPolicy "POLICY")
  (Whitespace " ")
  (Identifier "mask_ssn")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "users")
  (LParen "(")
  (Identifier "ssn")
  (RParen ")")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (KeywordPublic "PUBLIC"))"#
  );
}
