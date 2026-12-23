use super::*;

#[test]
fn mysql__flush__tables__should_parse() {
  assert_tree!(
    MysqlDialect,
    "FLUSH TABLES",
    r#"(FlushStatement
  (KeywordFlush "FLUSH")
  (Whitespace " ")
  (KeywordTables "TABLES"))"#
  );
}

#[test]
fn mysql__flush__privileges__should_parse() {
  assert_tree!(
    MysqlDialect,
    "FLUSH PRIVILEGES",
    r#"(FlushStatement
  (KeywordFlush "FLUSH")
  (Whitespace " ")
  (Identifier "PRIVILEGES"))"#
  );
}

#[test]
fn mysql__optimize__table__should_parse() {
  assert_tree!(
    MysqlDialect,
    "OPTIMIZE TABLE t",
    r#"(OptimizeTableStatement
  (KeywordOptimize "OPTIMIZE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn mysql__repair__table__should_parse() {
  assert_tree!(
    MysqlDialect,
    "REPAIR TABLE t",
    r#"(RepairTableStatement
  (KeywordRepair "REPAIR")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
