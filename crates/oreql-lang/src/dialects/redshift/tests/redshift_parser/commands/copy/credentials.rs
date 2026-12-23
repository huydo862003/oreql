use super::*;

#[test]
fn redshift__copy__iam_role__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn:aws:iam::123:role/MyRole'",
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
  (String "'arn:aws:iam::123:role/MyRole'"))"#
  );
}

#[test]
fn redshift__copy__credentials__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' CREDENTIALS 'aws_access_key_id=ID;aws_secret_access_key=KEY'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (String "'s3://bucket/key'")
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
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (String "'s3://bucket/key'")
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
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (String "'s3://bucket/key'")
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

#[test]
fn redshift__copy__access_key_credentials__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' ACCESS_KEY_ID 'AKID' SECRET_ACCESS_KEY 'SAK'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (String "'s3://bucket/key'")
  (Whitespace " ")
  (Identifier "ACCESS_KEY_ID")
  (Whitespace " ")
  (String "'AKID'")
  (Whitespace " ")
  (Identifier "SECRET_ACCESS_KEY")
  (Whitespace " ")
  (String "'SAK'"))"#
  );
}

#[test]
fn redshift__copy__access_key_with_token__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' ACCESS_KEY_ID 'AKID' SECRET_ACCESS_KEY 'SAK' SESSION_TOKEN 'tok'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (String "'s3://bucket/key'")
  (Whitespace " ")
  (Identifier "ACCESS_KEY_ID")
  (Whitespace " ")
  (String "'AKID'")
  (Whitespace " ")
  (Identifier "SECRET_ACCESS_KEY")
  (Whitespace " ")
  (String "'SAK'")
  (Whitespace " ")
  (Identifier "SESSION_TOKEN")
  (Whitespace " ")
  (String "'tok'"))"#
  );
}
