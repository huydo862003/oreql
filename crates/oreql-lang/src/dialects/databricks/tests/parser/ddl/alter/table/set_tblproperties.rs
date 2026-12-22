use super::*;

/// Databricks ALTER TABLE t UNSET TBLPROPERTIES ('key')
#[test]
fn databricks__alter_table__unset_tblproperties__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t UNSET TBLPROPERTIES ('key')",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableUnsetPropertiesClause
    (Whitespace " ")
    (KeywordUnset "UNSET")
    (Whitespace " ")
    (KeywordTblproperties "TBLPROPERTIES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (StringLiteral
        (String "'key'"))
      (RParen ")"))))"#
  );
}

/// Databricks ALTER TABLE t SET LOCATION 'path'
#[test]
fn databricks__alter_table__set_location__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t SET LOCATION '/data/path'",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterSetLocationClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordLocation "LOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'/data/path'"))))"#
  );
}

/// Databricks ALTER TABLE t CLUSTER BY (col)
#[test]
fn databricks__alter_table__cluster_by__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t CLUSTER BY (col)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableClusterByClause
    (Whitespace " ")
    (KeywordClusterBy "CLUSTER BY")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "col")
      (RParen ")"))))"#
  );
}

/// Databricks ALTER TABLE t SET OWNER TO user
#[test]
fn databricks__alter_table__set_owner__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t SET OWNER TO user",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "user")))"#
  );
}

/// Databricks ALTER TABLE t SET TAGS ('key' = 'val')
#[test]
fn databricks__alter_table__tags__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t SET TAGS ('env' = 'prod')",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterSetTagsClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordTags "TAGS")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (StringLiteral
          (String "'env'"))
        (Operator
          (Whitespace " ")
          (Eq "="))
        (StringLiteral
          (Whitespace " ")
          (String "'prod'")))
      (RParen ")"))))"#
  );
}

/// Databricks `ALTER TABLE ... SET TBLPROPERTIES(...)` to set table properties
#[test]
fn databricks__alter_table__set_tblproperties__should_parse() {
  assert_tree!(
    DatabricksDialect,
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
