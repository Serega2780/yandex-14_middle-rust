use chrono::{DateTime, Utc};

struct Post {
    id: u64,
    title: String,
    content: String,
    author_id: u64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

struct CreatePost {
    title: String,
    content: String,
}

struct UpdatePost {
    title: String,
    content: String,
}

impl Post {
    pub fn new(title: String, content: String, author_id: u64) -> Self {
        let now = Utc::now();
        Self {
            id: 0,
            title,
            content,
            author_id,
            created_at: now.clone(),
            updated_at: now,
        }
    }
}

impl CreatePost {
    pub fn new(title: String, content: String) -> Self {
        Self { title, content }
    }
}

impl UpdatePost {
    pub fn new(title: String, content: String) -> Self {
        Self { title, content }
    }
}
