use super::*;

#[test]
fn redshift__vacuum__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "VACUUM t",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn redshift__vacuum__bare__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "VACUUM",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM"))"#
  );
}

#[test]
fn redshift__vacuum__full__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "VACUUM FULL t",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (KeywordFull "FULL")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn redshift__vacuum__sort_only__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "VACUUM SORT ONLY t",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (KeywordSort "SORT")
  (Whitespace " ")
  (KeywordOnly "ONLY")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn redshift__vacuum__delete_only__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "VACUUM DELETE ONLY t",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (KeywordDelete "DELETE")
  (Whitespace " ")
  (KeywordOnly "ONLY")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn redshift__vacuum__to_percent__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "VACUUM t TO 95 PERCENT",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordTo "TO")
  (NumberLiteral
    (Whitespace " ")
    (Number "95"))
  (Whitespace " ")
  (KeywordPercent "PERCENT"))"#
  );
}

#[test]
fn redshift__vacuum__reindex__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "VACUUM REINDEX t",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (KeywordReindex "REINDEX")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn redshift__vacuum__recluster__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "VACUUM RECLUSTER t",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (KeywordRecluster "RECLUSTER")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn redshift__vacuum__full_to_percent__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "VACUUM FULL t TO 95 PERCENT",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (KeywordFull "FULL")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordTo "TO")
  (NumberLiteral
    (Whitespace " ")
    (Number "95"))
  (Whitespace " ")
  (KeywordPercent "PERCENT"))"#
  );
}

#[test]
fn redshift__vacuum__boost__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "VACUUM BOOST t",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (KeywordBoost "BOOST")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
