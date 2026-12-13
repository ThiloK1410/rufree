mod api;
mod state;
mod db;

use db::DB;
use state::AppState;

use axum::Router;
use axum::routing::get;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let state = AppState::new(DB::open_default().await?);

    let app = Router::new()
        .route("/", get(|| async { "Hello World" }))
        .nest("/api", api::routes())
        .with_state(state);


    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    println!("listening on {}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
