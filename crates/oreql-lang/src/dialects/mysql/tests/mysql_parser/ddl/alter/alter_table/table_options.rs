use super::*;

#[test]
fn mysql__alter_table__engine_and_charset__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE users ENGINE = InnoDB DEFAULT CHARSET = utf8mb4",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
  (EngineProperty
    (Whitespace " ")
    (KeywordEngine "ENGINE")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Identifier "InnoDB"))
  (CharacterSetProperty
    (Whitespace " ")
    (KeywordDefault "DEFAULT")
    (Whitespace " ")
    (KeywordCharset "CHARSET")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Identifier "utf8mb4")))"#
  );
}
