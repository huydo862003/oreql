use super::*;

#[test]
fn redshift__copy__from_s3__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (String "'s3://bucket/key'"))"#
  );
}

#[test]
fn redshift__copy__with_columns__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t (id, name) FROM 's3://bucket/key'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (Identifier "id")
  (Comma ",")
  (Whitespace " ")
  (Identifier "name")
  (RParen ")")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (String "'s3://bucket/key'"))"#
  );
}
