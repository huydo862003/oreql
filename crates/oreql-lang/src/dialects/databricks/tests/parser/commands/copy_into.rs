use super::*;

/// Databricks `COPY INTO t FROM '/path'`
#[test]
fn databricks__commands__copy_into__basic__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "COPY INTO t FROM '/path'",
    r#"(CopyIntoStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (StringLiteral
    (Whitespace " ")
    (String "'/path'")))"#
  );
}

/// Databricks `COPY INTO t FROM 's3://path' FILEFORMAT = CSV`
#[test]
fn databricks__commands__copy_into__fileformat__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "COPY INTO t FROM 's3://bucket/path' FILEFORMAT = CSV",
    r#"(CopyIntoStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (StringLiteral
    (Whitespace " ")
    (String "'s3://bucket/path'"))
  (Whitespace " ")
  (Identifier "FILEFORMAT")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "CSV"))"#
  );
}
