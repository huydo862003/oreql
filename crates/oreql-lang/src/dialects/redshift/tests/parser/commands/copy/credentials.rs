use super::*;

#[test]
fn redshift__copy__credentials__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' CREDENTIALS 'aws_access_key_id=ID;aws_secret_access_key=KEY'",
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
  (Identifier "CREDENTIALS")
  (Whitespace " ")
  (String "'aws_access_key_id=ID;aws_secret_access_key=KEY'"))"#
  );
}

#[test]
fn redshift__copy__access_key__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' ACCESS_KEY_ID 'key' SECRET_ACCESS_KEY 'secret'",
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
  (Identifier "ACCESS_KEY_ID")
  (Whitespace " ")
  (String "'key'")
  (Whitespace " ")
  (Identifier "SECRET_ACCESS_KEY")
  (Whitespace " ")
  (String "'secret'"))"#
  );
}

#[test]
fn redshift__copy__session_token__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' ACCESS_KEY_ID 'key' SECRET_ACCESS_KEY 'secret' SESSION_TOKEN 'token'",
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
  (Identifier "ACCESS_KEY_ID")
  (Whitespace " ")
  (String "'key'")
  (Whitespace " ")
  (Identifier "SECRET_ACCESS_KEY")
  (Whitespace " ")
  (String "'secret'")
  (Whitespace " ")
  (Identifier "SESSION_TOKEN")
  (Whitespace " ")
  (String "'token'"))"#
  );
}
