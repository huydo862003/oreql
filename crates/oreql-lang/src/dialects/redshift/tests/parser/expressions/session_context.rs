use super::*;

#[test]
fn redshift__user__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "USER",
    r#"(KeywordUser "USER")"#
  );
}
