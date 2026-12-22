use super::*;

#[test]
fn postgres__alter_dictionary__rename__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER DICTIONARY my_dict RENAME TO new_dict",
    r#"(ErrorNode
  (KeywordAlter "ALTER")
  (ErrorNode
    (Whitespace " ")
    (Identifier "DICTIONARY")
    (Whitespace " ")
    (Identifier "my_dict")
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_dict")))"#
  );
}

#[test]
fn postgres__alter_dictionary__rename_schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER DICTIONARY sales.price_dict RENAME TO sales.pricing_dict",
    r#"(ErrorNode
  (KeywordAlter "ALTER")
  (ErrorNode
    (Whitespace " ")
    (Identifier "DICTIONARY")
    (Whitespace " ")
    (Identifier "sales")
    (Dot ".")
    (Identifier "price_dict")
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "sales")
    (Dot ".")
    (Identifier "pricing_dict")))"#
  );
}
