use super::*;

#[test]
fn base__alter_model__rename__should_parse() {
  assert_tree!(
    "ALTER MODEL my_model RENAME TO new_model",
    r#"(AlterModelStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordModel "MODEL")
  (Whitespace " ")
  (Identifier "my_model")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_model")))"#
  );
}

#[test]
fn base__alter_model__rename_schema_qualified__should_parse() {
  assert_tree!(
    "ALTER MODEL ml.classify_model RENAME TO ml.classifier",
    r#"(AlterModelStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordModel "MODEL")
  (DotExpression
    (Whitespace " ")
    (Identifier "ml")
    (Dot ".")
    (Identifier "classify_model"))
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (DotExpression
      (Whitespace " ")
      (Identifier "ml")
      (Dot ".")
      (Identifier "classifier"))))"#
  );
}
