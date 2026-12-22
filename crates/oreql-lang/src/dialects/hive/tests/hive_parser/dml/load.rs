use super::*;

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

#[test]
fn hive__add_jar__should_parse() {
  assert_tree!(
    HiveDialect,
    "ADD JAR '/path/to/myudf.jar'",
    r#"(AddResourceStatement
  (KeywordAdd "ADD")
  (Whitespace " ")
  (Identifier "JAR")
  (StringLiteral
    (Whitespace " ")
    (String "'/path/to/myudf.jar'")))"#
  );
}

#[test]
fn hive__add_file__should_parse() {
  assert_tree!(
    HiveDialect,
    "ADD FILE '/tmp/script.py'",
    r#"(AddResourceStatement
  (KeywordAdd "ADD")
  (Whitespace " ")
  (Identifier "FILE")
  (StringLiteral
    (Whitespace " ")
    (String "'/tmp/script.py'")))"#
  );
}

#[test]
fn hive__export_table__should_parse() {
  assert_tree!(
    HiveDialect,
    "EXPORT TABLE t TO 'hdfs:///exports/t'",
    r#"(ExportTableStatement
  (KeywordExport "EXPORT")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordTo "TO")
  (StringLiteral
    (Whitespace " ")
    (String "'hdfs:///exports/t'")))"#
  );
}

#[test]
fn hive__export_table__with_partition__should_parse() {
  assert_tree!(
    HiveDialect,
    "EXPORT TABLE t PARTITION (dt='2024-01-01') TO 'hdfs:///exports/t'",
    r#"(ExportTableStatement
  (KeywordExport "EXPORT")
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
    (RParen ")"))
  (Whitespace " ")
  (KeywordTo "TO")
  (StringLiteral
    (Whitespace " ")
    (String "'hdfs:///exports/t'")))"#
  );
}

#[test]
fn hive__import_table__should_parse() {
  assert_tree!(
    HiveDialect,
    "IMPORT TABLE t FROM 'hdfs:///exports/t'",
    r#"(ImportTableStatement
  (KeywordImport "IMPORT")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (StringLiteral
    (Whitespace " ")
    (String "'hdfs:///exports/t'")))"#
  );
}

#[test]
fn hive__import_table__without_name__should_parse() {
  assert_tree!(
    HiveDialect,
    "IMPORT FROM 'hdfs:///exports/t'",
    r#"(ImportTableStatement
  (KeywordImport "IMPORT")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (StringLiteral
    (Whitespace " ")
    (String "'hdfs:///exports/t'")))"#
  );
}
