use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Category {
    pub name: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_roundtrip() {
        let c = Category { name: "Transport".into() };
        let json = serde_json::to_string(&c).unwrap();
        let back: Category = serde_json::from_str(&json).unwrap();
        assert_eq!(c, back);
    }

    #[test]
    fn category_name_preserved() {
        let c = Category { name: "Home improvement".into() };
        let v: serde_json::Value = serde_json::to_value(&c).unwrap();
        assert_eq!(v["name"], "Home improvement");
    }
}
