use super::*;

#[test]
fn sqlite__create_index__collate_and_sort__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE INDEX idx_name_nocase ON t (name COLLATE NOCASE ASC, created_at DESC)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx_name_nocase")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (BinaryExpression
      (Identifier "name")
      (Operator
        (Whitespace " ")
        (KeywordCollate "COLLATE"))
      (Whitespace " ")
      (Identifier "NOCASE"))
    (Whitespace " ")
    (KeywordAsc "ASC"))
  (Comma ",")
  (OrderedExpression
    (Whitespace " ")
    (Identifier "created_at")
    (Whitespace " ")
    (KeywordDesc "DESC"))
  (RParen ")"))"#
  );
}
