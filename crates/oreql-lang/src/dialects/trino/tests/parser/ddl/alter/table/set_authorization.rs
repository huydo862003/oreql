use super::*;

/// Trino ALTER TABLE t SET AUTHORIZATION USER|ROLE name
#[test]
fn trino__alter_table__set_authorization__should_parse() {
  // USER grantee
  assert_tree!(
    TrinoDialect,
    "ALTER TABLE t SET AUTHORIZATION USER u",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterSetAuthorizationClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordAuthorization "AUTHORIZATION")
    (Whitespace " ")
    (KeywordUser "USER")
    (Whitespace " ")
    (Identifier "u")))"#
  );
  // ROLE grantee
  assert_tree!(
    TrinoDialect,
    "ALTER TABLE t SET AUTHORIZATION ROLE admin",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterSetAuthorizationClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordAuthorization "AUTHORIZATION")
    (Whitespace " ")
    (KeywordRole "ROLE")
    (Whitespace " ")
    (Identifier "admin")))"#
  );
}

/// Trino ALTER TABLE t SET PROPERTIES (key = val)
#[test]
fn trino__alter_table__set_properties__should_parse() {
  assert_tree!(
    TrinoDialect,
    "ALTER TABLE t SET PROPERTIES (location = 's3://bucket')",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterSetPropertiesClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordProperties "PROPERTIES")
    (Whitespace " ")
    (LParen "(")
    (Identifier "location")
    (Whitespace " ")
    (Eq "=")
    (StringLiteral
      (Whitespace " ")
      (String "'s3://bucket'"))
    (RParen ")")))"#
  );
}

/// Trino ALTER TABLE t ALTER COLUMN c SET DATA TYPE new_type
#[test]
fn trino__alter_table__alter_column_set_data_type__should_parse() {
  assert_tree!(
    TrinoDialect,
    "ALTER TABLE t ALTER COLUMN c SET DATA TYPE INTEGER",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "c")
    (AlterColumnType
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (KeywordData "DATA")
      (Whitespace " ")
      (KeywordType "TYPE")
      (DataType
        (Whitespace " ")
        (KeywordInteger "INTEGER")))))"#
  );
}

/// Trino ALTER TABLE t ALTER COLUMN c DROP NOT NULL
#[test]
fn trino__alter_table__alter_column_drop_not_null__should_parse() {
  assert_tree!(
    TrinoDialect,
    "ALTER TABLE t ALTER COLUMN c DROP NOT NULL",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "c")
    (AlterColumnDropNotNull
      (Whitespace " ")
      (KeywordDrop "DROP")
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL"))))"#
  );
}
