use super::*;

#[test]
fn redshift__alter_masking_policy__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER MASKING POLICY mask_ssn WITH (ssn VARCHAR) USING (NULLIFY(ssn))",
    r#"(AlterMaskingPolicyStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordMasking "MASKING")
  (Whitespace " ")
  (KeywordPolicy "POLICY")
  (Whitespace " ")
  (Identifier "mask_ssn")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (LParen "(")
  (Identifier "ssn")
  (Whitespace " ")
  (KeywordVarchar "VARCHAR")
  (RParen ")")
  (Whitespace " ")
  (KeywordUsing "USING")
  (Whitespace " ")
  (LParen "(")
  (Identifier "NULLIFY")
  (LParen "(")
  (Identifier "ssn")
  (RParen ")")
  (RParen ")"))"#
  );
}
