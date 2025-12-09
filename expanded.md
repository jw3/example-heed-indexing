Derived Indexed Db expanded
===

```rust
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
```

```rust
pub struct UserDatabase {
    env: heed::Env,
    main_db: heed::Database<heed::types::U32<byteorder::NativeEndian>, heed::types::SerdeBincode<User>>,
    username_idx: heed::Database<heed::types::SerdeBincode<(String,
                                                            u32)>, heed::types::Unit>,
    email_idx: heed::Database<heed::types::SerdeBincode<(String,
                                                         u32)>, heed::types::Unit>,
    age_idx: heed::Database<heed::types::SerdeBincode<(u32,
                                                       u32)>, heed::types::Unit>,
}
impl UserDatabase {
    pub fn new(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        std::fs::create_dir_all(path).ok();
        let env = unsafe { heed::EnvOpenOptions::new().map_size(100 * 1024 * 1024).max_dbs(4u32).open(path)? };
        let mut wtxn = env.write_txn()?;
        let main_db = env.create_database(&mut wtxn, Some("User"))?;
        let username_idx = env.create_database(&mut wtxn, Some("username_idx"))?;
        let email_idx = env.create_database(&mut wtxn, Some("email_index"))?;
        let age_idx = env.create_database(&mut wtxn, Some("age_index"))?;
        wtxn.commit()?;
        Ok(Self { env, main_db, username_idx, email_idx, age_idx })
    }
    pub fn insert(&self, entity: User) -> Result<(), Box<dyn std::error::Error>> {
        let mut wtxn = self.env.write_txn()?;
        self.main_db.put(&mut wtxn, &entity.id, &entity)?;
        self.username_idx.put(&mut wtxn, &(entity.username.clone(), entity.id.clone()), &())?;
        self.email_idx.put(&mut wtxn, &(entity.email.clone(), entity.id.clone()), &())?;
        self.age_idx.put(&mut wtxn, &(entity.age.clone(), entity.id.clone()), &())?;
        wtxn.commit()?;
        Ok(())
    }
    pub fn update(&self, entity: User) -> Result<(), Box<dyn std::error::Error>> {
        let mut wtxn = self.env.write_txn()?;
        if let Some(old_entity) = self.main_db.get(&wtxn, &entity.id)? {
            self.username_idx.delete(&mut wtxn, &(old_entity.username.clone(), old_entity.id.clone()))?;
            self.email_idx.delete(&mut wtxn, &(old_entity.email.clone(), old_entity.id.clone()))?;
            self.age_idx.delete(&mut wtxn, &(old_entity.age.clone(), old_entity.id.clone()))?;
        }
        self.main_db.put(&mut wtxn, &entity.id, &entity)?;
        self.username_idx.put(&mut wtxn, &(entity.username.clone(), entity.id.clone()), &())?;
        self.email_idx.put(&mut wtxn, &(entity.email.clone(), entity.id.clone()), &())?;
        self.age_idx.put(&mut wtxn, &(entity.age.clone(), entity.id.clone()), &())?;
        wtxn.commit()?;
        Ok(())
    }
    pub fn delete(&self, pk: &u32) -> Result<(), Box<dyn std::error::Error>> {
        let mut wtxn = self.env.write_txn()?;
        if let Some(old_entity) = self.main_db.get(&wtxn, pk)? {
            self.username_idx.delete(&mut wtxn, &(old_entity.username.clone(), old_entity.id.clone()))?;
            self.email_idx.delete(&mut wtxn, &(old_entity.email.clone(), old_entity.id.clone()))?;
            self.age_idx.delete(&mut wtxn, &(old_entity.age.clone(), old_entity.id.clone()))?;
            self.main_db.delete(&mut wtxn, pk)?;
        }
        wtxn.commit()?;
        Ok(())
    }
    pub fn get(&self, pk: &u32) -> Result<Option<User>, Box<dyn std::error::Error>> {
        let rtxn = self.env.read_txn()?;
        Ok(self.main_db.get(&rtxn, pk)?)
    }
    pub fn find_by_username(&self, value: &String) -> Result<Option<User>, Box<dyn std::error::Error>> {
        let rtxn = self.env.read_txn()?;
        for result in self.username_idx.iter(&rtxn)? {
            let ((idx_value, pk), _) = result?;
            if &idx_value == value { return Ok(self.main_db.get(&rtxn, &pk)?); }
        }
        Ok(None)
    }
    pub fn find_by_email(&self, value: &String) -> Result<Option<User>, Box<dyn std::error::Error>> {
        let rtxn = self.env.read_txn()?;
        for result in self.email_idx.iter(&rtxn)? {
            let ((idx_value, pk), _) = result?;
            if &idx_value == value { return Ok(self.main_db.get(&rtxn, &pk)?); }
        }
        Ok(None)
    }
    pub fn find_by_age(&self, value: &u32) -> Result<Option<User>, Box<dyn std::error::Error>> {
        let rtxn = self.env.read_txn()?;
        for result in self.age_idx.iter(&rtxn)? {
            let ((idx_value, pk), _) = result?;
            if &idx_value == value { return Ok(self.main_db.get(&rtxn, &pk)?); }
        }
        Ok(None)
    }
    pub fn find_all_by_username(&self, value: &String) -> Result<Vec<User>, Box<dyn std::error::Error>> {
        let rtxn = self.env.read_txn()?;
        let mut results = Vec::new();
        for result in self.username_idx.iter(&rtxn)? {
            let ((idx_value, pk), _) = result?;
            if &idx_value == value { if let Some(entity) = self.main_db.get(&rtxn, &pk)? { results.push(entity); } }
        }
        Ok(results)
    }
    pub fn find_all_by_email(&self, value: &String) -> Result<Vec<User>, Box<dyn std::error::Error>> {
        let rtxn = self.env.read_txn()?;
        let mut results = Vec::new();
        for result in self.email_idx.iter(&rtxn)? {
            let ((idx_value, pk), _) = result?;
            if &idx_value == value { if let Some(entity) = self.main_db.get(&rtxn, &pk)? { results.push(entity); } }
        }
        Ok(results)
    }
    pub fn find_all_by_age(&self, value: &u32) -> Result<Vec<User>, Box<dyn std::error::Error>> {
        let rtxn = self.env.read_txn()?;
        let mut results = Vec::new();
        for result in self.age_idx.iter(&rtxn)? {
            let ((idx_value, pk), _) = result?;
            if &idx_value == value { if let Some(entity) = self.main_db.get(&rtxn, &pk)? { results.push(entity); } }
        }
        Ok(results)
    }
}
```
