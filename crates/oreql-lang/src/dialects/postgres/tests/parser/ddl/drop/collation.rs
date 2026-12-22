use super::*;

/// DROP COLLATION - ISO SQL
#[test]
fn postgres__drop_collation__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP COLLATION my_col",
    r#"(ErrorNode
  (KeywordDrop "DROP")
  (ErrorNode
    (Whitespace " ")
    (Identifier "COLLATION")
    (Whitespace " ")
    (Identifier "my_col")))"#
  );
}

/// DROP COLLATION IF EXISTS
#[test]
fn postgres__drop_collation__if_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP COLLATION IF EXISTS my_col",
    r#"(ErrorNode
  (KeywordDrop "DROP")
  (ErrorNode
    (Whitespace " ")
    (Identifier "COLLATION")
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS")
    (Whitespace " ")
    (Identifier "my_col")))"#
  );
}

/// DROP CHARACTER SET - ISO SQL E021
#[test]
fn postgres__drop_character_set__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP CHARACTER SET my_charset",
    r#"(DropCharacterSetStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordCharacterSet "CHARACTER SET")
  (Whitespace " ")
  (Identifier "my_charset"))"#
  );
}

/// DROP CHARACTER SET IF EXISTS
#[test]
fn postgres__drop_character_set__if_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP CHARACTER SET IF EXISTS my_charset",
    r#"(DropCharacterSetStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordCharacterSet "CHARACTER SET")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "my_charset"))"#
  );
}
