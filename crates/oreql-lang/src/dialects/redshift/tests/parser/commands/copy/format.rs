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
  (KeywordJson "JSON")
  (Whitespace " ")
  (String "'auto'"))"#
  );
}

#[test]
fn redshift__copy__format_as_parquet__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COPY t FROM 's3://data/file.parquet' IAM_ROLE 'arn:aws:iam::123:role/Role' FORMAT AS PARQUET",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "t")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (String "'s3://data/file.parquet'"))
  (Whitespace " ")
  (Identifier "IAM_ROLE")
  (Whitespace " ")
  (String "'arn:aws:iam::123:role/Role'")
  (Whitespace " ")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "PARQUET"))"#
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
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (KeywordJson "JSON")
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
  (Identifier "FIXEDWIDTH")
  (Whitespace " ")
  (String "'col1:5,col2:10'"))"#
  );
}
