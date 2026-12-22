//! Backbone parsing methods for transaction statements
//!
//! Every public method here corresponds to an overrideable hook on [`DialectParser`](crate::base_dialect::DialectParser)

use crate::OreqlSyntaxKind;
use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;

impl ParserContext<'_> {
  /// [Backbone] Parse `BEGIN [TRANSACTION|WORK] [1] [TRANSACTION|WORK]`
  ///
  /// - [1] options, e.g SQLite `DEFERRED`/`IMMEDIATE`/`EXCLUSIVE` or isolation level / read mode
  pub fn parse_begin<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordBegin | OreqlSyntaxKind::KeywordStart
    ));
    self.eat_next_significant_token::<D>(); // BEGIN or START

    // Optional TRANSACTION or WORK keyword before options (ANSI/PG)
    self.eat_optional_transaction_or_work::<D>();

    // [1] options via dispatch table
    D::parse_begin_post_keyword(self);

    // Optional TRANSACTION or WORK keyword after options (SQLite `BEGIN IMMEDIATE TRANSACTION`)
    self.eat_optional_transaction_or_work::<D>();

    self.builder.finish_node(OreqlSyntaxKind::BeginStatement);
  }

  /// [Backbone] Parse BEGIN options using dispatch table
  pub fn parse_begin_post_keyword<D: DialectParser>(&mut self, options: &SyntaxDispatchTable) {
    self.parse_dispatch::<D>(options);
  }

  /// [Backbone] Parse `COMMIT [TRANSACTION|WORK] [1]`
  ///
  /// - [1] options, e.g `AND [NO] CHAIN`, `RELEASE`
  pub fn parse_commit<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCommit));
    self.eat_next_significant_token::<D>(); // COMMIT

    // Optional TRANSACTION or WORK keyword
    self.eat_optional_transaction_or_work::<D>();

    // [1] options via dispatch table
    D::parse_commit_post_keyword(self);

    self.builder.finish_node(OreqlSyntaxKind::CommitStatement);
  }

  /// [Backbone] Parse COMMIT options using dispatch table
  pub fn parse_commit_post_keyword<D: DialectParser>(&mut self, options: &SyntaxDispatchTable) {
    self.parse_dispatch::<D>(options);
  }

  /// [Backbone] Parse `ROLLBACK [TRANSACTION|WORK] [TO [SAVEPOINT] name] [1]`
  ///
  /// - [1] options, e.g `AND [NO] CHAIN`, `RELEASE`
  pub fn parse_rollback<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordRollback));
    self.eat_next_significant_token::<D>(); // ROLLBACK

    // Optional TRANSACTION or WORK keyword (works before `TO [SAVEPOINT] name` as well)
    self.eat_optional_transaction_or_work::<D>();

    // Optional TO [SAVEPOINT] name
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordTo) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // TO
      self.eat_if::<D>(OreqlSyntaxKind::KeywordSavepoint);
      D::parse_identifier(self);
      self.builder.finish_node(OreqlSyntaxKind::RollbackToClause);
    }

    // [1] options via dispatch table
    D::parse_rollback_post_keyword(self);

    self.builder.finish_node(OreqlSyntaxKind::RollbackStatement);
  }

  /// [Backbone] Parse ROLLBACK options using dispatch table
  pub fn parse_rollback_post_keyword<D: DialectParser>(&mut self, options: &SyntaxDispatchTable) {
    self.parse_dispatch::<D>(options);
  }

  /// Consume an optional `TRANSACTION` or `WORK` filler keyword
  fn eat_optional_transaction_or_work<D: DialectParser>(&mut self) {
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordTransaction | OreqlSyntaxKind::KeywordWork
    ) {
      self.eat_next_significant_token::<D>();
    }
  }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
  use crate::assert_tree;

  #[test]
  fn begin_work__should_parse() {
    assert_tree!(
      "BEGIN WORK",
      r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordWork "WORK"))"#
    );
  }

  #[test]
  fn rollback_to__should_parse() {
    assert_tree!(
      "ROLLBACK TO mysavepoint",
      r#"(RollbackStatement
  (KeywordRollback "ROLLBACK")
  (RollbackToClause
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "mysavepoint")))"#
    );
  }

  #[test]
  fn rollback_work_to_savepoint__should_parse() {
    assert_tree!(
      "ROLLBACK WORK TO SAVEPOINT sp1",
      r#"(RollbackStatement
  (KeywordRollback "ROLLBACK")
  (Whitespace " ")
  (KeywordWork "WORK")
  (RollbackToClause
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (KeywordSavepoint "SAVEPOINT")
    (Whitespace " ")
    (Identifier "sp1")))"#
    );
  }

  #[test]
  fn begin_transaction__should_parse() {
    assert_tree!(
      "BEGIN TRANSACTION",
      r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
    );
  }

  #[test]
  fn commit_plain__should_parse() {
    assert_tree!(
      "COMMIT",
      r#"(CommitStatement
  (KeywordCommit "COMMIT"))"#
    );
  }

  #[test]
  fn rollback_to_savepoint__should_parse() {
    assert_tree!(
      "ROLLBACK TO SAVEPOINT sp1",
      r#"(RollbackStatement
  (KeywordRollback "ROLLBACK")
  (RollbackToClause
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (KeywordSavepoint "SAVEPOINT")
    (Whitespace " ")
    (Identifier "sp1")))"#
    );
  }
}
