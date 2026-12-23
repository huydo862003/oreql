use super::*;

#[test]
fn hive__alter_table__enable_no_drop__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t ENABLE NO_DROP",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterEnableClause
    (Whitespace " ")
    (KeywordEnable "ENABLE")
    (Whitespace " ")
    (Identifier "NO_DROP")))"#
  );
}

#[test]
fn hive__alter_table__enable_no_drop_cascade__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t ENABLE NO_DROP CASCADE",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterEnableClause
    (Whitespace " ")
    (KeywordEnable "ENABLE")
    (Whitespace " ")
    (Identifier "NO_DROP")
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

#[test]
fn hive__alter_table__disable_no_drop__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t DISABLE NO_DROP",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterDisableClause
    (Whitespace " ")
    (KeywordDisable "DISABLE")
    (Whitespace " ")
    (Identifier "NO_DROP")))"#
  );
}

#[test]
fn hive__alter_table__enable_offline__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t ENABLE OFFLINE",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterEnableClause
    (Whitespace " ")
    (KeywordEnable "ENABLE")
    (Whitespace " ")
    (Identifier "OFFLINE")))"#
  );
}

#[test]
fn hive__alter_table__compact__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t COMPACT 'major'",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterCompactClause
    (Whitespace " ")
    (KeywordCompact "COMPACT")
    (StringLiteral
      (Whitespace " ")
      (String "'major'"))))"#
  );
}
