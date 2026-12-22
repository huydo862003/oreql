use super::*;

/// Spark SQL `RESET spark.sql.shuffle.partitions`: reset a Spark config property to default
#[test]
fn spark__reset_config__should_parse() {
  assert_tree!(
    SparkDialect,
    "RESET spark.sql.shuffle.partitions",
    r#"(ResetStatement
  (KeywordReset "RESET")
  (DotExpression
    (Whitespace " ")
    (Identifier "spark")
    (Dot ".")
    (Identifier "sql")
    (Dot ".")
    (Identifier "shuffle")
    (Dot ".")
    (Identifier "partitions")))"#
  );
}
