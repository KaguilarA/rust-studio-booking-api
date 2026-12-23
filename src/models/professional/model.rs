#[derive(Clone, Debug, sqlx::FromRow)]
pub struct Professional {
    pub id: String,
    pub name: String,
}
