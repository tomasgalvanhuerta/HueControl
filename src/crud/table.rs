use super::auth_token::AuthToken;
use crate::crud::table_wrapper_error::TableWrapperError;
use rusqlite::{Connection, Result};

pub struct TableWrapper {
    connection: Connection,
}

impl TableWrapper {
    pub fn new(connection: Connection) -> Self {
        Self { connection }
    }

    /// Creates the table if it is missing. Safe to call every time the app starts.
    pub fn open_or_create_table(&self) -> Result<(), TableWrapperError> {
        self.connection
            .execute(
                "CREATE TABLE IF NOT EXISTS auth_Token (
                token   TEXT NOT NULL,
                id      TEXT NOT NULL
            )",
                [],
            )
            .map_err(|_| TableWrapperError::CouldNotCreateTable)?;
        Ok(())
    }

    pub fn read_table(&self) -> Result<Vec<AuthToken>> {
        let mut stmt = self
            .connection
            .prepare("SELECT token, id FROM auth_Token")?;
        let rows = stmt.query_map([], |row| {
            Ok(AuthToken {
                clientkey: row.get(0)?,
                username: row.get(1)?,
            })
        })?;
        rows.collect()
    }

    // Only one should be written at a time
    pub fn write_table(&self, auth_token: &AuthToken) -> Result<()> {
        self.connection.execute(
            "INSERT INTO auth_Token (token, id) VALUES (?1, ?2)",
            [&auth_token.clientkey, &auth_token.username],
        )?;
        Ok(())
    }

    pub fn remove_auth_token(&self, auth_token: &AuthToken) -> Result<()> {
        self.connection.execute(
            "DELETE FROM auth_Token WHERE token = ?1 AND id = ?2",
            [&auth_token.clientkey, &auth_token.username],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A table in a temporary in-memory database, so tests never touch huedb.db3.
    fn test_table() -> TableWrapper {
        let table = TableWrapper::new(Connection::open_in_memory().unwrap());
        table.open_or_create_table().unwrap();
        table
    }

    #[test]
    fn writes_and_reads_back_a_token() {
        let table = test_table();
        table
            .write_table(&AuthToken::new("key".to_string(), "user".to_string()))
            .unwrap();

        let tokens = table.read_table().unwrap();

        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].clientkey, "key");
        assert_eq!(tokens[0].username, "user");
    }

    #[test]
    fn removes_only_the_matching_token() {
        let table = test_table();
        let first = AuthToken::new("key1".to_string(), "user1".to_string());
        let second = AuthToken::new("key2".to_string(), "user2".to_string());
        table.write_table(&first).unwrap();
        table.write_table(&second).unwrap();

        table.remove_auth_token(&first).unwrap();

        let tokens = table.read_table().unwrap();
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].username, "user2");
    }

    #[test]
    fn creating_the_table_twice_is_fine() {
        let table = test_table();
        assert!(table.open_or_create_table().is_ok());
    }

    #[test]
    fn writing_without_a_table_returns_an_error() {
        let table = TableWrapper::new(Connection::open_in_memory().unwrap());
        let token = AuthToken::new("key".to_string(), "user".to_string());
        assert!(table.write_table(&token).is_err());
    }
}
