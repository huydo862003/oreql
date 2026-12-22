use super::*;

/// Hive ALTER VIEW v AS SELECT ... (redefine view query)
#[test]
fn hive__alter_view__as_select__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER VIEW v AS SELECT a, b FROM t WHERE id > 1",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))
    (WhereClause
      (Whitespace " ")
      (KeywordWhere "WHERE")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "id")
        (Operator
          (Whitespace " ")
          (Gt ">"))
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

/// Hive ALTER VIEW v SET TBLPROPERTIES ('key'='val')
#[test]
fn hive__alter_view__set_tblproperties__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER VIEW v SET TBLPROPERTIES ('key'='val')",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (AlterSetTblpropertiesClause
    (Whitespace " ")
    (KeywordSet "SET")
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
