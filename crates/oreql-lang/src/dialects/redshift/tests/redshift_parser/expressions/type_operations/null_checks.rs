use super::*;

#[test]
fn redshift__isnull__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col ISNULL",
    r#"(Identifier "col")"#
  );
}

#[test]
fn redshift__notnull__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col NOTNULL",
    r#"(Identifier "col")"#
  );
}
