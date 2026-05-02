use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

// Estructura para representar una canción
#[derive(Serialize, Deserialize, Clone)]
struct Song {
    id: u32,
    title: String,
    artist: String,
    album: String,
    year: u32,
}

// Estado de la aplicación (almacenamiento en memoria)
struct AppState {
    songs: Mutex<Vec<Song>>,
}

// Handler para obtener todas las canciones
async fn get_songs(data: web::Data<AppState>) -> impl Responder {
    let songs = data.songs.lock().unwrap();
    HttpResponse::Ok().json(&*songs)
}

// Handler para obtener una canción por ID
async fn get_song_by_id(
    data: web::Data<AppState>,
    path: web::Path<u32>,
) -> impl Responder {
    let id = path.into_inner();
    let songs = data.songs.lock().unwrap();
    
    if let Some(song) = songs.iter().find(|s| s.id == id) {
        HttpResponse::Ok().json(song)
    } else {
        HttpResponse::NotFound().body(format!("Canción con id {} no encontrada", id))
    }
}

// Handler para crear una nueva canción
async fn create_song(
    data: web::Data<AppState>,
    new_song: web::Json<Song>,
) -> impl Responder {
    let mut songs = data.songs.lock().unwrap();
    songs.push(new_song.into_inner());
    HttpResponse::Created().json(songs.last().unwrap())
}

// Handler para actualizar una canción existente
async fn update_song(
    data: web::Data<AppState>,
    path: web::Path<u32>,
    updated_song: web::Json<Song>,
) -> impl Responder {
    let id = path.into_inner();
    let mut songs = data.songs.lock().unwrap();
    
    if let Some(song) = songs.iter_mut().find(|s| s.id == id) {
        *song = updated_song.into_inner();
        HttpResponse::Ok().json(song)
    } else {
        HttpResponse::NotFound().body(format!("Canción con id {} no encontrada", id))
    }
}

// Handler para eliminar una canción
async fn delete_song(
    data: web::Data<AppState>,
    path: web::Path<u32>,
) -> impl Responder {
    let id = path.into_inner();
    let mut songs = data.songs.lock().unwrap();
    
    if let Some(index) = songs.iter().position(|s| s.id == id) {
        songs.remove(index);
        HttpResponse::Ok().body(format!("Canción con id {} eliminada", id))
    } else {
        HttpResponse::NotFound().body(format!("Canción con id {} no encontrada", id))
    }
}

// Datos de ejemplo para inicializar
fn init_songs() -> Vec<Song> {
    vec![
        Song {
            id: 1,
            title: "Bohemian Rhapsody".to_string(),
            artist: "Queen".to_string(),
            album: "A Night at the Opera".to_string(),
            year: 1975,
        },
        Song {
            id: 2,
            title: "Imagine".to_string(),
            artist: "John Lennon".to_string(),
            album: "Imagine".to_string(),
            year: 1971,
        },
        Song {
            id: 3,
            title: "Blinding Lights".to_string(),
            artist: "The Weeknd".to_string(),
            album: "After Hours".to_string(),
            year: 2020,
        },
    ]
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Inicializar estado de la aplicación
    let app_state = web::Data::new(AppState {
        songs: Mutex::new(init_songs()),
    });

    println!("🎵 Servidor Music API iniciado en http://127.0.0.1:8080");
    println!("Endpoints disponibles:");
    println!("  GET    /songs");
    println!("  GET    /songs/{{id}}");
    println!("  POST   /songs");
    println!("  PUT    /songs/{{id}}");
    println!("  DELETE /songs/{{id}}");

    // Configurar y iniciar el servidor HTTP
    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .route("/songs", web::get().to(get_songs))
            .route("/songs/{id}", web::get().to(get_song_by_id))
            .route("/songs", web::post().to(create_song))
            .route("/songs/{id}", web::put().to(update_song))
            .route("/songs/{id}", web::delete().to(delete_song))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
