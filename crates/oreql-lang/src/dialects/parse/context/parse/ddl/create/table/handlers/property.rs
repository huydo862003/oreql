//! Dispatch-table handlers for `CREATE TABLE` properties (`ENGINE`, `PARTITION BY`, `OPTIONS`, `WITH`, etc.).

use crate::dialects::parse::DialectParser;
use crate::dialects::parse::configs::{PropertyEquals, PropertyValue, TablePropertyConfig};
use crate::dialects::parse::context::ParserContext;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Dispatch handler] Parse a table property configured by [`TablePropertyConfig`] (wired via `create_table_post_*_properties`)
  #[inline]
  pub fn parse_table_property<D: DialectParser>(&mut self, config: &TablePropertyConfig) {
    debug_assert!(config.prefix_tokens > 0);
    self.builder.start_node(config.node_kind);
    for _ in 0..config.prefix_tokens {
      debug_assert!(!self.is_at_significant_kind::<D>(OreqlSyntaxKind::Eof));
      self.eat_next_significant_token::<D>();
    }
    if matches!(config.equals, PropertyEquals::Optional) {
      self.eat_if::<D>(OreqlSyntaxKind::Eq);
    }
    match config.value {
      PropertyValue::None => {}
      PropertyValue::Expression => D::parse_expression(self),
      PropertyValue::ExpressionList => {
        D::parse_expression(self);
        while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          D::parse_expression(self);
        }
      }
      PropertyValue::Identifier => D::parse_identifier(self),
    }
    self.builder.finish_node(config.node_kind);
  }

  /// [Dispatch handler] Parse `ON COMMIT { PRESERVE ROWS | DELETE ROWS | DROP }` table property (wired via `create_table_post_*_properties`)
  #[inline]
  pub fn parse_table_on_commit_property<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOn));
    self.builder.start_node(OreqlSyntaxKind::OnCommitProperty);
    self.eat_next_significant_token::<D>(); // ON
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCommit));
    self.eat_next_significant_token::<D>(); // COMMIT
    match self.next_significant_kind::<D>() {
      OreqlSyntaxKind::KeywordPreserve | OreqlSyntaxKind::KeywordDelete => {
        self.eat_next_significant_token::<D>();
        self.eat_if::<D>(OreqlSyntaxKind::KeywordRows);
      }
      OreqlSyntaxKind::KeywordDrop => {
        self.eat_next_significant_token::<D>();
      }
      _ => {}
    }
    self.builder.finish_node(OreqlSyntaxKind::OnCommitProperty);
  }

  /// [Dispatch handler] Parse `INHERITS (parent1, parent2, ...)` table property (wired via `create_table_post_*_properties`)
  #[inline]
  pub fn parse_table_inherits_property<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordInherits));
    self.builder.start_node(OreqlSyntaxKind::InheritsProperty);
    self.eat_next_significant_token::<D>(); // INHERITS
    if self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    ) {
      while !matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::RParen
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::CustomStatementDelimiter
          | OreqlSyntaxKind::Eof
      ) {
        D::parse_table_reference(self);
        if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
      self.expect::<D>(
        OreqlSyntaxKind::RParen,
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
    }
    self.builder.finish_node(OreqlSyntaxKind::InheritsProperty);
  }

  /// [Dispatch handler] Parse `FOR VALUES ...` or `DEFAULT` partition bound property (wired via `create_table_post_*_properties`)
  #[inline]
  pub fn parse_table_partition_bound_property<D: DialectParser>(&mut self) {
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordDefault | OreqlSyntaxKind::KeywordFor
    ));
    self
      .builder
      .start_node(OreqlSyntaxKind::PartitionBoundProperty);
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordDefault) {
      // `DEFAULT` partition
    } else if self.eat_if::<D>(OreqlSyntaxKind::KeywordFor) {
      self.eat_if::<D>(OreqlSyntaxKind::KeywordValues);
      // Consume partition bound spec: `IN (...)`, `FROM (...) TO (...)`, `WITH (...)`
      while matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::KeywordIn
          | OreqlSyntaxKind::KeywordFrom
          | OreqlSyntaxKind::KeywordTo
          | OreqlSyntaxKind::KeywordWith
      ) {
        self.eat_next_significant_token::<D>();
        D::parse_expression(self);
      }
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::PartitionBoundProperty);
  }
}
