use super::*;

/// Hive ALTER DATABASE d SET DBPROPERTIES ('key'='val')
#[test]
fn hive__alter_database__set_dbproperties__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER DATABASE d SET DBPROPERTIES ('key'='val')",
    r#"(AlterDatabaseStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "d")
  (AlterSetTblpropertiesClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordDbproperties "DBPROPERTIES")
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

/// Hive ALTER DATABASE d SET LOCATION '/path'
#[test]
fn hive__alter_database__set_location__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER DATABASE d SET LOCATION '/path'",
    r#"(AlterDatabaseStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "d")
  (AlterSetLocationClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordLocation "LOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'/path'"))))"#
  );
}

/// Hive ALTER DATABASE d SET MANAGEDLOCATION '/managed'
#[test]
fn hive__alter_database__set_managedlocation__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER DATABASE d SET MANAGEDLOCATION '/managed'",
    r#"(AlterDatabaseStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "d")
  (AlterSetLocationClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordManagedlocation "MANAGEDLOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'/managed'"))))"#
  );
}

/// Hive ALTER DATABASE d SET OWNER USER alice
#[test]
fn hive__alter_database__set_owner_user__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER DATABASE d SET OWNER USER alice",
    r#"(AlterDatabaseStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "d")
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordUser "USER")
    (Whitespace " ")
    (Identifier "alice")))"#
  );
}
