use super::*;

/// Hive CREATE TABLE with LOCATION clause pointing to HDFS path
#[test]
fn hive__create_table__location__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (id BIGINT) LOCATION '/user/hive/warehouse/t'",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordBigint "BIGINT")))
  (RParen ")")
  (LocationProperty
    (Whitespace " ")
    (KeywordLocation "LOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'/user/hive/warehouse/t'"))))"#
  );
}

/// Hive CREATE TABLE with TBLPROPERTIES
#[test]
fn hive__create_table__tblproperties__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (id BIGINT) TBLPROPERTIES ('transactional'='true')",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordBigint "BIGINT")))
  (RParen ")")
  (TablePropertiesProperty
    (Whitespace " ")
    (KeywordTblproperties "TBLPROPERTIES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (StringLiteral
          (String "'transactional'"))
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'true'")))
      (RParen ")"))))"#
  );
}

/// Hive CREATE TABLE with COMMENT, LOCATION, and TBLPROPERTIES together
#[test]
fn hive__create_table__comment_location_tblproperties__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (id BIGINT) COMMENT 'my table' LOCATION '/data/t' TBLPROPERTIES ('key'='val')",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordBigint "BIGINT")))
  (RParen ")")
  (CommentProperty
    (Whitespace " ")
    (KeywordComment "COMMENT")
    (StringLiteral
      (Whitespace " ")
      (String "'my table'")))
  (LocationProperty
    (Whitespace " ")
    (KeywordLocation "LOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'/data/t'")))
  (TablePropertiesProperty
    (Whitespace " ")
    (KeywordTblproperties "TBLPROPERTIES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (StringLiteral
          (String "'key'"))
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'val'")))
      (RParen ")"))))"#
  );
}
