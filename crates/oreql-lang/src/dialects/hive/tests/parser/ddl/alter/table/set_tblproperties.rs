use super::*;

/// Hive `ALTER TABLE ... SET TBLPROPERTIES(...)` to set table properties
#[test]
fn hive__alter_table__set_tblproperties__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t SET TBLPROPERTIES('comment' = 'my table')",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterSetTblpropertiesClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordTblproperties "TBLPROPERTIES")
    (ParenExpression
      (LParen "(")
      (BinaryExpression
        (StringLiteral
          (String "'comment'"))
        (Operator
          (Whitespace " ")
          (Eq "="))
        (StringLiteral
          (Whitespace " ")
          (String "'my table'")))
      (RParen ")"))))"#
  );
}
