use axum::{
    Json, Router, extract::State, http::StatusCode, routing::{
        get, post
    }
};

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
async fn login(State(state): State<AppState> ,Json(user): Json<User>) -> (StatusCode,Json<Resposta>){
    (StatusCode::ACCEPTED,Json(Resposta {
        message: String::from("ola")
    }))
}

pub fn rotas() -> Router<AppState>{
    Router::new()
        .route("/login", get(login))
}