use diesel::dsl::insert_into;
use::uuid::Uuid;
use diesel::{RunQueryDsl, SelectableHelper};
use crate::db::error::DatabaseResult;
use crate::db::DB;
use crate::db::models::user::{NewUser, UserRow};

use crate::db::schema::user;

impl DB {
    pub async fn create_user(&self, name: String) -> DatabaseResult<UserRow> {
        let user = NewUser {
            uuid: Uuid::new_v4().to_string(),
            name,
        };

        let con = self.pool.get().await?;
        let user = con.interact(move |conn| {
            insert_into(user::table)
                .values(&user)
                .returning(UserRow::as_returning())
                .get_result(conn)
        }).await??;

        Ok(user)
    }
}