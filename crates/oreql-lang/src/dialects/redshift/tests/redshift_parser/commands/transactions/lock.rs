use super::*;

#[test]
fn redshift__lock__table__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "LOCK TABLE t IN EXCLUSIVE MODE",
    r#"(LockStatement
  (KeywordLock "LOCK")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (LockModeClause
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordExclusive "EXCLUSIVE")
    (Whitespace " ")
    (KeywordMode "MODE")))"#
  );
}

#[test]
fn redshift__lock_table__nowait__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "LOCK TABLE t NOWAIT",
    r#"(LockStatement
  (KeywordLock "LOCK")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordNowait "NOWAIT"))"#
  );
}

#[test]
fn redshift__lock_table__multiple__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "LOCK TABLE t1, t2",
    r#"(LockStatement
  (KeywordLock "LOCK")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "t2"))"#
  );
}
