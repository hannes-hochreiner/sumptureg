use rustend_client::{IndexSchema, Repository};

pub fn make_schema() -> IndexSchema {
    IndexSchema::new()
        .version(1)
        .add("expenses_by_date", "expense", "date")
        .add("expenses_by_category", "expense", "category_id")
        .add("categories_by_name", "category", "name")
}

pub async fn open_repository() -> Result<Repository, rustend_client::error::RustendClientError> {
    let schema = make_schema();
    Repository::open("sumptureg", schema, "/api").await
}
