use super::*;

#[test]
fn redshift__unload__delimiter__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' DELIMITER '|'",
    r#"(UnloadStatement
  (KeywordUnload "UNLOAD")
  (Whitespace " ")
  (LParen "(")
  (String "'SELECT * FROM t'")
  (RParen ")")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (String "'s3://bucket/key'")
  (Whitespace " ")
  (Identifier "DELIMITER")
  (Whitespace " ")
  (String "'|'"))"#
  );
}

#[test]
fn redshift__unload__header__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' HEADER",
    r#"(UnloadStatement
  (KeywordUnload "UNLOAD")
  (Whitespace " ")
  (LParen "(")
  (String "'SELECT * FROM t'")
  (RParen ")")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (String "'s3://bucket/key'")
  (Whitespace " ")
  (Identifier "HEADER"))"#
  );
}

#[test]
fn redshift__unload__gzip__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' IAM_ROLE 'arn' GZIP",
    r#"(UnloadStatement
  (KeywordUnload "UNLOAD")
  (Whitespace " ")
  (LParen "(")
  (String "'SELECT * FROM t'")
  (RParen ")")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (String "'s3://bucket/key'")
  (Whitespace " ")
  (Identifier "IAM_ROLE")
  (Whitespace " ")
  (String "'arn'")
  (Whitespace " ")
  (Identifier "GZIP"))"#
  );
}

#[test]
fn redshift__unload__null_as__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' NULL AS 'NULL'",
    r#"(UnloadStatement
  (KeywordUnload "UNLOAD")
  (Whitespace " ")
  (LParen "(")
  (String "'SELECT * FROM t'")
  (RParen ")")
  (Whitespace " ")
  (KeywordTo "TO")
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
