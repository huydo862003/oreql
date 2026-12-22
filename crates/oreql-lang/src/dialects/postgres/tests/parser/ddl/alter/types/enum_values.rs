use super::*;

#[test]
fn postgres__alter_type__add_value__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TYPE mood ADD VALUE 'sad' AFTER 'happy'",
    r#"(AlterTypeStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "mood")
  (AlterTypeAddValueClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordValue "VALUE")
    (StringLiteral
      (Whitespace " ")
      (String "'sad'"))
    (Whitespace " ")
    (KeywordAfter "AFTER")
    (StringLiteral
      (Whitespace " ")
      (String "'happy'"))))"#
  );
}

#[test]
fn postgres__alter_type__rename_value__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TYPE mood RENAME VALUE 'happy' TO 'joyful'",
    r#"(AlterTypeStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "mood")
  (AlterTypeRenameValueClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordValue "VALUE")
    (StringLiteral
      (Whitespace " ")
      (String "'happy'"))
    (Whitespace " ")
    (KeywordTo "TO")
    (StringLiteral
      (Whitespace " ")
      (String "'joyful'"))))"#
  );
}

#[test]
fn postgres__alter_type__add_value_before__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TYPE myenum ADD VALUE 'new_val' BEFORE 'existing'",
    r#"(AlterTypeStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "myenum")
  (AlterTypeAddValueClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordValue "VALUE")
    (StringLiteral
      (Whitespace " ")
      (String "'new_val'"))
    (Whitespace " ")
    (KeywordBefore "BEFORE")
    (StringLiteral
      (Whitespace " ")
      (String "'existing'"))))"#
  );
}
