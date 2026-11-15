/// SQL data science query builder with aggregation and window function support.
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct AggQuery {
    pub table: String,
    pub group_by: Vec<String>,
    pub aggregates: Vec<(String, AggFunc, String)>, // (alias, func, col)
    pub having: Option<String>,
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AggFunc {
    Sum,
    Avg,
    Count,
    Min,
    Max,
    StdDev,
}

impl AggFunc {
    pub fn sql_name(&self) -> &str {
        match self {
            AggFunc::Sum => "SUM",
            AggFunc::Avg => "AVG",
            AggFunc::Count => "COUNT",
            AggFunc::Min => "MIN",
            AggFunc::Max => "MAX",
            AggFunc::StdDev => "STDDEV",
        }
    }
}

impl AggQuery {
    pub fn new(table: &str) -> Self {
        Self {
            table: table.into(),
            group_by: Vec::new(),
            aggregates: Vec::new(),
            having: None,
            limit: None,
        }
    }

    pub fn group_by(mut self, cols: &[&str]) -> Self {
        self.group_by = cols.iter().map(|s| s.to_string()).collect();
        self
    }

    pub fn agg(mut self, alias: &str, func: AggFunc, col: &str) -> Self {
        self.aggregates.push((alias.into(), func, col.into()));
        self
    }

    pub fn having(mut self, cond: &str) -> Self {
        self.having = Some(cond.into());
        self
    }
    pub fn limit(mut self, n: u32) -> Self {
        self.limit = Some(n);
        self
    }

    pub fn build(&self) -> String {
        let agg_parts: Vec<String> = self
            .aggregates
            .iter()
            .map(|(alias, func, col)| format!("{}({}) AS {}", func.sql_name(), col, alias))
            .collect();
        let select_cols: Vec<String> = self
            .group_by
            .iter()
            .cloned()
            .chain(agg_parts.into_iter())
            .collect();
        let mut q = format!("SELECT {} FROM {}", select_cols.join(", "), self.table);
        if !self.group_by.is_empty() {
            q.push_str(&format!(" GROUP BY {}", self.group_by.join(", ")));
        }
        if let Some(h) = &self.having {
            q.push_str(&format!(" HAVING {}", h));
        }
        if let Some(l) = self.limit {
            q.push_str(&format!(" LIMIT {}", l));
        }
        q
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_simple_agg_query_aaa() {
        let q = AggQuery::new("sales")
            .group_by(&["region"])
            .agg("total", AggFunc::Sum, "revenue")
            .build();
        assert!(q.contains("SUM(revenue) AS total"));
        assert!(q.contains("GROUP BY region"));
    }

    #[test]
    fn test_having_clause_aaa() {
        let q = AggQuery::new("orders")
            .group_by(&["customer_id"])
            .agg("n", AggFunc::Count, "*")
            .having("COUNT(*) > 5")
            .build();
        assert!(q.contains("HAVING COUNT(*) > 5"));
    }

    #[test]
    fn test_limit_aaa() {
        let q = AggQuery::new("logs").limit(100).build();
        assert!(q.contains("LIMIT 100"));
    }

    #[test]
    fn test_aggfunc_sql_name_aaa() {
        assert_eq!(AggFunc::StdDev.sql_name(), "STDDEV");
    }
}
