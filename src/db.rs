use mysql_async::{OptsBuilder, Pool};

#[derive(Clone)]
pub struct AppState{
    pub db: Pool
}

pub async fn config_db() -> AppState{
    let db_opts = OptsBuilder::default()
        .ip_or_hostname("localhost")
        .tcp_port(3306)
        .db_name(Some("grainsandpages"))
        .user(Some("user"))
        .pass(Some("backend1234"));

    AppState {
        db: Pool::new(db_opts)
    }
}