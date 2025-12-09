use lmdb_idx::Indexed;
use serde::{Deserialize, Serialize};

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

    bio: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // UserDatabase is derived
    let db = UserDatabase::new("users.mdb")?;

    db.insert(User {
        id: 1,
        username: "alice".to_string(),
        email: "alice@example.com".to_string(),
        age: 25,
        bio: "Software engineer".to_string(),
    })?;

    db.insert(User {
        id: 2,
        username: "alice2".to_string(),
        email: "alice2@example.com".to_string(),
        age: 25,
        bio: "Software engineer".to_string(),
    })?;

    if let Some(user) = db.get(&1)? {
        println!("Found by ID: {:?}", user);
    }

    if let Some(user) = db.find_by_username(&"alice".to_string())? {
        println!("Found by username: {:?}", user);
    }

    let users = db.find_all_by_age(&25)?;
    println!("{} Users age == 25", users.len());
    for user in users {
        println!("\t{:?}", user);
    }

    db.update(User {
        id: 1,
        username: "alice_new".to_string(),
        email: "alice@newdomain.com".to_string(),
        age: 26,
        bio: "Senior engineer".to_string(),
    })?;

    let users = db.find_all_by_age(&25)?;
    println!("{} Users age == 25", users.len());
    for user in users {
        println!("\t{:?}", user);
    }

    db.delete(&2)?;

    // none here
    let users = db.find_all_by_age(&25)?;
    println!("{} Users age == 25", users.len());
    for user in users {
        println!("\t{:?}", user);
    }

    Ok(())
}
