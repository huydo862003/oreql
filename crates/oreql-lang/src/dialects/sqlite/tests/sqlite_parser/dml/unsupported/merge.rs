use super::*;

/// MERGE INTO is not supported in SQLite
#[test]
fn sqlite__merge_statement__when_used__should_produce_error_node() {
  assert_tree!(
    SqliteDialect,
    "MERGE INTO t USING s ON t.id = s.id WHEN MATCHED THEN UPDATE SET a = 1",
    r#"(ErrorNode
  (KeywordMerge "MERGE")
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordUsing "USING")
  (Whitespace " ")
  (Identifier "s")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Dot ".")
  (Identifier "id")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "s")
  (Dot ".")
  (Identifier "id")
  (Whitespace " ")
  (KeywordWhen "WHEN")
  (Whitespace " ")
  (KeywordMatched "MATCHED")
  (Whitespace " ")
  (KeywordThen "THEN")
  (Whitespace " ")
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "a")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Number "1"))"#
  );
}
