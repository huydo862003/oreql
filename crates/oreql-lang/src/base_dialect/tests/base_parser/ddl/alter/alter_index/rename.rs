use super::*;

/// ALTER INDEX OWNER TO - ownership transfer
#[test]
fn base__alter_index__owner_to__should_parse() {
  assert_tree!(
    "ALTER INDEX myidx OWNER TO alice",
    r#"(AlterIndexStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "myidx")
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "alice")))"#
  );
}

#[test]
fn base__alter_index__rename__should_parse() {
  assert_tree!(
    "ALTER INDEX myidx RENAME TO newidx",
    r#"(AlterIndexStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "myidx")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "newidx")))"#
  );
}
