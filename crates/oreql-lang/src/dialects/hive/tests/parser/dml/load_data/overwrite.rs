use super::*;

#[test]
fn hive__load_data__overwrite__should_parse() {
  assert_tree!(
    HiveDialect,
    "LOAD DATA INPATH '/data/file.csv' OVERWRITE INTO TABLE t",
    r#"(LoadStatement
  (KeywordLoad "LOAD")
  (Whitespace " ")
  (KeywordData "DATA")
  (Whitespace " ")
  (KeywordInpath "INPATH")
  (StringLiteral
    (Whitespace " ")
    (String "'/data/file.csv'"))
  (Whitespace " ")
  (KeywordOverwrite "OVERWRITE")
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
