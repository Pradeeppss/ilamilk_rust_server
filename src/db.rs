use sqlx::{ Pool, Sqlite, sqlite};


pub async fn sqlite_db() -> Result<Pool<Sqlite>, sqlx::Error> {
    let opt = sqlite::SqliteConnectOptions::new().filename("test.db").create_if_missing(true);

    let connection = sqlite::SqlitePool::connect_with(opt).await?;

    create_tables(&connection).await?;

    Ok(connection)
}

async fn create_tables(connection: &Pool<Sqlite>) -> Result<(), sqlx::Error> {
    sqlx::query("
        CREATE TABLE IF NOT EXISTS  consumers (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            house_name TEXT NOT NULL,
            identification TEXT,
            added_date TEXT NOT NULL,
            amount_unit INTEGER,
            discount_per_unit INTEGER,
            discount_per_day INTEGER,
            status TEXT,
            balance INTEGER
        )"
    ).execute(connection).await?;

    Ok(())
}