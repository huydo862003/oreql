use super::*;

#[test]
fn mysql__create_table__enum_and_engine__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE users (status ENUM('active', 'inactive')) ENGINE=InnoDB",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "status")
    (DataType
      (Whitespace " ")
      (KeywordEnum "ENUM")
      (DataTypeParameter
        (LParen "(")
        (StringLiteral
          (String "'active'"))
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'inactive'"))
        (RParen ")"))))
  (RParen ")")
  (EngineProperty
    (Whitespace " ")
    (KeywordEngine "ENGINE")
    (Eq "=")
    (Identifier "InnoDB")))"#
  );
}
