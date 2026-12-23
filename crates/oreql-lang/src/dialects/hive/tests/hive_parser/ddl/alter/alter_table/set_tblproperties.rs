use super::*;

#[test]
fn hive__alter_table__set_tblproperties__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"ALTER TABLE t SET TBLPROPERTIES ('transactional'='true')"#,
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
