use super::*;

/// CREATE CHARACTER SET - ISO SQL E021-01
#[test]
fn base__create_character_set__basic__should_parse() {
  assert_tree!(
    "CREATE CHARACTER SET my_charset",
    r#"(CreateCharacterSetStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordCharacterSet "CHARACTER SET")
  (Whitespace " ")
  (Identifier "my_charset"))"#
  );
}

#[test]
fn base__create_character_set__with_collate__should_parse() {
  assert_tree!(
    "CREATE CHARACTER SET utf8 DEFAULT COLLATE utf8_general_ci",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordDefault "DEFAULT")
  (Whitespace " ")
  (KeywordCollate "COLLATE")
  (Whitespace " ")
  (Identifier "utf8_general_ci"))"#
  );
}
