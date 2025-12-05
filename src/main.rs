#[macro_use]
extern crate rocket;

mod controllers;
mod services;
mod models;
mod common;
mod dto;
mod utils;
mod config;

use rocket::figment::Figment;
use rocket::fairing::AdHoc;

#[launch]
async fn rocket() -> _ {
    let figment = Figment::from(rocket::Config::default());
    let brodker = std::env::var("KAFKA_BROKERS").unwrap();
    let topic = std::env::var("KAFKA_TOPIC").unwrap();
    let group_id = std::env::var("KAFKA_GROUP_ID").unwrap();
    let redis_host = std::env::var("REDIS_HOST").unwrap();
    let redis_port = std::env::var("REDIS_PORT").unwrap();
    match config::redis::get_redis_connection(&redis_host, &redis_port).await {
        Ok(_) => {
            println!("Successfully connected to Redis");
        },
        Err(e) => {
            eprintln!("Error establishing Redis connection: {:?}", e);
        }
    }
    match config::kafka::produce_message(&brodker, &topic, "key", "payload").await {
        Ok(_) => {
            println!("Successfully produced message");
        },
        Err(e) => {
            eprintln!("Error producing message: {:?}", e);
        }
        
    }
    // let _ = config::kafka::consume_message(&brodker, &group_id, &topic).await;
    
    rocket::build()
        .configure(rocket::Config::figment().merge(("port", 9797)))
        .manage(figment)
        .mount("/api/user", controllers::user::routes())
        .mount("/api/auth", controllers::authen::routes())
        .attach(AdHoc::on_ignite("Startup Message", |rocket| {
            Box::pin(async move {
                println!("Rocket API is running!");
                rocket // Return the rocket instance
            })
        }))

}
