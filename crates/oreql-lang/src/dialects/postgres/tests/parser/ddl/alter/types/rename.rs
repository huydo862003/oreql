use super::*;

#[test]
fn postgres__alter_type__rename__quoted__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TYPE \"old_type\" RENAME TO \"new_type\"",
    r#"(AlterTypeStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "\"old_type\"")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "\"new_type\"")))"#
  );
}

#[test]
fn postgres__alter_type__rename__schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TYPE myschema.old_type RENAME TO new_type",
    r#"(AlterTypeStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordType "TYPE")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "old_type"))
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_type")))"#
  );
}
