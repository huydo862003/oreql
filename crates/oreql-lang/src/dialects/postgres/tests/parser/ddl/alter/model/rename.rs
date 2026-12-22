use super::*;

#[test]
fn postgres__alter_model__rename__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER MODEL my_model RENAME TO new_model",
    r#"(ErrorNode
  (KeywordAlter "ALTER")
  (ErrorNode
    (Whitespace " ")
    (Identifier "MODEL")
    (Whitespace " ")
    (Identifier "my_model")
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_model")))"#
  );
}

#[test]
fn postgres__alter_model__rename_schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER MODEL ml.classify_model RENAME TO ml.classifier",
    r#"(ErrorNode
  (KeywordAlter "ALTER")
  (ErrorNode
    (Whitespace " ")
    (Identifier "MODEL")
    (Whitespace " ")
    (Identifier "ml")
    (Dot ".")
    (Identifier "classify_model")
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "ml")
    (Dot ".")
    (Identifier "classifier")))"#
  );
}
