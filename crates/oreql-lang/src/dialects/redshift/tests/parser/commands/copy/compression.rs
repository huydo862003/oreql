use super::*;

#[test]
fn redshift__copy__gzip__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' GZIP",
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
  (Identifier "GZIP"))"#
  );
}

#[test]
fn redshift__copy__encoding__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' ENCODING UTF8",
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
  (KeywordEncoding "ENCODING")
  (Whitespace " ")
  (Identifier "UTF8"))"#
  );
}

#[test]
fn redshift__copy__escape__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' ESCAPE",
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
  (KeywordEscape "ESCAPE"))"#
  );
}
