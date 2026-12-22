use super::*;

/// Databricks ALTER VIEW v AS SELECT ...: redefine view body
#[test]
fn databricks__alter_view__as_select__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER VIEW v AS SELECT 1",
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
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

/// Databricks ALTER VIEW v SET TBLPROPERTIES
#[test]
fn databricks__alter_view__set_tblproperties__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER VIEW v SET TBLPROPERTIES ('k' = 'v')",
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
          (String "'k'"))
        (Operator
          (Whitespace " ")
          (Eq "="))
        (StringLiteral
          (Whitespace " ")
          (String "'v'")))
      (RParen ")"))))"#
  );
}

/// Databricks ALTER VIEW v UNSET TBLPROPERTIES
#[test]
fn databricks__alter_view__unset_tblproperties__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER VIEW v UNSET TBLPROPERTIES ('k')",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (AlterTableUnsetPropertiesClause
    (Whitespace " ")
    (KeywordUnset "UNSET")
    (Whitespace " ")
    (KeywordTblproperties "TBLPROPERTIES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (StringLiteral
        (String "'k'"))
      (RParen ")"))))"#
  );
}
