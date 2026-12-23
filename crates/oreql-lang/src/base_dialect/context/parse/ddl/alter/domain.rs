//! Dispatch-table leaf handlers for `ALTER DOMAIN` actions

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `ALTER DOMAIN name action` using `alter_domain_actions` dispatch table
  #[inline]
  pub fn parse_alter_domain<D: DialectParser>(&mut self, actions: &SyntaxDispatchTable) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDomain));
    self.eat_next_significant_token::<D>(); // DOMAIN
    D::parse_alter_object_postfix_modifier(self);
    D::parse_name_reference(self);
    self.parse_dispatch::<D>(actions);
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterDomainStatement);
  }

  /// [Dispatch handler] `SET DEFAULT <expr>` for ALTER DOMAIN
  #[inline]
  pub(crate) fn parse_alter_domain_set_default<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSet));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // SET
    self.expect::<D>(
      OreqlSyntaxKind::KeywordDefault,
      OreqlDiagnosticKind::ExpectedToken {
        expected: "DEFAULT",
      },
    );
    D::parse_expression(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterDomainSetDefaultClause);
  }

  /// [Dispatch handler] `DROP DEFAULT` for ALTER DOMAIN
  #[inline]
  pub(crate) fn parse_alter_domain_drop_default<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDrop));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // DROP
    self.expect::<D>(
      OreqlSyntaxKind::KeywordDefault,
      OreqlDiagnosticKind::ExpectedToken {
        expected: "DEFAULT",
      },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterDomainDropDefaultClause);
  }

  /// [Dispatch handler] `SET NOT NULL` for ALTER DOMAIN
  #[inline]
  pub(crate) fn parse_alter_domain_set_not_null<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSet));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // SET
    self.eat_next_significant_token::<D>(); // NOT
    self.eat_next_significant_token::<D>(); // NULL
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterDomainSetNotNullClause);
  }

  /// [Dispatch handler] `DROP NOT NULL` for ALTER DOMAIN
  #[inline]
  pub(crate) fn parse_alter_domain_drop_not_null<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDrop));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // DROP
    self.eat_next_significant_token::<D>(); // NOT
    self.eat_next_significant_token::<D>(); // NULL
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterDomainDropNotNullClause);
  }

  /// [Dispatch handler] `ADD CONSTRAINT [name] CHECK (expr)` for ALTER DOMAIN (ISO SQL)
  #[inline]
  pub(crate) fn parse_alter_domain_add_constraint<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAdd));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // ADD
    self.eat_next_significant_token::<D>(); // CONSTRAINT
    // Optional constraint name before CHECK
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCheck) {
      D::parse_identifier(self);
    }
    // Parse the CHECK constraint expression
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // CHECK
    D::parse_expression(self);
    self.builder.finish_node(OreqlSyntaxKind::CheckConstraint);
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterDomainAddConstraintClause);
  }

  /// [Dispatch handler] `DROP CONSTRAINT [IF EXISTS] name [CASCADE|RESTRICT]` for ALTER DOMAIN
  #[inline]
  pub(crate) fn parse_alter_domain_drop_constraint<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDrop));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // DROP
    self.eat_next_significant_token::<D>(); // CONSTRAINT
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordIf) {
      self.parse_if_exists_clause::<D>();
    }
    D::parse_identifier(self); // constraint name
    // Optional CASCADE or RESTRICT
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordCascade | OreqlSyntaxKind::KeywordRestrict
    ) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>();
      self
        .builder
        .finish_node(OreqlSyntaxKind::DropBehaviorClause);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterDomainDropConstraintClause);
  }
}
