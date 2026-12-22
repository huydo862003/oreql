use super::*;

/// Oracle ALTER INDEX ... RENAME TO
#[test]
fn oracle__alter_index__rename__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER INDEX idx RENAME TO new_name",
    r#"(AlterIndexStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_name")))"#
  );
}

/// Oracle `ALTER INDEX idx ILM ADD POLICY ...` Automatic Data Optimization on index
#[test]
fn oracle__alter_index__ilm__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER INDEX idx ILM ADD POLICY tier_to_archive_object AFTER 180 DAYS OF NO ACCESS",
    r#"(AlterIndexStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (OracleIlmProperty
    (Whitespace " ")
    (KeywordIlm "ILM")
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (Identifier "POLICY")
    (Whitespace " ")
    (Identifier "tier_to_archive_object")
    (Whitespace " ")
    (KeywordAfter "AFTER")
    (Whitespace " ")
    (Number "180")
    (Whitespace " ")
    (Identifier "DAYS")
    (Whitespace " ")
    (KeywordOf "OF")
    (Whitespace " ")
    (KeywordNo "NO")
    (Whitespace " ")
    (KeywordAccess "ACCESS")))"#
  );
}
