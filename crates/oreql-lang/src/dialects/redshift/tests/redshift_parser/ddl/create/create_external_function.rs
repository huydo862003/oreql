use super::*;

#[test]
fn redshift__create_external_function__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE EXTERNAL FUNCTION f(INT) RETURNS INT VOLATILE LAMBDA 'arn:aws:lambda:us-east-1:123:function:f' IAM_ROLE 'arn'",
    r#"(CreateExternalFunctionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f")
  (LParen "(")
  (KeywordInt "INT")
  (RParen ")")
  (Whitespace " ")
  (KeywordReturns "RETURNS")
  (Whitespace " ")
  (KeywordInt "INT")
  (Whitespace " ")
  (KeywordVolatile "VOLATILE")
  (Whitespace " ")
  (Identifier "LAMBDA")
  (Whitespace " ")
  (String "'arn:aws:lambda:us-east-1:123:function:f'")
  (Whitespace " ")
  (Identifier "IAM_ROLE")
  (Whitespace " ")
  (String "'arn'"))"#
  );
}
