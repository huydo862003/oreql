use super::*;

#[test]
fn redshift__drop_masking_policy__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP MASKING POLICY mask_ssn",
    r#"(DropMaskingPolicyStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordMasking "MASKING")
  (Whitespace " ")
  (KeywordPolicy "POLICY")
  (Whitespace " ")
  (Identifier "mask_ssn"))"#
  );
}

#[test]
fn redshift__drop_masking_policy__if_exists__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DROP MASKING POLICY IF EXISTS mask_ssn",
    r#"(DropMaskingPolicyStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordMasking "MASKING")
  (Whitespace " ")
  (KeywordPolicy "POLICY")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "mask_ssn"))"#
  );
}
