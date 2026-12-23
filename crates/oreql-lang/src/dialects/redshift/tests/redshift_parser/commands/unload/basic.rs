use super::*;

#[test]
fn redshift__unload__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key'",
    r#"(UnloadStatement
  (KeywordUnload "UNLOAD")
  (Whitespace " ")
  (LParen "(")
  (String "'SELECT * FROM t'")
  (RParen ")")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (String "'s3://bucket/key'"))"#
  );
}

#[test]
fn redshift__unload__iam_role__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' IAM_ROLE 'arn'",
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
  (String "'arn'"))"#
  );
}

#[test]
fn redshift__unload__format_as_parquet__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' IAM_ROLE 'arn' FORMAT AS PARQUET",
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
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "PARQUET"))"#
  );
}

#[test]
fn redshift__unload__manifest__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' IAM_ROLE 'arn' MANIFEST",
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
  (Identifier "MANIFEST"))"#
  );
}

#[test]
fn redshift__unload__region__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' IAM_ROLE 'arn' REGION 'us-east-1'",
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
  (Identifier "REGION")
  (Whitespace " ")
  (String "'us-east-1'"))"#
  );
}

#[test]
fn redshift__unload__format_as_csv__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' IAM_ROLE 'arn' FORMAT AS CSV",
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
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "CSV"))"#
  );
}

#[test]
fn redshift__unload__format_as_json__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' IAM_ROLE 'arn' FORMAT AS JSON",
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
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordJson "JSON"))"#
  );
}

#[test]
fn redshift__unload__partition_by__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' IAM_ROLE 'arn' PARTITION BY (col)",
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
  (KeywordPartitionBy "PARTITION BY")
  (Whitespace " ")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__unload__format_as_orc__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "UNLOAD ('SELECT * FROM t') TO 's3://bucket/key' IAM_ROLE 'arn' FORMAT AS ORC",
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
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "ORC"))"#
  );
}
