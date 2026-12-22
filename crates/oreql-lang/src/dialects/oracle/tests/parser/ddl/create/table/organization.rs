use super::*;

#[test]
fn oracle__create_table__organization_external__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER) ORGANIZATION EXTERNAL (TYPE ORACLE_LOADER DEFAULT DIRECTORY dir ACCESS PARAMETERS (FIELDS TERMINATED BY ',') LOCATION ('f.csv'))",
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
      (KeywordNumber "NUMBER")))
  (RParen ")")
  (OracleOrganizationProperty
    (Whitespace " ")
    (KeywordOrganization "ORGANIZATION")
    (Whitespace " ")
    (KeywordExternal "EXTERNAL")
    (Whitespace " ")
    (LParen "(")
    (KeywordType "TYPE")
    (Whitespace " ")
    (Identifier "ORACLE_LOADER")
    (Whitespace " ")
    (KeywordDefault "DEFAULT")
    (Whitespace " ")
    (Identifier "DIRECTORY")
    (Whitespace " ")
    (Identifier "dir")
    (Whitespace " ")
    (KeywordAccess "ACCESS")
    (Whitespace " ")
    (Identifier "PARAMETERS")
    (Whitespace " ")
    (LParen "(")
    (Identifier "FIELDS")
    (Whitespace " ")
    (Identifier "TERMINATED")
    (Whitespace " ")
    (KeywordBy "BY")
    (Whitespace " ")
    (String "','")
    (RParen ")")
    (Whitespace " ")
    (KeywordLocation "LOCATION")
    (Whitespace " ")
    (LParen "(")
    (String "'f.csv'")
    (RParen ")")
    (RParen ")")))"#
  );
}
