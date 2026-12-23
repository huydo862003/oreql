use crate::OreqlSyntaxKind::{self, *};
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::HiveDialect;

/// [Dispatch handler] Parse `USING JAR|FILE|ARCHIVE 'resource' [, JAR|FILE|ARCHIVE 'resource' ...]` as a CREATE FUNCTION property
pub fn parse_create_function_using_resources(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordUsing));
  context.eat_next_significant_token::<HiveDialect>(); // USING
  loop {
    context.eat_next_significant_token::<HiveDialect>(); // JAR, FILE, or ARCHIVE
    HiveDialect::parse_expression(context); // 'resource.jar'
    if !context.eat_if::<HiveDialect>(OreqlSyntaxKind::Comma) {
      break;
    }
  }
}

/// [Dispatch handler] Parse Hive `PARTITIONED BY (col_name type [, ...])` - column definitions inside parens
pub fn parse_partitioned_by_property(context: &mut ParserContext<'_>) {
  debug_assert!(matches!(
    context.next_significant_kind::<HiveDialect>(),
    KeywordPartitionBy | KeywordPartitionedBy | KeywordPartitionedByUnderscore
  ));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // PARTITIONED BY
  if context.eat_if::<HiveDialect>(LParen) {
    while !matches!(
      context.next_significant_kind::<HiveDialect>(),
      OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
    ) {
      context.parse_non_cta_column_definition::<HiveDialect>();
      if !context.eat_if::<HiveDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    context.eat_if::<HiveDialect>(RParen);
  }
  context.builder.finish_node(PartitionByProperty);
}

/// [Dispatch handler] Parse `ROW FORMAT DELIMITED [FIELDS TERMINATED BY '...' [ESCAPED BY '...']]
///                              [COLLECTION ITEMS TERMINATED BY '...']
///                              [MAP KEYS TERMINATED BY '...']
///                              [LINES TERMINATED BY '...']`
/// or `ROW FORMAT SERDE 'class' [WITH SERDEPROPERTIES (...)]`
pub fn parse_row_format_property(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordRowFormat));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // ROW FORMAT
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordDelimited) {
    context.eat_next_significant_token::<HiveDialect>(); // DELIMITED
    parse_delimited_clauses(context);
  } else if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordSerde) {
    context.eat_next_significant_token::<HiveDialect>(); // SERDE
    HiveDialect::parse_expression(context); // serde class name
    if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordWith) {
      context.eat_next_significant_token::<HiveDialect>(); // WITH
      context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordSerdeproperties);
      HiveDialect::parse_atom(context); // (key=val, ...)
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::RowFormatProperty);
}

fn parse_delimited_clauses(context: &mut ParserContext<'_>) {
  // FIELDS TERMINATED BY '...' [ESCAPED BY '...']
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordFields) {
    context.eat_next_significant_token::<HiveDialect>(); // FIELDS
    if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordTerminated) {
      context.eat_next_significant_token::<HiveDialect>(); // TERMINATED
      context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordBy);
      HiveDialect::parse_expression(context);
    }
    if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordEscaped) {
      context.eat_next_significant_token::<HiveDialect>(); // ESCAPED
      context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordBy);
      HiveDialect::parse_expression(context);
    }
  }
  // COLLECTION ITEMS TERMINATED BY '...'
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordCollection) {
    context.eat_next_significant_token::<HiveDialect>(); // COLLECTION
    context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordItems);
    if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordTerminated) {
      context.eat_next_significant_token::<HiveDialect>(); // TERMINATED
      context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordBy);
      HiveDialect::parse_expression(context);
    }
  }
  // MAP KEYS TERMINATED BY '...'
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordMap) {
    context.eat_next_significant_token::<HiveDialect>(); // MAP
    context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordKeys);
    if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordTerminated) {
      context.eat_next_significant_token::<HiveDialect>(); // TERMINATED
      context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordBy);
      HiveDialect::parse_expression(context);
    }
  }
  // LINES TERMINATED BY '...'
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordLines) {
    context.eat_next_significant_token::<HiveDialect>(); // LINES
    if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordTerminated) {
      context.eat_next_significant_token::<HiveDialect>(); // TERMINATED
      context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordBy);
      HiveDialect::parse_expression(context);
    }
  }
}

/// [Dispatch handler] Parse `SKEWED BY (col_list) ON (value_list) [STORED AS DIRECTORIES]`
pub fn parse_skewed_by_property(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordSkewed));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // SKEWED
  context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordBy);
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::LParen) {
    HiveDialect::parse_atom(context); // (col_list)
  }
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordOn) {
    context.eat_next_significant_token::<HiveDialect>(); // ON
    HiveDialect::parse_atom(context); // (value_list)
  }
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordStored) {
    context.eat_next_significant_token::<HiveDialect>(); // STORED
    context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordAs);
    context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordDirectories);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::SkewedByProperty);
}

/// [Dispatch handler] Parse `INPUTFORMAT 'class' OUTPUTFORMAT 'class'`
pub fn parse_inputformat_property(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordInputformat));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // INPUTFORMAT
  HiveDialect::parse_expression(context); // input class
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordOutputformat) {
    context.eat_next_significant_token::<HiveDialect>(); // OUTPUTFORMAT
    HiveDialect::parse_expression(context); // output class
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::InputformatProperty);
}

/// [Dispatch handler] Parse `CLUSTERED BY (cols) [SORTED BY (cols)] INTO N BUCKETS`
pub fn parse_clustered_by_property(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordClusteredBy));
  context.builder.start_node();
  context.eat_next_significant_token::<HiveDialect>(); // CLUSTERED BY
  if context.eat_if::<HiveDialect>(OreqlSyntaxKind::LParen) {
    while !matches!(
      context.next_significant_kind::<HiveDialect>(),
      OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
    ) {
      HiveDialect::parse_expression(context);
      if !context.eat_if::<HiveDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    context.eat_if::<HiveDialect>(OreqlSyntaxKind::RParen);
  }
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordSortBy)
    || context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordSortedBy)
  {
    context.eat_next_significant_token::<HiveDialect>(); // SORTED BY
    if context.eat_if::<HiveDialect>(OreqlSyntaxKind::LParen) {
      while !matches!(
        context.next_significant_kind::<HiveDialect>(),
        OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
      ) {
        super::super::super::dml::parse_sort_item(context);
        if !context.eat_if::<HiveDialect>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
      context.eat_if::<HiveDialect>(OreqlSyntaxKind::RParen);
    }
  }
  if context.is_at_significant_kind::<HiveDialect>(OreqlSyntaxKind::KeywordInto) {
    context.eat_next_significant_token::<HiveDialect>(); // INTO
    HiveDialect::parse_expression(context); // N
    context.eat_if::<HiveDialect>(OreqlSyntaxKind::KeywordBuckets); // BUCKETS
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ClusteredByProperty);
}
