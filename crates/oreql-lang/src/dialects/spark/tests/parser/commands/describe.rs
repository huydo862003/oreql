use super::*;

/// Spark supports DESCRIBE to show table or column details
#[test]
fn spark__commands__describe__should_parse() {
  assert_tree!(
    SparkDialect,
    "DESCRIBE t",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// DESCRIBE TABLE t: full form with TABLE keyword
#[test]
fn spark__describe_table__should_parse() {
  assert_tree!(
    SparkDialect,
    "DESCRIBE TABLE t",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// SHOW TBLPROPERTIES t
#[test]
fn spark__show_tblproperties__should_parse() {
  assert_tree!(
    SparkDialect,
    "SHOW TBLPROPERTIES t",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordTblproperties "TBLPROPERTIES")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// SHOW CREATE TABLE t
#[test]
fn spark__show_create_table__should_parse() {
  assert_tree!(
    SparkDialect,
    "SHOW CREATE TABLE t",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// LOAD DATA LOCAL INPATH '/path' INTO TABLE t
#[test]
fn spark__load_data_local_inpath__should_parse() {
  assert_tree!(
    SparkDialect,
    "LOAD DATA LOCAL INPATH '/path' INTO TABLE t",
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
    (String "'/path'"))
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// EXPORT TO '/path' SELECT * FROM t
#[test]
fn spark__export_to__should_parse() {
  assert_tree!(
    SparkDialect,
    "EXPORT TO '/path' SELECT * FROM t",
    r#"(ExportStatement
  (KeywordExport "EXPORT")
  (Whitespace " ")
  (KeywordTo "TO")
  (StringLiteral
    (Whitespace " ")
    (String "'/path'"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (StarExpression
          (Whitespace " ")
          (Star "*"))))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}
