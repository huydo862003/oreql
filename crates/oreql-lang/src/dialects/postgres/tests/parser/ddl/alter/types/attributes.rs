use super::*;

#[test]
fn postgres__alter_type__add_attribute__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TYPE address ADD ATTRIBUTE country TEXT",
    r#"(AlterTypeStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "address")
  (AlterTypeAddAttributeClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (Identifier "ATTRIBUTE")
    (Whitespace " ")
    (Identifier "country")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT"))))"#
  );
}

#[test]
fn postgres__alter_type__drop_attribute__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TYPE address DROP ATTRIBUTE country",
    r#"(AlterTypeStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "address")
  (AlterTypeDropAttributeClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (Identifier "ATTRIBUTE")
    (Whitespace " ")
    (Identifier "country")))"#
  );
}

#[test]
fn postgres__alter_type__alter_attribute_type__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TYPE mytype ALTER ATTRIBUTE attr TYPE TEXT",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (Identifier "ATTRIBUTE")
  (Whitespace " ")
  (Identifier "attr")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (KeywordText "TEXT"))"#
  );
}
