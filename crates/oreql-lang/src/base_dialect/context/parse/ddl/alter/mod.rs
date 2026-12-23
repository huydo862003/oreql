//! Backbone parsing methods for `ALTER TABLE`
//!
//! Every public method here corresponds to an overrideable hook on [`DialectParser`](crate::base_dialect::DialectParser)

mod domain;
mod handlers;
mod sequence;
mod user;

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::base_dialect::context::parse::ddl::{ObjectHandlerConfig, ObjectTargetKind};
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `ALTER <object> ...` via `alter_objects` dispatch table
  #[inline]
  pub fn parse_alter<D: DialectParser>(&mut self, alter_objects: &SyntaxDispatchTable) {
    self.builder.start_node();
    // Consume `ALTER` keyword
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAlter));
    self.eat_next_significant_token::<D>();

    // Dispatch object type (`TABLE`, `VIEW`, `INDEX`, `SCHEMA`, `DATABASE`, etc)
    if let Some((entry, _)) = alter_objects.match_prefix::<D>(self)
      && let Some(parse_fn) = entry.parse_fn
    {
      parse_fn(self);
      return;
    }

    // Emit diagnostic and recover unknown ALTER target without duplicate error
    let range = self.peek_next_significant_token::<D>().string;
    self.emit_error(
      OreqlDiagnosticKind::ExpectedOneOf {
        expected: "TABLE, VIEW, INDEX, SCHEMA, DATABASE, or other object type",
      },
      range.start_byte_offset,
      range.end_byte_offset,
    );
    self.consume_error_tokens_until::<D>(|_| false);
    self.builder.finish_node(OreqlSyntaxKind::ErrorNode);
  }

  /// [Dispatch handler] Parse `ALTER TABLE [1] name action [, action ...]`
  ///
  /// - [1] postfix modifiers, e.g `IF EXISTS`, `ONLY`
  #[inline]
  pub fn parse_alter_table<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordTable));
    self.eat_next_significant_token::<D>(); // TABLE

    // [1] postfix modifiers via dispatch (e.g IF EXISTS, ONLY)
    D::parse_alter_table_postfix_modifier(self);

    // Table reference
    D::parse_name_reference(self);

    // Actions via dispatch table (supporting comma-separated multi-action ALTER TABLE)
    D::parse_alter_table_actions(self);

    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterTableStatement);
  }

  /// [Dispatch handler] Parse generic `ALTER <object_tokens> [IF EXISTS] target ...` body
  #[inline]
  pub fn parse_alter_object<D: DialectParser>(&mut self, config: &ObjectHandlerConfig) {
    debug_assert!(!config.prefix.is_empty());
    for _ in config.prefix {
      self.eat_next_significant_token::<D>();
    }

    // Postfix modifiers via dispatch table, e.g `IF EXISTS`
    D::parse_alter_object_postfix_modifier(self);

    // Target reference
    match config.target_kind {
      ObjectTargetKind::TableList | ObjectTargetKind::Table => D::parse_name_reference(self),
      ObjectTargetKind::Schema => D::parse_name_reference(self),
      ObjectTargetKind::Database => D::parse_name_reference(self),
      ObjectTargetKind::Function => D::parse_name_reference(self),
      ObjectTargetKind::Type => D::parse_name_reference(self),
    }

    // Object-specific actions via dispatch table
    D::parse_alter_object_actions(self);

    self.builder.finish_node(config.node_kind);
  }

  /// [Backbone] Parse postfix modifiers after `ALTER TABLE`, e.g `IF EXISTS`, `ONLY`
  #[inline]
  pub fn parse_alter_table_postfix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse ALTER TABLE actions using the dispatch table (supports `,`-separated actions)
  #[inline]
  pub fn parse_alter_table_actions<D: DialectParser>(&mut self, actions: &SyntaxDispatchTable) {
    let mut parsed_any = false;
    while let Some((entry, matched_count)) = actions.match_prefix::<D>(self) {
      parsed_any = true;
      if let Some(parse_fn) = entry.parse_fn {
        parse_fn(self);
      } else {
        for _ in 0..matched_count {
          self.eat_next_significant_token::<D>();
        }
      }
      // Consume comma separating multiple ALTER TABLE actions, requiring another action after it
      if self.eat_if::<D>(OreqlSyntaxKind::Comma) && actions.match_prefix::<D>(self).is_none() {
        let range = self.peek_next_significant_token::<D>().string;
        self.emit_error(
          OreqlDiagnosticKind::ExpectedOneOf {
            expected: "ALTER TABLE action",
          },
          range.start_byte_offset,
          range.end_byte_offset,
        );
        break;
      }
    }
    if !parsed_any {
      let range = self.peek_next_significant_token::<D>().string;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedOneOf {
          expected: "ALTER TABLE action",
        },
        range.start_byte_offset,
        range.end_byte_offset,
      );
    }
  }

  /// [Backbone] Parse postfix modifiers after non-TABLE `ALTER <object>`, e.g `IF EXISTS`
  #[inline]
  pub fn parse_alter_object_postfix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse actions for non-TABLE `ALTER <object>` statements
  #[inline]
  pub fn parse_alter_object_actions<D: DialectParser>(&mut self, actions: &SyntaxDispatchTable) {
    self.parse_dispatch::<D>(actions);
  }

  /// [Dispatch handler] Parse `ALTER SEQUENCE [IF EXISTS] name ...` body
  #[inline]
  pub fn parse_alter_sequence<D: DialectParser>(&mut self, actions: &SyntaxDispatchTable) {
    self.eat_next_significant_token::<D>(); // SEQUENCE
    D::parse_alter_object_postfix_modifier(self);
    D::parse_name_reference(self);
    self.parse_dispatch::<D>(actions);
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterSequenceStatement);
  }
}
