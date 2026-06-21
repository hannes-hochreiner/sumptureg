use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Expense {
    pub amount: f64,
    pub currency: String,
    pub date: String,        // "YYYY-MM-DD"
    pub category_id: String, // UUID as string
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expense_serializes_to_json() {
        let e = Expense {
            amount: 12.50,
            currency: "EUR".into(),
            date: "2026-06-21".into(),
            category_id: "c0000000-0000-0000-0000-000000000001".into(),
        };
        let json = serde_json::to_string(&e).unwrap();
        assert!(json.contains("\"amount\":12.5"));
        assert!(json.contains("\"currency\":\"EUR\""));
        assert!(json.contains("\"date\":\"2026-06-21\""));
    }

    #[test]
    fn expense_roundtrip() {
        let e = Expense {
            amount: 99.99,
            currency: "USD".into(),
            date: "2026-01-15".into(),
            category_id: "c0000000-0000-0000-0000-000000000005".into(),
        };
        let json = serde_json::to_string(&e).unwrap();
        let back: Expense = serde_json::from_str(&json).unwrap();
        assert_eq!(e, back);
    }
}
