use axum::{
    Json, Router, extract::State, http::StatusCode, routing::{
        get, post
    }
};
use mysql_async::prelude::Queryable;

use crate::db::AppState;

#[derive(serde::Deserialize)]
struct User{
    nome: String,
    senha: String
}

#[derive(serde::Serialize)]
struct Resposta{
    message: String
}
async fn login(State(state): State<AppState>, Json(body): Json<User>) -> (StatusCode,Json<Resposta>){
    let resposta = state.db.get_conn().await.unwrap().query_iter("Select * from usuarios;").await.unwrap();
    (StatusCode::ACCEPTED,Json(Resposta {
        message: format!("Nome: {}; Senha: {}", body.nome,body.senha)
    }))
}

pub fn rotas() -> Router<AppState>{
    Router::new()
        .route("/login", post(login))
}