use super::*;

/* TABLESAMPLE */

/// TABLESAMPLE is not supported in SQLite
#[test]
#[ignore]
fn tablesample() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM t TABLESAMPLE (10 PERCENT)",
    r#"(ErrorNode
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Star "*")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordTableSample "TABLESAMPLE")
  (Whitespace " ")
  (LParen "(")
  (Number "10")
  (Whitespace " ")
  (KeywordPercent "PERCENT")
  (RParen ")"))"#
  );
}

/* LATERAL */

/// LATERAL subquery is not supported in SQLite
#[test]
#[ignore]
fn lateral_subquery() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM LATERAL (SELECT 1) AS sub",
    r#"(ErrorNode
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Star "*")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (KeywordLateral "LATERAL")
  (Whitespace " ")
  (LParen "(")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Number "1")
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "sub"))"#
  );
}

/* FOR UPDATE */

/// FOR UPDATE is not supported in SQLite
#[test]
#[ignore]
fn for_update() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM t FOR UPDATE",
    r#"(ErrorNode
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Star "*")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordUpdate "UPDATE"))"#
  );
}

/* QUALIFY */

/// QUALIFY is not supported in SQLite
#[test]
#[ignore]
fn qualify_clause() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t QUALIFY row_number() OVER () = 1",
    r#"(ErrorNode
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Identifier "a")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordQualify "QUALIFY")
  (Whitespace " ")
  (Identifier "row_number")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
  (KeywordOver "OVER")
  (Whitespace " ")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Number "1"))"#
  );
}

/* GROUP BY ROLLUP */

/// GROUP BY ROLLUP is not supported in SQLite
#[test]
#[ignore]
fn group_by_rollup() {
  assert_tree!(
    SqliteDialect,
    "SELECT a FROM t GROUP BY ROLLUP (a)",
    r#"(ErrorNode
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Identifier "a")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordGroupBy "GROUP BY")
  (Whitespace " ")
  (KeywordRollup "ROLLUP")
  (Whitespace " ")
  (LParen "(")
  (Identifier "a")
  (RParen ")"))"#
  );
}
