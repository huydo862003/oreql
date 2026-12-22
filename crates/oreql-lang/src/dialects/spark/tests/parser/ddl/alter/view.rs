use super::*;

/// Spark ALTER VIEW v AS SELECT
#[test]
fn spark__alter_view__as_select__should_parse() {
  assert_tree!(
    SparkDialect,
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

/// Spark ALTER VIEW v SET TBLPROPERTIES ('key'='val')
#[test]
fn spark__alter_view__set_tblproperties__should_parse() {
  assert_tree!(
    SparkDialect,
    "ALTER VIEW v SET TBLPROPERTIES ('created.by'='test')",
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
          (String "'created.by'"))
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'test'")))
      (RParen ")"))))"#
  );
}

/// Spark ALTER VIEW v UNSET TBLPROPERTIES ('key')
#[test]
fn spark__alter_view__unset_tblproperties__should_parse() {
  assert_tree!(
    SparkDialect,
    "ALTER VIEW v UNSET TBLPROPERTIES ('created.by')",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (AlterUnsetTblpropertiesClause
    (Whitespace " ")
    (KeywordUnset "UNSET")
    (Whitespace " ")
    (KeywordTblproperties "TBLPROPERTIES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (StringLiteral
        (String "'created.by'"))
      (RParen ")"))))"#
  );
}
