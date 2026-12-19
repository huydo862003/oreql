use super::*;

#[test]
fn mysql__create_table__column_constraints__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE users (id INT NULL COMMENT 'pk', ts TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, name VARCHAR(50) CHARACTER SET utf8mb4 INVISIBLE)",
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
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (NullConstraint
      (Whitespace " ")
      (KeywordNull "NULL"))
    (CommentConstraint
      (Whitespace " ")
      (KeywordComment "COMMENT")
      (StringLiteral
        (Whitespace " ")
        (String "'pk'"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "ts")
    (DataType
      (Whitespace " ")
      (KeywordTimestamp "TIMESTAMP"))
    (OnUpdateConstraint
      (Whitespace " ")
      (KeywordOn "ON")
      (Whitespace " ")
      (KeywordUpdate "UPDATE")
      (CallExpression
        (Whitespace " ")
        (KeywordCurrentTimestamp "CURRENT_TIMESTAMP"))))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "50"))
        (RParen ")")))
    (CharacterSetConstraint
      (Whitespace " ")
      (KeywordCharacterSet "CHARACTER SET")
      (Whitespace " ")
      (Identifier "utf8mb4"))
    (VisibilityConstraint
      (Whitespace " ")
      (KeywordInvisible "INVISIBLE")))
  (RParen ")"))"#
  );
}
