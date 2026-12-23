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
fn redshift__unload__allowoverwrite__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' ALLOWOVERWRITE",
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
  (Identifier "ALLOWOVERWRITE"))"#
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

#[test]
fn redshift__unload__escape__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' ESCAPE",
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
  (KeywordEscape "ESCAPE"))"#
  );
}

#[test]
fn redshift__unload__parallel_off__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' PARALLEL OFF",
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
  (Identifier "PARALLEL")
  (Whitespace " ")
  (Identifier "OFF"))"#
  );
}

#[test]
fn redshift__unload__addquotes__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' ADDQUOTES",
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
  (Identifier "ADDQUOTES"))"#
  );
}

#[test]
fn redshift__unload__bzip2__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' IAM_ROLE 'arn' BZIP2",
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
  (Identifier "BZIP2"))"#
  );
}

#[test]
fn redshift__unload__zstd__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' IAM_ROLE 'arn' ZSTD",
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
  (Identifier "ZSTD"))"#
  );
}

#[test]
fn redshift__unload__maxfilesize__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' IAM_ROLE 'arn' MAXFILESIZE 100 MB",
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
  (Identifier "MAXFILESIZE")
  (Whitespace " ")
  (Number "100")
  (Whitespace " ")
  (Identifier "MB"))"#
  );
}

#[test]
fn redshift__unload__encrypted__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' IAM_ROLE 'arn' ENCRYPTED",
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
  (Identifier "ENCRYPTED"))"#
  );
}

#[test]
fn redshift__unload__extension__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' IAM_ROLE 'arn' EXTENSION 'gz'",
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
  (Identifier "EXTENSION")
  (Whitespace " ")
  (String "'gz'"))"#
  );
}

#[test]
fn redshift__unload__cleanpath__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' IAM_ROLE 'arn' CLEANPATH",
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
  (Identifier "CLEANPATH"))"#
  );
}
