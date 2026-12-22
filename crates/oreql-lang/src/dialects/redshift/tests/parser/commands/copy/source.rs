use super::*;

#[test]
fn redshift__copy__from_emr__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 'emr://j-ABCDEFGHIJK/mylog/*' IAM_ROLE 'arn'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (String "'emr://j-ABCDEFGHIJK/mylog/*'"))
  (Whitespace " ")
  (Identifier "IAM_ROLE")
  (Whitespace " ")
  (String "'arn'"))"#
  );
}

#[test]
fn redshift__copy__from_dynamodb__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 'dynamodb://my-table' IAM_ROLE 'arn' READRATIO 50",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (String "'dynamodb://my-table'"))
  (Whitespace " ")
  (Identifier "IAM_ROLE")
  (Whitespace " ")
  (String "'arn'")
  (Whitespace " ")
  (Identifier "READRATIO")
  (Whitespace " ")
  (Number "50"))"#
  );
}
