mod db;
mod rotas;

use axum::Router;
use tokio::net::TcpListener;

use db::config_db;

#[tokio::main]
async fn main() {
    let state = config_db().await;
    let app = Router::new()
        .merge(rotas::acesso::rotas())
        .with_state(state);
    let listener = TcpListener::bind("localhost:3000").await.expect("Erro");
    axum::serve(listener,app).await.expect("erro");
}
