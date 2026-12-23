use super::*;

#[test]
fn redshift__copy__csv_delimiter__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' CSV DELIMITER ','",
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
  (Identifier "CSV")
  (Whitespace " ")
  (Identifier "DELIMITER")
  (Whitespace " ")
  (String "','"))"#
  );
}

#[test]
fn redshift__copy__json__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' JSON 'auto'",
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
  (KeywordJson "JSON")
  (Whitespace " ")
  (String "'auto'"))"#
  );
}

#[test]
fn redshift__copy__format_as_parquet__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' FORMAT AS PARQUET",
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
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "PARQUET"))"#
  );
}

#[test]
fn redshift__copy__format_as_csv__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' FORMAT AS CSV",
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
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "CSV"))"#
  );
}

#[test]
fn redshift__copy__format_as_avro__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' FORMAT AS AVRO 'auto'",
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
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "AVRO")
  (Whitespace " ")
  (String "'auto'"))"#
  );
}

#[test]
fn redshift__copy__format_as_orc__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' FORMAT AS ORC",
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
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "ORC"))"#
  );
}

#[test]
fn redshift__copy__format_json_auto__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' FORMAT JSON 'auto'",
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
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (KeywordJson "JSON")
  (Whitespace " ")
  (String "'auto'"))"#
  );
}

#[test]
fn redshift__copy__format_as_avro_auto__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' FORMAT AS AVRO 'auto'",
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
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "AVRO")
  (Whitespace " ")
  (String "'auto'"))"#
  );
}

#[test]
fn redshift__copy__fixedwidth__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' FIXEDWIDTH 'col1:5,col2:10'",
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
  (Identifier "FIXEDWIDTH")
  (Whitespace " ")
  (String "'col1:5,col2:10'"))"#
  );
}

#[test]
fn redshift__copy__quote__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' QUOTE '\"'",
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
  (Identifier "QUOTE")
  (Whitespace " ")
  (String "'\"'"))"#
  );
}

#[test]
fn redshift__copy__parquet_column_mapping__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t (col1, col2) FROM 's3://bucket/key' IAM_ROLE 'arn' FORMAT AS PARQUET SERIALIZETOJSON",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (Identifier "col1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "col2")
  (RParen ")")
  (Whitespace " ")
  (KeywordFrom "FROM")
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
  (Identifier "PARQUET")
  (Whitespace " ")
  (Identifier "SERIALIZETOJSON"))"#
  );
}

#[test]
fn redshift__copy__delimiter__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://bucket/key' IAM_ROLE 'arn' DELIMITER '|'",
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
  (Identifier "DELIMITER")
  (Whitespace " ")
  (String "'|'"))"#
  );
}
