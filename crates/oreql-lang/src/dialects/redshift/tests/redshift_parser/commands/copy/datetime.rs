use super::*;

#[test]
fn redshift__copy__dateformat__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' DATEFORMAT 'YYYY-MM-DD'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (String "'s3://bucket/key'")
  (Whitespace " ")
  (Identifier "IAM_ROLE")
  (Whitespace " ")
  (String "'arn'")
  (Whitespace " ")
  (Identifier "DATEFORMAT")
  (Whitespace " ")
  (String "'YYYY-MM-DD'"))"#
  );
}

#[test]
fn redshift__copy__timeformat__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' TIMEFORMAT 'YYYY-MM-DD HH:MI:SS'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (String "'s3://bucket/key'")
  (Whitespace " ")
  (Identifier "IAM_ROLE")
  (Whitespace " ")
  (String "'arn'")
  (Whitespace " ")
  (Identifier "TIMEFORMAT")
  (Whitespace " ")
  (String "'YYYY-MM-DD HH:MI:SS'"))"#
  );
}

#[test]
fn redshift__copy__dateformat_auto__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' DATEFORMAT 'auto'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (String "'s3://bucket/key'")
  (Whitespace " ")
  (Identifier "IAM_ROLE")
  (Whitespace " ")
  (String "'arn'")
  (Whitespace " ")
  (Identifier "DATEFORMAT")
  (Whitespace " ")
  (String "'auto'"))"#
  );
}

#[test]
fn redshift__copy__timeformat_epochsecs__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' TIMEFORMAT 'epochsecs'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (String "'s3://bucket/key'")
  (Whitespace " ")
  (Identifier "IAM_ROLE")
  (Whitespace " ")
  (String "'arn'")
  (Whitespace " ")
  (Identifier "TIMEFORMAT")
  (Whitespace " ")
  (String "'epochsecs'"))"#
  );
}
