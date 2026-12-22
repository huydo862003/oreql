use super::*;

#[test]
fn base__drop_type__with_if_exists_and_cascade__should_parse() {
  assert_tree!(
    "DROP TYPE IF EXISTS t CASCADE",
    r#"(DropTypeStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordType "TYPE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "t")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

#[test]
fn base__drop_type__other__should_parse() {
  assert_tree!(
    "DROP TYPE address",
    r#"(DropTypeStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "address"))"#
  );
}

#[test]
fn base__drop_type__if_exists__should_parse() {
  assert_tree!(
    "DROP TYPE IF EXISTS point",
    r#"(DropTypeStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordType "TYPE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "point"))"#
  );
}
