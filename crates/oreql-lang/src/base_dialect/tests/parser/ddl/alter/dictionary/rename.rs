use super::*;

#[test]
fn base__alter_dictionary__rename__should_parse() {
  assert_tree!(
    "ALTER DICTIONARY my_dict RENAME TO new_dict",
    r#"(AlterDictionaryStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDictionary "DICTIONARY")
  (Whitespace " ")
  (Identifier "my_dict")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "new_dict")))"#
  );
}

#[test]
fn base__alter_dictionary__rename_schema_qualified__should_parse() {
  assert_tree!(
    "ALTER DICTIONARY sales.price_dict RENAME TO sales.pricing_dict",
    r#"(AlterDictionaryStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDictionary "DICTIONARY")
  (DotExpression
    (Whitespace " ")
    (Identifier "sales")
    (Dot ".")
    (Identifier "price_dict"))
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (DotExpression
      (Whitespace " ")
      (Identifier "sales")
      (Dot ".")
      (Identifier "pricing_dict"))))"#
  );
}
