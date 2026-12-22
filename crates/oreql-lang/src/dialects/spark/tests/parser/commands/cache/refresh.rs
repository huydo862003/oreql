use super::*;

/// Spark `REFRESH TABLE t` for reloading cached table metadata
#[test]
fn spark__commands__refresh__table__should_parse() {
  assert_tree!(
    SparkDialect,
    "REFRESH TABLE t",
    "(RefreshStatement\n  (KeywordRefresh \"REFRESH\")\n  (Whitespace \" \")\n  (KeywordTable \"TABLE\")\n  (Whitespace \" \")\n  (Identifier \"t\"))"
  );
}

/// Spark SQL `REFRESH FUNCTION f`: reload a function definition
#[test]
fn spark__refresh_function__should_parse() {
  assert_tree!(
    SparkDialect,
    "REFRESH FUNCTION f",
    r#"(RefreshStatement
  (KeywordRefresh "REFRESH")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "f"))"#
  );
}
