use super::*;

/// Keywords cursor, plan, query usable as table and column names in INSERT
#[test]
fn mysql__insert__keywords_as_identifiers__should_parse() {
  assert_tree!(
    MysqlDialect,
    "INSERT INTO cursor (plan, query) VALUES (1, 2)",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (KeywordCursor "cursor")
    (Whitespace " ")
    (LParen "(")
    (KeywordPlan "plan")
    (Comma ",")
    (Whitespace " ")
    (KeywordQuery "query")
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "2"))
      (RParen ")"))))"#
  );
}
