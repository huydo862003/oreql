use super::*;

/// DROP COLLATION - ISO SQL
#[test]
fn base__drop_collation__basic__should_parse() {
  assert_tree!(
    "DROP COLLATION my_col",
    r#"(DropCollationStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordCollation "COLLATION")
  (Whitespace " ")
  (Identifier "my_col"))"#
  );
}

/// DROP COLLATION IF EXISTS
#[test]
fn base__drop_collation__if_exists__should_parse() {
  assert_tree!(
    "DROP COLLATION IF EXISTS my_col",
    r#"(DropCollationStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordCollation "COLLATION")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "my_col"))"#
  );
}

/// DROP CHARACTER SET - ISO SQL E021
#[test]
fn base__drop_character_set__basic__should_parse() {
  assert_tree!(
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
fn base__drop_character_set__if_exists__should_parse() {
  assert_tree!(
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
