use super::*;

#[test]
fn duckdb__insert__default_values__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "INSERT INTO t DEFAULT VALUES",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (ValuesClause
    (Whitespace " ")
    (KeywordDefault "DEFAULT")
    (Whitespace " ")
    (KeywordValues "VALUES")))"#
  );
}

#[test]
fn duckdb__insert__default_values__with_columns__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "INSERT INTO t (id, name) DEFAULT VALUES",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (Comma ",")
    (Whitespace " ")
    (Identifier "name")
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordDefault "DEFAULT")
    (Whitespace " ")
    (KeywordValues "VALUES")))"#
  );
}
