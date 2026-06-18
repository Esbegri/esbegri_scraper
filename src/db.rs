use rusqlite::{Connection, Result};

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new(db_path: &str) -> Result<Self> {
        let conn = Connection::open(db_path)?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS products (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                price TEXT NOT NULL,
                source_url TEXT NOT NULL UNIQUE
            )",
            [],
        )?;
        Ok(Database { conn })
    }

    pub fn insert_product(&mut self, title: &str, price: &str, url: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO products (title, price, source_url) 
             VALUES (?1, ?2, ?3)
             ON CONFLICT(source_url) DO NOTHING",
            [title, price, url],
        )?;
        Ok(())
    }
}