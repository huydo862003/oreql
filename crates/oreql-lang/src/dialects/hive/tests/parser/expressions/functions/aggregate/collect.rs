use super::*;

/// COLLECT_SET: aggregate into a set
#[test]
fn hive__expr__collect_set__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT COLLECT_SET(col) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "COLLECT_SET")
        (LParen "(")
        (Identifier "col")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// COLLECT_LIST: aggregate into a list
#[test]
fn hive__expr__collect_list__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT COLLECT_LIST(col) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "COLLECT_LIST")
        (LParen "(")
        (Identifier "col")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
