use super::*;

/// MySQL LOAD DATA INFILE loads rows from a file into a table
#[test]
fn mysql__commands__load_data_infile__should_parse() {
  assert_tree!(
    MysqlDialect,
    "LOAD DATA INFILE '/tmp/data.csv' INTO TABLE t",
    r#"(LoadStatement
  (KeywordLoad "LOAD")
  (Whitespace " ")
  (KeywordData "DATA")
  (Whitespace " ")
  (KeywordInfile "INFILE")
  (StringLiteral
    (Whitespace " ")
    (String "'/tmp/data.csv'"))
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (Whitespace " ")
    (Identifier "t")))"#
  );
}
