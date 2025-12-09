pub use lmdb_idx_derive::Indexed;

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};
    use lmdb_idx_derive::Indexed;

    #[derive(Debug, Clone, Serialize, Deserialize, Indexed)]
    struct User {
        #[primary_key]
        id: u32,

        #[index(name = "username_idx")]
        username: String,

        #[index]
        email: String,

        #[index]
        age: u32,
    }

    #[test]
    fn test_indexed_database() -> Result<(), Box<dyn std::error::Error>> {
        let temp_dir = tempfile::tempdir()?;
        let db_path = temp_dir.path().join("test.mdb");
        let db = UserDatabase::new(db_path.to_str().unwrap())?;

        db.insert(User {
            id: 1,
            username: "alice".to_string(),
            email: "alice@example.com".to_string(),
            age: 25,
        })?;

        db.insert(User {
            id: 2,
            username: "bob".to_string(),
            email: "bob@example.com".to_string(),
            age: 30,
        })?;

        db.insert(User {
            id: 3,
            username: "charlie".to_string(),
            email: "charlie@example.com".to_string(),
            age: 25,
        })?;

        let user = db.get(&1)?.unwrap();
        assert_eq!(user.username, "alice");

        let user = db.find_by_username(&"bob".to_string())?.unwrap();
        assert_eq!(user.id, 2);

        let user = db.find_by_email(&"alice@example.com".to_string())?.unwrap();
        assert_eq!(user.id, 1);

        let users = db.find_all_by_age(&25)?;
        assert_eq!(users.len(), 2);

        db.update(User {
            id: 1,
            username: "alice_updated".to_string(),
            email: "alice_new@example.com".to_string(),
            age: 26,
        })?;

        let user = db.get(&1)?.unwrap();
        assert_eq!(user.username, "alice_updated");
        assert_eq!(user.age, 26);

        assert!(db.find_by_username(&"alice".to_string())?.is_none());

        let user = db.find_by_username(&"alice_updated".to_string())?.unwrap();
        assert_eq!(user.id, 1);

        db.delete(&2)?;
        assert!(db.get(&2)?.is_none());
        assert!(db.find_by_username(&"bob".to_string())?.is_none());

        Ok(())
    }
}
