use super::*;

/// Spark special float literals Inf, Infinity, NaN are not registered keywords - parse as Identifier
#[test]
fn spark__inf_literal__should_parse() {
  assert_expression!(
    SparkDialect,
    "Inf",
    r#"(Identifier "Inf")"#
  );
}
