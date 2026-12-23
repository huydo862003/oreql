//! Dispatch-table leaf handlers for `ALTER SEQUENCE` actions

use crate::OreqlSyntaxKind;
use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;

impl ParserContext<'_> {
  /// [Dispatch handler] `INCREMENT BY n`
  #[inline]
  pub(crate) fn parse_alter_sequence_increment_by<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // INCREMENT
    self.eat_next_significant_token::<D>(); // BY
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // <number>
    self.builder.finish_node(OreqlSyntaxKind::NumberLiteral);
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterSequenceIncrementByClause);
  }

  /// [Dispatch handler] `RESTART [WITH n]`
  #[inline]
  pub(crate) fn parse_alter_sequence_restart<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // RESTART
    self.eat_if::<D>(OreqlSyntaxKind::KeywordWith);
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::Number) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // <number>
      self.builder.finish_node(OreqlSyntaxKind::NumberLiteral);
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterSequenceRestartClause);
  }

  /// [Dispatch handler] `OWNED BY table.column`
  #[inline]
  pub(crate) fn parse_alter_sequence_owned_by<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // OWNED
    self.eat_next_significant_token::<D>(); // BY
    D::parse_name_reference(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterSequenceOwnedByClause);
  }

  /// [Dispatch handler] `MINVALUE n`
  #[inline]
  pub(crate) fn parse_alter_sequence_minvalue<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // MINVALUE
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // <number>
    self.builder.finish_node(OreqlSyntaxKind::NumberLiteral);
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterSequenceMinvalueClause);
  }

  /// [Dispatch handler] `MAXVALUE n`
  #[inline]
  pub(crate) fn parse_alter_sequence_maxvalue<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // MAXVALUE
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // <number>
    self.builder.finish_node(OreqlSyntaxKind::NumberLiteral);
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterSequenceMaxvalueClause);
  }

  /// [Dispatch handler] `NO MINVALUE`
  #[inline]
  pub(crate) fn parse_alter_sequence_no_minvalue<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // NO
    self.eat_next_significant_token::<D>(); // MINVALUE
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterSequenceNoMinvalueClause);
  }

  /// [Dispatch handler] `NO MAXVALUE`
  #[inline]
  pub(crate) fn parse_alter_sequence_no_maxvalue<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // NO
    self.eat_next_significant_token::<D>(); // MAXVALUE
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterSequenceNoMaxvalueClause);
  }

  /// [Dispatch handler] `CACHE n`
  #[inline]
  pub(crate) fn parse_alter_sequence_cache<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // CACHE
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // <number>
    self.builder.finish_node(OreqlSyntaxKind::NumberLiteral);
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterSequenceCacheClause);
  }

  /// [Dispatch handler] `NO CYCLE`
  #[inline]
  pub(crate) fn parse_alter_sequence_no_cycle<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // NO
    self.eat_next_significant_token::<D>(); // CYCLE
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterSequenceNoCycleClause);
  }

  /// [Dispatch handler] `START WITH n` (single compound token `KeywordStartWith`)
  #[inline]
  pub(crate) fn parse_alter_sequence_start_with<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // START WITH
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // <number>
    self.builder.finish_node(OreqlSyntaxKind::NumberLiteral);
    self
      .builder
      .finish_node(OreqlSyntaxKind::AlterSequenceStartWithClause);
  }
}
