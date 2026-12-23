use super::*;

#[test]
fn redshift__alter_table__owner_to__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t OWNER TO alice",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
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
fn redshift__alter_table__append_from__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE target APPEND FROM source",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "target")
  (AlterTableAppendFromClause
    (Whitespace " ")
    (KeywordAppend "APPEND")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "source")))"#
  );
}

#[test]
fn redshift__alter_table__rename_constraint__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t RENAME CONSTRAINT old_name TO new_name",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (RenameConstraintClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "old_name")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_name")))"#
  );
}
