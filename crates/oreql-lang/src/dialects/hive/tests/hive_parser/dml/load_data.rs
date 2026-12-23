use super::*;

#[test]
fn hive__load_data__inpath__should_parse() {
  assert_tree!(
    HiveDialect,
    "LOAD DATA INPATH '/data/file.csv' INTO TABLE t",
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
  (KeywordInto "INTO")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn hive__load_data__into_partition__should_parse() {
  assert_tree!(
    HiveDialect,
    "LOAD DATA INPATH '/data/file.csv' INTO TABLE t PARTITION (dt='2024-01-01')",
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
  (KeywordInto "INTO")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordPartition "PARTITION")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "dt")
      (Operator
        (Eq "="))
      (StringLiteral
        (String "'2024-01-01'")))
    (RParen ")")))"#
  );
}

#[test]
fn hive__load_data__schema_qualified__should_parse() {
  assert_tree!(
    HiveDialect,
    "LOAD DATA INPATH '/data/file.csv' INTO TABLE mydb.t",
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
  (KeywordInto "INTO")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "mydb")
    (Dot ".")
    (Identifier "t")))"#
  );
}

#[test]
fn hive__load_data__local__should_parse() {
  assert_tree!(
    HiveDialect,
    "LOAD DATA LOCAL INPATH '/local/file.csv' INTO TABLE t",
    r#"(LoadStatement
  (KeywordLoad "LOAD")
  (Whitespace " ")
  (KeywordData "DATA")
  (Whitespace " ")
  (KeywordLocal "LOCAL")
  (Whitespace " ")
  (KeywordInpath "INPATH")
  (StringLiteral
    (Whitespace " ")
    (String "'/local/file.csv'"))
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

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
