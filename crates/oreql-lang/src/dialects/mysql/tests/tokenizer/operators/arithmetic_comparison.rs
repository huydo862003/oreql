use super::*;

/* null-safe equality */

/// Tests that the null-safe equality operator is tokenized as NullSafeEq
#[test]
fn mysql__null_safe_eq__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "<=>",
    r#"(NullSafeEq "<=>")
(Eof "")"#
  );
}

/* logical */
