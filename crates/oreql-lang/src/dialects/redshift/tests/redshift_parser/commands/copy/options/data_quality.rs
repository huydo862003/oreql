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
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (String "'s3://bucket/key'")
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
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (String "'s3://bucket/key'")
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
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (String "'s3://bucket/key'")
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
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (String "'s3://bucket/key'")
  (Whitespace " ")
  (Identifier "IAM_ROLE")
  (Whitespace " ")
  (String "'arn'")
  (Whitespace " ")
  (Identifier "REMOVEQUOTES"))"#
  );
}

#[test]
fn redshift__copy__truncatecolumns__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' TRUNCATECOLUMNS",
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
  (Identifier "TRUNCATECOLUMNS"))"#
  );
}

#[test]
fn redshift__copy__fillrecord__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' FILLRECORD",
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
  (Identifier "FILLRECORD"))"#
  );
}

#[test]
fn redshift__copy__ignoreblanklines__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' IGNOREBLANKLINES",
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
  (Identifier "IGNOREBLANKLINES"))"#
  );
}

#[test]
fn redshift__copy__acceptinvchars__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' ACCEPTINVCHARS '?'",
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
  (Identifier "ACCEPTINVCHARS")
  (Whitespace " ")
  (String "'?'"))"#
  );
}

#[test]
fn redshift__copy__blanksasnull__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' BLANKSASNULL",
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
  (Identifier "BLANKSASNULL"))"#
  );
}

#[test]
fn redshift__copy__emptyasnull__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' EMPTYASNULL",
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
  (Identifier "EMPTYASNULL"))"#
  );
}

#[test]
fn redshift__copy__roundec__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' ROUNDEC",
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
  (Identifier "ROUNDEC"))"#
  );
}

#[test]
fn redshift__copy__trimblanks__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' TRIMBLANKS",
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
  (Identifier "TRIMBLANKS"))"#
  );
}
