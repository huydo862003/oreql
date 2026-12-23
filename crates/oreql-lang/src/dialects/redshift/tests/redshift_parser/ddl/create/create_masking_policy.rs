use super::*;

#[test]
fn redshift__create_masking_policy__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE MASKING POLICY mask_ssn WITH (ssn VARCHAR) USING (NULLIFY(ssn))",
    r#"(CreateMaskingPolicyStatement
  (KeywordCreate "CREATE")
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

#[test]
fn redshift__create_masking_policy__output_type__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE MASKING POLICY mask_email WITH (email VARCHAR) RETURNS VARCHAR USING (CONCAT(SPLIT_PART(email, '@', 1), '@example.com'))",
    r#"(CreateMaskingPolicyStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordMasking "MASKING")
  (Whitespace " ")
  (KeywordPolicy "POLICY")
  (Whitespace " ")
  (Identifier "mask_email")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (LParen "(")
  (Identifier "email")
  (Whitespace " ")
  (KeywordVarchar "VARCHAR")
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (Whitespace " ")
  (KeywordVarchar "VARCHAR")
  (Whitespace " ")
  (KeywordUsing "USING")
  (Whitespace " ")
  (LParen "(")
  (Identifier "CONCAT")
  (LParen "(")
  (Identifier "SPLIT_PART")
  (LParen "(")
  (Identifier "email")
  (Comma ",")
  (Whitespace " ")
  (String "'@'")
  (Comma ",")
  (Whitespace " ")
  (Number "1")
  (RParen ")")
  (Comma ",")
  (Whitespace " ")
  (String "'@example.com'")
  (RParen ")")
  (RParen ")"))"#
  );
}
