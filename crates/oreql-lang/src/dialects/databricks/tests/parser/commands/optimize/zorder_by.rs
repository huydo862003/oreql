use super::*;

/// Databricks `OPTIMIZE TABLE t ZORDER BY (col1, col2)`
#[test]
fn databricks__commands__optimize__zorder_by__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "OPTIMIZE TABLE events ZORDER BY (event_date, user_id)",
    "(OptimizeTableStatement\n  (KeywordOptimize \"OPTIMIZE\")\n  (Whitespace \" \")\n  (KeywordTable \"TABLE\")\n  (Whitespace \" \")\n  (Identifier \"events\")\n  (ClusterByClause\n    (Whitespace \" \")\n    (KeywordZorder \"ZORDER\")\n    (Whitespace \" \")\n    (KeywordBy \"BY\")\n    (TupleExpression\n      (Whitespace \" \")\n      (LParen \"(\")\n      (Identifier \"event_date\")\n      (Comma \",\")\n      (Whitespace \" \")\n      (Identifier \"user_id\")\n      (RParen \")\"))))"
  );
}
