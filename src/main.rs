use actix_web::{delete, get, post, put, web, App, HttpResponse, HttpServer, Responder};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

const DB_PATH: &str = "x.db";

fn open_db() -> rusqlite::Result<Connection> {
    let conn = Connection::open(DB_PATH)?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    Ok(conn)
}

#[derive(Serialize)]
struct Author {
    id: i64,
    name: String,
    contry: Option<String>,
    birth_year: Option<i64>,
    created_at: Option<String>,
}

#[derive(Deserialize)]
struct NewAuthor {
    name: String,
    contry: Option<String>,
    birth_year: Option<i64>,
}

#[derive(Deserialize)]
struct UpdateAuthor {
    name: Option<String>,
    contry: Option<String>,
    birth_year: Option<i64>,
}

#[get("/")]
async fn health() -> impl Responder {
    "API Library is running"
}

#[get("/authors")]
async fn get_authors() -> impl Responder {
    let conn = match open_db() {
        Ok(c) => c,
        Err(e) => return HttpResponse::InternalServerError().body(format!("DB error: {e}")),
    };

    let mut stmt = match conn.prepare(
        "SELECT id, name, contry, birth_year, created_at FROM authors ORDER BY id",
    ) {
        Ok(s) => s,
        Err(e) => return HttpResponse::InternalServerError().body(format!("SQL error: {e}")),
    };

    let rows = stmt.query_map([], |row| {
        Ok(Author {
            id: row.get(0)?,
            name: row.get(1)?,
            contry: row.get(2)?,
            birth_year: row.get(3)?,
            created_at: row.get(4)?,
        })
    });

    let authors: Vec<Author> = match rows {
        Ok(iter) => iter.filter_map(Result::ok).collect(),
        Err(e) => return HttpResponse::InternalServerError().body(format!("Query error: {e}")),
    };

    HttpResponse::Ok().json(authors)
}

#[post("/authors")]
async fn create_author(body: web::Json<NewAuthor>) -> impl Responder {
    let conn = match open_db() {
        Ok(c) => c,
        Err(e) => return HttpResponse::InternalServerError().body(format!("DB error: {e}")),
    };

    let res = conn.execute(
        "INSERT INTO authors (name, contry, birth_year) VALUES (?1, ?2, ?3)",
        params![body.name, body.contry, body.birth_year],
    );

    match res {
        Ok(_) => {
            let id = conn.last_insert_rowid();
            HttpResponse::Ok().json(serde_json::json!({ "id": id }))
        }
        Err(e) => HttpResponse::BadRequest().body(format!("Insert error: {e}")),
    }
}

#[put("/authors/{id}")]
async fn update_author(path: web::Path<i64>, body: web::Json<UpdateAuthor>) -> impl Responder {
    let id = path.into_inner();

    let conn = match open_db() {
        Ok(c) => c,
        Err(e) => return HttpResponse::InternalServerError().body(format!("DB error: {e}")),
    };

    // On met à jour seulement ce qui est fourni (sinon on garde l'ancien)
    let res = conn.execute(
        r#"
        UPDATE authors
        SET
          name = COALESCE(?1, name),
          contry = COALESCE(?2, contry),
          birth_year = COALESCE(?3, birth_year)
        WHERE id = ?4
        "#,
        params![body.name, body.contry, body.birth_year, id],
    );

    match res {
        Ok(0) => HttpResponse::NotFound().body("Author not found"),
        Ok(_) => HttpResponse::Ok().body("Updated"),
        Err(e) => HttpResponse::BadRequest().body(format!("Update error: {e}")),
    }
}

#[delete("/authors/{id}")]
async fn delete_author(path: web::Path<i64>) -> impl Responder {
    let id = path.into_inner();

    let conn = match open_db() {
        Ok(c) => c,
        Err(e) => return HttpResponse::InternalServerError().body(format!("DB error: {e}")),
    };

    let res = conn.execute("DELETE FROM authors WHERE id = ?1", params![id]);

    match res {
        Ok(0) => HttpResponse::NotFound().body("Author not found"),
        Ok(_) => HttpResponse::Ok().body("Deleted"),
        Err(e) => HttpResponse::BadRequest().body(format!("Delete error: {e}")),
    }
}
#[derive(Serialize)]
struct Book {
    id: i64,
    title: String,
    author_id: i64,
    published_year: Option<i64>,
    available: Option<i64>,
}

#[derive(Deserialize)]
struct NewBook {
    title: String,
    author_id: i64,
    published_year: Option<i64>,
    available: Option<i64>,
}

#[derive(Deserialize)]
struct UpdateBook {
    title: Option<String>,
    author_id: Option<i64>,
    published_year: Option<i64>,
    available: Option<i64>,
}

#[get("/books")]
async fn get_books() -> impl Responder {
    let conn = match open_db() {
        Ok(c) => c,
        Err(e) => return HttpResponse::InternalServerError().body(format!("DB error: {e}")),
    };

    let mut stmt = match conn.prepare(
        "SELECT id, title, author_id, published_year, available FROM books ORDER BY id",
    ) {
        Ok(s) => s,
        Err(e) => return HttpResponse::InternalServerError().body(format!("SQL error: {e}")),
    };

    let rows = stmt.query_map([], |row| {
        Ok(Book {
            id: row.get(0)?,
            title: row.get(1)?,
            author_id: row.get(2)?,
            published_year: row.get(3)?,
            available: row.get(4)?,
        })
    });

    let books: Vec<Book> = match rows {
        Ok(iter) => iter.filter_map(Result::ok).collect(),
        Err(e) => return HttpResponse::InternalServerError().body(format!("Query error: {e}")),
    };

    HttpResponse::Ok().json(books)
}

#[post("/books")]
async fn create_book(body: web::Json<NewBook>) -> impl Responder {
    let conn = match open_db() {
        Ok(c) => c,
        Err(e) => return HttpResponse::InternalServerError().body(format!("DB error: {e}")),
    };

    let res = conn.execute(
        "INSERT INTO books (title, author_id, published_year, available) VALUES (?1, ?2, ?3, ?4)",
        params![body.title, body.author_id, body.published_year, body.available],
    );

    match res {
        Ok(_) => {
            let id = conn.last_insert_rowid();
            HttpResponse::Ok().json(serde_json::json!({ "id": id }))
        }
        Err(e) => HttpResponse::BadRequest().body(format!("Insert error: {e}")),
    }
}

#[put("/books/{id}")]
async fn update_book(path: web::Path<i64>, body: web::Json<UpdateBook>) -> impl Responder {
    let id = path.into_inner();

    let conn = match open_db() {
        Ok(c) => c,
        Err(e) => return HttpResponse::InternalServerError().body(format!("DB error: {e}")),
    };

    let res = conn.execute(
        r#"
        UPDATE books
        SET
          title = COALESCE(?1, title),
          author_id = COALESCE(?2, author_id),
          published_year = COALESCE(?3, published_year),
          available = COALESCE(?4, available)
        WHERE id = ?5
        "#,
        params![body.title, body.author_id, body.published_year, body.available, id],
    );

    match res {
        Ok(0) => HttpResponse::NotFound().body("Book not found"),
        Ok(_) => HttpResponse::Ok().body("Updated"),
        Err(e) => HttpResponse::BadRequest().body(format!("Update error: {e}")),
    }
}

#[delete("/books/{id}")]
async fn delete_book(path: web::Path<i64>) -> impl Responder {
    let id = path.into_inner();

    let conn = match open_db() {
        Ok(c) => c,
        Err(e) => return HttpResponse::InternalServerError().body(format!("DB error: {e}")),
    };

    let res = conn.execute("DELETE FROM books WHERE id = ?1", params![id]);

    match res {
        Ok(0) => HttpResponse::NotFound().body("Book not found"),
        Ok(_) => HttpResponse::Ok().body("Deleted"),
        Err(e) => HttpResponse::BadRequest().body(format!("Delete error: {e}")),
    }
}
#[derive(Serialize)]
struct Loan {
    id: i64,
    book_id: i64,
    user_name: String,
    loan_date: Option<String>,
    return_date: Option<String>,
    status: Option<String>,
}

#[derive(Deserialize)]
struct NewLoan {
    book_id: i64,
    user_name: String,
    loan_date: Option<String>,
    return_date: Option<String>,
    status: Option<String>,
}

#[derive(Deserialize)]
struct UpdateLoan {
    book_id: Option<i64>,
    user_name: Option<String>,
    loan_date: Option<String>,
    return_date: Option<String>,
    status: Option<String>,
}

#[get("/loans")]
async fn get_loans() -> impl Responder {
    let conn = match open_db() {
        Ok(c) => c,
        Err(e) => return HttpResponse::InternalServerError().body(format!("DB error: {e}")),
    };

    let mut stmt = match conn.prepare(
        "SELECT id, book_id, user_name, loan_date, return_date, status FROM loans ORDER BY id",
    ) {
        Ok(s) => s,
        Err(e) => return HttpResponse::InternalServerError().body(format!("SQL error: {e}")),
    };

    let rows = stmt.query_map([], |row| {
        Ok(Loan {
            id: row.get(0)?,
            book_id: row.get(1)?,
            user_name: row.get(2)?,
            loan_date: row.get(3)?,
            return_date: row.get(4)?,
            status: row.get(5)?,
        })
    });

    let loans: Vec<Loan> = match rows {
        Ok(iter) => iter.filter_map(Result::ok).collect(),
        Err(e) => return HttpResponse::InternalServerError().body(format!("Query error: {e}")),
    };

    HttpResponse::Ok().json(loans)
}

#[post("/loans")]
async fn create_loan(body: web::Json<NewLoan>) -> impl Responder {
    let conn = match open_db() {
        Ok(c) => c,
        Err(e) => return HttpResponse::InternalServerError().body(format!("DB error: {e}")),
    };

    let res = conn.execute(
        "INSERT INTO loans (book_id, user_name, loan_date, return_date, status) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![body.book_id, body.user_name, body.loan_date, body.return_date, body.status],
    );

    match res {
        Ok(_) => {
            let id = conn.last_insert_rowid();
            HttpResponse::Ok().json(serde_json::json!({ "id": id }))
        }
        Err(e) => HttpResponse::BadRequest().body(format!("Insert error: {e}")),
    }
}

#[put("/loans/{id}")]
async fn update_loan(path: web::Path<i64>, body: web::Json<UpdateLoan>) -> impl Responder {
    let id = path.into_inner();

    let conn = match open_db() {
        Ok(c) => c,
        Err(e) => return HttpResponse::InternalServerError().body(format!("DB error: {e}")),
    };

    let res = conn.execute(
        r#"
        UPDATE loans
        SET
          book_id = COALESCE(?1, book_id),
          user_name = COALESCE(?2, user_name),
          loan_date = COALESCE(?3, loan_date),
          return_date = COALESCE(?4, return_date),
          status = COALESCE(?5, status)
        WHERE id = ?6
        "#,
        params![body.book_id, body.user_name, body.loan_date, body.return_date, body.status, id],
    );

    match res {
        Ok(0) => HttpResponse::NotFound().body("Loan not found"),
        Ok(_) => HttpResponse::Ok().body("Updated"),
        Err(e) => HttpResponse::BadRequest().body(format!("Update error: {e}")),
    }
}

#[delete("/loans/{id}")]
async fn delete_loan(path: web::Path<i64>) -> impl Responder {
    let id = path.into_inner();

    let conn = match open_db() {
        Ok(c) => c,
        Err(e) => return HttpResponse::InternalServerError().body(format!("DB error: {e}")),
    };

    let res = conn.execute("DELETE FROM loans WHERE id = ?1", params![id]);

    match res {
        Ok(0) => HttpResponse::NotFound().body("Loan not found"),
        Ok(_) => HttpResponse::Ok().body("Deleted"),
        Err(e) => HttpResponse::BadRequest().body(format!("Delete error: {e}")),
    }
}
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .service(health)

            .service(get_authors)
            .service(create_author)
            .service(update_author)
            .service(delete_author)

            .service(get_books)
            .service(create_book)
            .service(update_book)
            .service(delete_book)

            .service(get_loans)
            .service(create_loan)
            .service(update_loan)
            .service(delete_loan)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}