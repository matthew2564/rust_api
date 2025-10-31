use actix_web::{HttpResponse, web};
use serde_json::json;
use std::sync::LazyLock;
use uuid::Uuid;

use crate::models::Item;

fn get_static_data() -> Box<Vec<Item>> {
    static VALUE: LazyLock<Vec<Item>> = LazyLock::new(|| -> Vec<Item> {
        let v = vec![
            Item {
                id: Uuid::new_v4(),
                name: String::from("Item 1"),
                description: String::from("Description 1"),
            },
            Item {
                id: Uuid::new_v4(),
                name: String::from("Item 2"),
                description: String::from("Description 2"),
            },
        ];
        println!("This is the data {:?}", v);
        v
    });
    Box::new(VALUE.clone())
}

pub async fn create_item(item: web::Json<Item>) -> HttpResponse {
    HttpResponse::Ok().json(item.into_inner())
}

pub async fn get_items() -> HttpResponse {
    let items = get_static_data();

    HttpResponse::Ok().json(items)
}

pub async fn get_item(item_id: web::Path<Uuid>) -> HttpResponse {
    let item = get_static_data()
        .into_iter()
        .find(|x| x.id.to_string().eq(&item_id.to_string()));

    HttpResponse::Ok().json(item)
}

pub async fn update_item(item_id: web::Path<Uuid>, item: web::Json<Item>) -> HttpResponse {
    let mut updated_item = item.into_inner();
    updated_item.id = *item_id;
    HttpResponse::Ok().json(updated_item)
}

pub async fn delete_item(item_id: web::Path<Uuid>) -> HttpResponse {
    HttpResponse::Ok().json(json!({ "deleted": item_id.to_string() }))
}
