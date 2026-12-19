//! Session and routine command parsers: `SET`, `USE`, `DESCRIBE`, `CALL`, `SAVEPOINT`, `RELEASE`, `DECLARE`

use crate::OreqlSyntaxKind;
use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;

impl ParserContext<'_> {
  /// [Backbone] Parse `SET [1] { special_form | variable { = | := | TO } value [, ...] }`
  ///
  /// - [1] prefix modifiers, e.g `SESSION`, `LOCAL`, `GLOBAL`
  #[inline]
  pub fn parse_set_statement<D: DialectParser>(&mut self, config: &SetConfig<'_>) {
    self.builder.start_node();
    // Consume leading `SET` keyword
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSet));
    self.eat_next_significant_token::<D>();

    // Parse optional scope prefix modifiers via dispatch table
    D::parse_set_prefix_modifier(self);

    // Dispatch dialect-specific special SET forms (e.g `SET TRANSACTION ...`, `SET TIME ZONE ...`, `SET NAMES ...`)
    if let Some((entry, matched_count)) = config.special_forms.match_prefix::<D>(self) {
      if let Some(parse_fn) = entry.parse_fn {
        parse_fn(self);
      } else {
        for _ in 0..matched_count {
          self.eat_next_significant_token::<D>();
        }
      }
      self.builder.finish_node(OreqlSyntaxKind::SetStatement);
      return;
    }

    // Parse comma-separated variable assignments
    loop {
      let lhs_checkpoint = self.builder.checkpoint();
      D::parse_identifier(self);
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::Dot) {
        self.builder.start_node_at(lhs_checkpoint);
        while self.eat_if::<D>(OreqlSyntaxKind::Dot) {
          D::parse_identifier(self);
        }
        self.builder.finish_node(OreqlSyntaxKind::DotExpression);
      }
      if matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::Eq | OreqlSyntaxKind::ColonEq | OreqlSyntaxKind::KeywordTo
      ) {
        self.eat_next_significant_token::<D>();
        D::parse_expression(self);
      }
      if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    self.builder.finish_node(OreqlSyntaxKind::SetStatement);
  }

  /// [Backbone] Parse prefix modifiers after `SET`, e.g `SESSION`, `LOCAL`, `GLOBAL`
  #[inline]
  pub fn parse_set_prefix_modifier<D: DialectParser>(&mut self, modifiers: &SyntaxDispatchTable) {
    self.parse_repeatable_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse `USE [1] target`
  ///
  /// - [1] optional object kind, e.g `DATABASE`, `SCHEMA`, `WAREHOUSE`, `ROLE`
  #[inline]
  pub fn parse_use_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    // Consume leading `USE` keyword
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordUse));
    self.eat_next_significant_token::<D>();
    // Parse optional object kind and target reference
    D::parse_use_prefix_modifier(self);
    D::parse_database_reference(self);
    self.builder.finish_node(OreqlSyntaxKind::UseStatement);
  }

  /// [Backbone] Parse optional object kind after `USE`, e.g `DATABASE`, `SCHEMA`
  #[inline]
  pub fn parse_use_prefix_modifier<D: DialectParser>(
    &mut self,
    object_kinds: &SyntaxDispatchTable,
  ) {
    self.parse_repeatable_dispatch::<D>(object_kinds);
  }

  /// [Backbone] Parse `DESCRIBE [1] target` or `DESC [1] target`
  ///
  /// - [1] options and object kinds, e.g `EXTENDED`, `FORMATTED`, `TABLE`, `VIEW`, `SCHEMA`, `DATABASE`
  #[inline]
  pub fn parse_describe_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    // Consume `DESCRIBE` or `DESC` keyword
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordDescribe | OreqlSyntaxKind::KeywordDesc
    ));
    self.eat_next_significant_token::<D>();
    // Parse optional options/object kind and target reference
    D::parse_describe_prefix_modifier(self);
    D::parse_table_reference(self);
    self.builder.finish_node(OreqlSyntaxKind::DescribeStatement);
  }

  /// [Backbone] Parse options/object kinds after `DESCRIBE`/`DESC`
  #[inline]
  pub fn parse_describe_prefix_modifier<D: DialectParser>(
    &mut self,
    options: &SyntaxDispatchTable,
  ) {
    self.parse_repeatable_dispatch::<D>(options);
  }

  /// [Backbone] Parse `CALL procedure(args)`
  #[inline]
  pub fn parse_call_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    // Consume `CALL` keyword and procedure reference
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCall));
    self.eat_next_significant_token::<D>();
    D::parse_function_reference(self);
    // Parse optional parenthesized argument list
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.parse_parenthesized_expression_list::<D>();
    }
    self.builder.finish_node(OreqlSyntaxKind::CallStatement);
  }

  /// [Backbone] Parse `SAVEPOINT name`
  #[inline]
  pub fn parse_savepoint_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSavepoint));
    self.eat_next_significant_token::<D>(); // SAVEPOINT
    D::parse_identifier(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::SavepointStatement);
  }

  /// [Backbone] Parse `RELEASE [SAVEPOINT] name`
  #[inline]
  pub fn parse_release_savepoint_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordRelease));
    self.eat_next_significant_token::<D>(); // RELEASE
    self.eat_if::<D>(OreqlSyntaxKind::KeywordSavepoint);
    D::parse_identifier(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::ReleaseSavepointStatement);
  }

  /// [Backbone] Parse `LISTEN channel`
  #[inline]
  pub fn parse_listen_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordListen));
    self.eat_next_significant_token::<D>(); // LISTEN
    D::parse_identifier(self);
    self.builder.finish_node(OreqlSyntaxKind::ListenStatement);
  }

  /// [Backbone] Parse `NOTIFY channel [, 'payload']`
  #[inline]
  pub fn parse_notify_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordNotify));
    self.eat_next_significant_token::<D>(); // NOTIFY
    D::parse_identifier(self);
    if self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      D::parse_expression(self);
    }
    self.builder.finish_node(OreqlSyntaxKind::NotifyStatement);
  }

  /// [Backbone] Parse `DECLARE name [AS] data_type [DEFAULT expr | = expr]` or `DECLARE name CURSOR [FOR query]`
  #[inline]
  pub fn parse_declare_statement<D: DialectParser>(&mut self) {
    self.builder.start_node();
    // Consume `DECLARE` keyword and variable/cursor name
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordDeclare));
    self.eat_next_significant_token::<D>();
    D::parse_identifier(self);

    // Dispatch between `CURSOR [FOR query]` and variable `[AS] data_type [DEFAULT|= expr] [, ...]`
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordCursor) {
      if self.eat_if::<D>(OreqlSyntaxKind::KeywordFor) {
        D::parse_dml_query_statement(self);
      }
    } else {
      loop {
        self.eat_if::<D>(OreqlSyntaxKind::KeywordAs);
        D::parse_data_type(self);
        if self.eat_if::<D>(OreqlSyntaxKind::KeywordDefault)
          || self.eat_if::<D>(OreqlSyntaxKind::Eq)
        {
          D::parse_expression(self);
        }
        if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          break;
        }
        D::parse_identifier(self);
      }
    }

    self.builder.finish_node(OreqlSyntaxKind::DeclareStatement);
  }
}

#[derive(Clone, Copy)]
pub struct SetConfig<'a> {
  pub special_forms: &'a SyntaxDispatchTable,
}

impl SetConfig<'static> {
  /// Construct a `SetConfig` from a dialect's parser config
  #[inline]
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      special_forms: &config.set_special_forms,
    }
  }
}
