use diesel::{Queryable, Insertable, Selectable};
use shared::user::User;
use crate::db::schema::user;

#[derive(Queryable, Selectable)]
#[diesel(table_name = user)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct UserRow {
    pub id: i32,
    pub uuid: String,
    pub name: String,
}

impl Into<User> for UserRow {
    fn into(self) -> User {
        User {
            id: self.uuid,
            name: self.name,
        }
    }
}


// warum gibts dieses struct und warum wird nicht das aus /shared verwendet?
#[derive(Insertable)]
#[diesel(table_name = user)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct NewUser {
    pub uuid: String,
    pub name: String,
}