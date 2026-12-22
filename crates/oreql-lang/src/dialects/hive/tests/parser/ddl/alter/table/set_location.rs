use super::*;

/// Hive ALTER TABLE ... SET LOCATION changes storage path
#[test]
fn hive__alter_table__set_location__should_parse() {
  assert_tree!(
    HiveDialect,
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

/// Hive ALTER TABLE ... SET FILEFORMAT changes storage format
#[test]
fn hive__alter_table__set_fileformat__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t SET FILEFORMAT ORC",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterSetFileformatClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordFileformat "FILEFORMAT")
    (Whitespace " ")
    (Identifier "ORC")))"#
  );
}

/// Hive ALTER TABLE ... SET SERDE changes serializer/deserializer class
#[test]
fn hive__alter_table__set_serde__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t SET SERDE 'org.apache.hadoop.hive.serde2.lazy.LazySimpleSerDe'",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (SetSerdeClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordSerde "SERDE")
    (StringLiteral
      (Whitespace " ")
      (String "'org.apache.hadoop.hive.serde2.lazy.LazySimpleSerDe'"))))"#
  );
}
