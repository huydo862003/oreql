use super::*;
mod by_source_output;
mod output;
mod top_percent;
mod with_cte;

// T-SQL MERGE OUTPUT $action: the `$` prefix causes a tokenizer panic (tokenize_variable
// is called but `$` is not consumed as a variable): tokenizer-level bug,
// not just a parser gap: documented in gaps.md, no test added due to panic
