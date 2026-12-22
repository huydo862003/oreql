//! Dispatch-table handlers for `CREATE TABLE` properties (`ENGINE`, `PARTITION BY`, `OPTIONS`, `WITH`, etc)

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

/// How `=` is handled between a table property keyword prefix and its value
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyEqMode {
  /// No `=` is consumed
  None,
  /// Optional `=` is consumed if present
  Optional,
}

/// Value shape parsed after a table property keyword prefix
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyValueKind {
  /// Keyword-only property with no value, e.g `STRICT`, `WITHOUT ROWID`
  None,
  /// Single expression, e.g `ENGINE = InnoDB`, `LOCATION '/path'`, `WITH (...)`
  Expression,
  /// Comma-separated expression list, e.g `PARTITION BY a, b`
  ExpressionList,
  /// Single identifier, e.g `TABLESPACE ts`, `USING btree`, `ROW_FORMAT = DYNAMIC`
  Identifier,
}

/// Config for [`ParserContext::parse_table_property`](crate::base_dialect::ParserContext::parse_table_property)
#[derive(Debug, Clone, Copy)]
pub struct TablePropertyConfig {
  pub node_kind: OreqlSyntaxKind,
  pub prefix: &'static [OreqlSyntaxKind],
  pub eq: PropertyEqMode,
  pub value: PropertyValueKind,
}

impl ParserContext<'_> {
  /// [Dispatch handler] Parse a table property configured by [`TablePropertyConfig`] (wired via `create_table_post_*_properties`)
  pub fn parse_table_property<D: DialectParser>(&mut self, config: &TablePropertyConfig) {
    debug_assert!(!config.prefix.is_empty());
    self.builder.start_node();
    for _ in config.prefix {
      debug_assert!(!self.is_at_significant_kind::<D>(OreqlSyntaxKind::Eof));
      self.eat_next_significant_token::<D>();
    }
    if matches!(config.eq, PropertyEqMode::Optional) {
      self.eat_if::<D>(OreqlSyntaxKind::Eq);
    }
    match config.value {
      PropertyValueKind::None => {}
      PropertyValueKind::Expression => D::parse_expression(self),
      PropertyValueKind::ExpressionList => {
        self.parse_comma_separated_expressions::<D>();
      }
      PropertyValueKind::Identifier => D::parse_identifier(self),
    }
    self.builder.finish_node(config.node_kind);
  }

  /// [Dispatch handler] Parse `ON COMMIT { PRESERVE ROWS | DELETE ROWS | DROP }` table property (wired via `create_table_post_*_properties`)
  pub fn parse_table_on_commit_property<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOn));
    self.builder.start_node();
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
  pub fn parse_table_inherits_property<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordInherits));
    self.builder.start_node();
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
        D::parse_name_reference(self);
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

  /// [Dispatch handler] Parse `WITH [CASCADED | LOCAL] CHECK OPTION` clause on CREATE VIEW (ISO SQL F221)
  pub fn parse_with_check_option_clause<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWith));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // WITH
    self.eat_if::<D>(OreqlSyntaxKind::KeywordCascaded); // CASCADED (optional)
    self.eat_if::<D>(OreqlSyntaxKind::KeywordLocal); // LOCAL (optional)
    self.eat_next_significant_token::<D>(); // CHECK
    self.eat_next_significant_token::<D>(); // OPTION
    self
      .builder
      .finish_node(OreqlSyntaxKind::WithCheckOptionClause);
  }

  /// [Dispatch handler] Parse `WITH SYSTEM VERSIONING` clause (ISO SQL T151 system-versioned temporal tables)
  pub fn parse_with_system_versioning_clause<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWith));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // WITH
    self.eat_next_significant_token::<D>(); // SYSTEM
    self.eat_next_significant_token::<D>(); // VERSIONING
    self
      .builder
      .finish_node(OreqlSyntaxKind::WithSystemVersioningClause);
  }

  /// [Dispatch handler] Parse `WITH [NO] DATA` clause on `CREATE TABLE AS` or `REFRESH`
  pub fn parse_with_data_clause<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWith));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // WITH
    self.eat_if::<D>(OreqlSyntaxKind::KeywordNo); // NO (optional)
    self.eat_next_significant_token::<D>(); // DATA
    self.builder.finish_node(OreqlSyntaxKind::WithDataClause);
  }

  /// [Dispatch handler] Parse `FOR VALUES ...` or `DEFAULT` partition bound property (wired via `create_table_post_*_properties`)
  pub fn parse_table_partition_bound_property<D: DialectParser>(&mut self) {
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordDefault | OreqlSyntaxKind::KeywordFor
    ));
    self.builder.start_node();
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
