use super::*;

/// SQLite CREATE VIRTUAL TABLE using FTS5
#[test]
fn sqlite__create_virtual_table__fts5__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE VIRTUAL TABLE t USING fts5(content, tokenize = 'porter')",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordVirtual "VIRTUAL")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (UsingProperty
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (Identifier "fts5")
    (LParen "(")
    (Identifier "content")
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "tokenize")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'porter'")))
    (RParen ")")))"#
  );
}
