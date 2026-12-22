use super::*;

#[test]
fn redshift__copy__ignoreheader__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' IGNOREHEADER 1",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (String "'s3://bucket/key'"))
  (Whitespace " ")
  (Identifier "IAM_ROLE")
  (Whitespace " ")
  (String "'arn'")
  (Whitespace " ")
  (Identifier "IGNOREHEADER")
  (Whitespace " ")
  (Number "1"))"#
  );
}

#[test]
fn redshift__copy__maxerror__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' MAXERROR 10",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (String "'s3://bucket/key'"))
  (Whitespace " ")
  (Identifier "MAXERROR")
  (Whitespace " ")
  (Number "10"))"#
  );
}

#[test]
fn redshift__copy__null_as__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' NULL AS 'NULL'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (String "'s3://bucket/key'"))
  (Whitespace " ")
  (KeywordNull "NULL")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (String "'NULL'"))"#
  );
}

#[test]
fn redshift__copy__removequotes__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' REMOVEQUOTES",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (String "'s3://bucket/key'"))
  (Whitespace " ")
  (Identifier "IAM_ROLE")
  (Whitespace " ")
  (String "'arn'")
  (Whitespace " ")
  (Identifier "REMOVEQUOTES"))"#
  );
}
