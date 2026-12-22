use super::*;

#[test]
fn base__cache__table__should_parse() {
  assert_tree!(
    "CACHE TABLE t",
    r#"(CacheStatement
  (KeywordCache "CACHE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn base__cache_table__as_query__should_parse() {
  assert_tree!(
    "CACHE TABLE t AS SELECT a FROM s",
    r#"(CacheStatement
  (KeywordCache "CACHE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}

#[test]
fn base__uncache__table__should_parse() {
  assert_tree!(
    "UNCACHE TABLE t",
    r#"(UncacheStatement
  (KeywordUncache "UNCACHE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn base__uncache_table__if_exists__should_parse() {
  assert_tree!(
    "UNCACHE TABLE IF EXISTS t",
    r#"(UncacheStatement
  (KeywordUncache "UNCACHE")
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
