mod env;
use std::net::SocketAddrV4;
use tokio::signal;

use axum::Router;
use axum::routing::get;
use env::Config;
use sea_orm::{ConnectOptions, Database};
use tokio::net::TcpListener;

async fn ping() -> &'static str {
    "pong!"
}

#[tokio::main]
async fn main() {
    let env = envy::from_env::<Config>().unwrap();
    let db_config = ConnectOptions::new(env.db_url);
    let _db = Database::connect(db_config).await.unwrap();
    let socket = SocketAddrV4::new("0.0.0.0".parse().unwrap(), 8000);
    let listener = TcpListener::bind(socket).await.unwrap();
    let app = Router::new().route("/ping", get(ping));
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
}

async fn shutdown_signal() {
    let ctrl_c = async { signal::ctrl_c().await.unwrap() };
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .unwrap()
            .recv()
            .await;
    };
    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
