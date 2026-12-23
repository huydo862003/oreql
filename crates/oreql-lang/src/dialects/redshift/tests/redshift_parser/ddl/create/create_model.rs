use super::*;

#[test]
fn redshift__create_model__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE MODEL m FROM (SELECT a, b FROM t) TARGET b FUNCTION predict IAM_ROLE 'arn'",
    r#"(CreateModelStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordModel "MODEL")
  (Whitespace " ")
  (Identifier "m")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (LParen "(")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "t")
  (RParen ")")
  (Whitespace " ")
  (Identifier "TARGET")
  (Whitespace " ")
  (Identifier "b")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "predict")
  (Whitespace " ")
  (Identifier "IAM_ROLE")
  (Whitespace " ")
  (String "'arn'"))"#
  );
}
