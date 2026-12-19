mod alter_other;
mod alter_table;
mod constraints;
mod create;
mod routines;
mod triggers;

pub use alter_other::*;
pub use alter_table::*;
pub use constraints::*;
pub use create::*;
pub use routines::*;
pub use triggers::*;

use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// Parse a single T-SQL option item (`key = val` as `BinaryExpression`, or `key(args)`)
#[inline]
pub(super) fn parse_tsql_option_item(context: &mut ParserContext<'_>) {
  let has_eq = context.peek_nth_significant_token::<TsqlDialect>(1).kind == OreqlSyntaxKind::Eq;
  let checkpoint = context.builder.checkpoint();
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::Identifier) {
    TsqlDialect::parse_identifier(context);
  } else if !context.is_at_statement_end::<TsqlDialect>() {
    context.eat_next_significant_token::<TsqlDialect>();
  }
  if has_eq {
    context.builder.start_node_at(checkpoint);
    context.builder.start_node();
    context.eat_next_significant_token::<TsqlDialect>(); // =
    context.builder.finish_node(OreqlSyntaxKind::Operator);
    if matches!(
      context.next_significant_kind::<TsqlDialect>(),
      OreqlSyntaxKind::KeywordOn
        | OreqlSyntaxKind::KeywordDefault
        | OreqlSyntaxKind::KeywordAll
        | OreqlSyntaxKind::HexString
    ) {
      context.eat_next_significant_token::<TsqlDialect>();
    } else if !context.is_at_statement_end::<TsqlDialect>() {
      TsqlDialect::parse_expression(context);
    }
    context
      .builder
      .finish_node(OreqlSyntaxKind::BinaryExpression);
  } else if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::LParen) {
    parse_tsql_parenthesized_object_items(context);
  }
}

/// Parse T-SQL `WITH [VALUES] (opt = val, ...)` or `WITH opt, ...` as a `WithProperty` node
#[inline]
pub(super) fn parse_tsql_with_clause(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // WITH
  context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordValues);
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::LParen) {
    if !context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::RParen) {
      loop {
        parse_tsql_option_item(context);
        if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
    }
    context.expect::<TsqlDialect>(
      OreqlSyntaxKind::RParen,
      crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  } else {
    loop {
      parse_tsql_option_item(context);
      if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
  }
  context.builder.finish_node(OreqlSyntaxKind::WithProperty);
}

/// Parse parenthesized T-SQL object items `(...)` without assuming expression-only syntax
#[inline]
pub(super) fn parse_tsql_parenthesized_object_items(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // (
  parse_tsql_object_clauses_inner(context, true);
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::RParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
}

/// Shared helper for structured T-SQL `CREATE`/`ALTER` object clauses
#[inline]
pub(super) fn parse_tsql_object_clauses(context: &mut ParserContext<'_>) {
  parse_tsql_object_clauses_inner(context, false);
}

#[inline]
fn parse_tsql_object_clauses_inner(context: &mut ParserContext<'_>, stop_at_rparen: bool) {
  while !context.is_at_statement_end::<TsqlDialect>() {
    let kind = context.next_significant_kind::<TsqlDialect>();
    if stop_at_rparen && kind == OreqlSyntaxKind::RParen {
      break;
    }
    match kind {
      OreqlSyntaxKind::KeywordWith => parse_tsql_with_clause(context),
      OreqlSyntaxKind::LParen => parse_tsql_parenthesized_object_items(context),
      OreqlSyntaxKind::KeywordWhere => TsqlDialect::parse_where_clause(context),
      OreqlSyntaxKind::KeywordOn
      | OreqlSyntaxKind::KeywordFor
      | OreqlSyntaxKind::KeywordTo
      | OreqlSyntaxKind::KeywordFrom
      | OreqlSyntaxKind::KeywordAs
      | OreqlSyntaxKind::KeywordSet
      | OreqlSyntaxKind::KeywordAdd
      | OreqlSyntaxKind::KeywordDrop
      | OreqlSyntaxKind::KeywordAlter
      | OreqlSyntaxKind::KeywordAuthorization
      | OreqlSyntaxKind::Comma => {
        context.eat_next_significant_token::<TsqlDialect>();
      }
      OreqlSyntaxKind::Identifier => {
        if context.peek_nth_significant_token::<TsqlDialect>(1).kind == OreqlSyntaxKind::Dot {
          TsqlDialect::parse_table_reference(context);
        } else {
          parse_tsql_option_item(context);
        }
      }
      _ if kind != OreqlSyntaxKind::KeywordRange
        && TsqlDialect::parser_config()
          .data_type_keywords
          .contains(kind) =>
      {
        TsqlDialect::parse_data_type(context);
      }
      OreqlSyntaxKind::String
      | OreqlSyntaxKind::Number
      | OreqlSyntaxKind::Parameter
      | OreqlSyntaxKind::KeywordNull => TsqlDialect::parse_expression(context),
      _ => {
        if context.peek_nth_significant_token::<TsqlDialect>(1).kind == OreqlSyntaxKind::Eq {
          parse_tsql_option_item(context);
        } else {
          context.eat_next_significant_token::<TsqlDialect>();
        }
      }
    }
  }
}
