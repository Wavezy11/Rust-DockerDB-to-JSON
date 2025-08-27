use actix_web::{web, App, HttpServer, Responder, HttpResponse};
use deadpool_postgres::{Manager, Pool};
use tokio_postgres::NoTls;
use serde::Serialize;

// struct om hem over te zetten naa json
#[derive(Serialize)]
//user aanmaken
struct User {
    id: i32,
    first_name: String,
    last_name: String,
}

//haal hem op 
async fn get_users(db_pool: web::Data<Pool>) -> impl Responder {
    // Haal een client uit de pool
    let client = db_pool.get().await.unwrap();

    // Voer query uit
    let rows = client
        .query("SELECT id, first_name, last_name FROM users LIMIT 10", &[])
        .await
        .unwrap();

    // Map query naar User struct
    let users: Vec<User> = rows.iter()
        .map(|row| User {
            id: row.get("id"),
            first_name: row.get("first_name"),
            last_name: row.get("last_name"),
        })
        .collect();

    // Return als JSON
    HttpResponse::Ok().json(users)
}

// Start de server
#[tokio::main]
async fn main() -> std::io::Result<()> {
    // PostgreSQL configuratie
    let config = "host=localhost port=5432 user=user password=password dbname=mydb";

    let mgr = Manager::new(config.parse().unwrap(), NoTls);
    let pool = Pool::builder(mgr)
        .max_size(16)
        .build()
        .unwrap();

    // Start Actix-web server
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .route("/users", web::get().to(get_users))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
