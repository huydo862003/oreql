use super::*;
use crate::OreqlDiagnosticKind;

/// SELECT with ORDER BY, LIMIT, OFFSET
#[test]
fn base__select_order_limit_offset() {
  assert_tree!(
    "SELECT a FROM t ORDER BY a DESC LIMIT 10 OFFSET 5",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "a")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordDesc "DESC"))))
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "10")))
  (OffsetClause
    (Whitespace " ")
    (KeywordOffset "OFFSET")
    (NumberLiteral
      (Whitespace " ")
      (Number "5"))))"#
  );
}

/// LIMIT with MySQL comma syntax: `LIMIT offset, count`
#[test]
fn base__select_limit_comma_offset() {
  assert_tree!(
    "SELECT a FROM t LIMIT 10, 20",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "20"))))"#
  );
}

/// OFFSET before LIMIT wraps LIMIT in ErrorNode (strict clause ordering)
#[test]
fn base__select_offset_before_limit_produces_error() {
  assert_tree!(
    "SELECT a FROM t OFFSET 5 LIMIT 10",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (OffsetClause
    (Whitespace " ")
    (KeywordOffset "OFFSET")
    (NumberLiteral
      (Whitespace " ")
      (Number "5")))
  (ErrorNode
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (Whitespace " ")
    (Number "10")))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}

/// FETCH FIRST n ROWS ONLY clause
#[test]
fn base__select_fetch_first_rows_only() {
  assert_tree!(
    "SELECT a FROM t FETCH FIRST 5 ROWS ONLY",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (FetchClause
    (Whitespace " ")
    (KeywordFetch "FETCH")
    (Whitespace " ")
    (KeywordFirst "FIRST")
    (NumberLiteral
      (Whitespace " ")
      (Number "5"))
    (Whitespace " ")
    (KeywordRows "ROWS")
    (Whitespace " ")
    (KeywordOnly "ONLY")))"#
  );
}

#[test]
fn base__fetch_clause_sql2008_variants_and_diagnostics() {
  assert_tree!(
    "SELECT a FROM t FETCH FIRST ROW ONLY",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (FetchClause
    (Whitespace " ")
    (KeywordFetch "FETCH")
    (Whitespace " ")
    (KeywordFirst "FIRST")
    (Whitespace " ")
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordOnly "ONLY")))"#
  );

  assert_tree!(
    "SELECT a FROM t FETCH NEXT 5 PERCENT ROWS WITH TIES",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (FetchClause
    (Whitespace " ")
    (KeywordFetch "FETCH")
    (Whitespace " ")
    (KeywordNext "NEXT")
    (NumberLiteral
      (Whitespace " ")
      (Number "5"))
    (Whitespace " ")
    (KeywordPercent "PERCENT")
    (Whitespace " ")
    (KeywordRows "ROWS")
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordTies "TIES")))"#
  );
}
