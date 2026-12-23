use super::*;

#[test]
fn duckdb__drop__table__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DROP TABLE t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn duckdb__drop_table__if_exists__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DROP TABLE IF EXISTS t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn duckdb__drop__table__cascade__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DROP TABLE t CASCADE",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

#[test]
fn duckdb__drop__table__multiple__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DROP TABLE t1, t2",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "t2"))"#
  );
}
