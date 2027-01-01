//! Everything the app keeps, in one `db` file: accounts, live sessions and
//! notes. This is the only module that talks to the database. It does so
//! through `orm`, which writes the SQL and keeps every value out of it.
//!
//! Each note belongs to one account. Every read and write of a note names its
//! owner in the `filter`, so a note that is not yours is the same as a note
//! that is not there.
//!
//! No method here panics: a database that fails gives `Failure`, and the
//! caller answers 500.

use db::store::Database;
use orm::{Count, Find, QueryDsl};
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

/// The database said no, or the file could not be written. The reason is
/// not passed on: a client has no use for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Failure;

impl From<orm::Error> for Failure {
    fn from(_: orm::Error) -> Failure {
        Failure
    }
}

/// One note, as its owner sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub id: i64,
    pub text: String,
}

/// What `add_user` did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Added {
    /// The new account's id.
    Id(i64),
    /// An account has this name already.
    Taken,
    /// There are `MAX_USERS` accounts.
    Full,
}

orm::table! {
    struct User in users {
        key id: i64,
        name: String,
        hash: String,
    }
}

orm::table! {
    struct Session in sessions {
        key sid: String,
        user_id: i64,
        expires: i64,
    }
}

orm::table! {
    struct StoredNote in notes {
        key id: i64,
        owner_id: i64,
        body: String,
    }
}

impl From<StoredNote> for Note {
    fn from(note: StoredNote) -> Note {
        Note { id: note.id, text: note.body }
    }
}

/// The open database. One lock covers it, so two requests never run SQL at
/// once.
pub struct Store {
    db: Mutex<Database>,
    max_users: usize,
    max_notes: usize,
}

impl Store {
    /// Opens the file (or starts a new one) and makes the tables.
    pub fn open(path: &Path, max_users: usize, max_notes: usize) -> Result<Store, String> {
        let mut db = Database::open(path)?;
        for table in [orm::create_table(users::table), orm::create_table(sessions::table), orm::create_table(notes::table)] {
            table.execute(&mut db).map_err(|error| error.to_string())?;
        }
        Ok(Store { db: Mutex::new(db), max_users, max_notes })
    }

    fn lock(&self) -> MutexGuard<'_, Database> {
        // A thread that panicked while it held the lock leaves a database
        // whose statements and transactions are all or nothing, so it is
        // safe to go on.
        self.db.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// The account called `name`: its id and password hash.
    pub fn user_by_name(&self, name: &str) -> Result<Option<(i64, String)>, Failure> {
        let user = users::table.filter(users::name.eq(name)).first(&mut *self.lock())?;
        Ok(user.map(|user| (user.id, user.hash)))
    }

    /// The name of account `id`.
    pub fn user_name(&self, id: i64) -> Result<Option<String>, Failure> {
        let user = users::table.find(id).first(&mut *self.lock())?;
        Ok(user.map(|user| user.name))
    }

    /// Makes an account, unless the name is taken or there are too many.
    pub fn add_user(&self, name: &str, hash: &str) -> Result<Added, Failure> {
        orm::transaction(&mut *self.lock(), |db| {
            if users::table.filter(users::name.eq(name)).first(db)?.is_some() {
                return Ok(Added::Taken);
            }
            if users::table.count(db)? >= self.max_users as u64 {
                return Ok(Added::Full);
            }
            let last = users::table.order(users::id.desc()).first(db)?;
            let user = User { id: id_after(last.map(|user| user.id))?, name: name.to_string(), hash: hash.to_string() };
            orm::insert_into(users::table).values(&user).execute(db)?;
            Ok(Added::Id(user.id))
        })
        .map_err(Failure::from)
    }

    /// Records a session that ends at `expires` (seconds).
    pub fn add_session(&self, sid: &str, user: i64, expires: u64) -> Result<(), Failure> {
        let expires = i64::try_from(expires).map_err(|_| Failure)?;
        let session = Session { sid: sid.to_string(), user_id: user, expires };
        orm::insert_into(sessions::table).values(&session).execute(&mut *self.lock())?;
        Ok(())
    }

    /// The account that session `sid` belongs to, if it has not ended.
    pub fn session_user(&self, sid: &str, now: u64) -> Result<Option<i64>, Failure> {
        let now = i64::try_from(now).map_err(|_| Failure)?;
        let session = sessions::table.find(sid).filter(sessions::expires.gt(now)).first(&mut *self.lock())?;
        Ok(session.map(|session| session.user_id))
    }

    /// Forgets session `sid`, so that its cookie is worth nothing even
    /// before it expires.
    pub fn end_session(&self, sid: &str) -> Result<(), Failure> {
        orm::delete(sessions::table.find(sid)).execute(&mut *self.lock())?;
        Ok(())
    }

    /// Forgets the sessions that ended before `now`.
    pub fn purge_sessions(&self, now: u64) -> Result<(), Failure> {
        let now = i64::try_from(now).map_err(|_| Failure)?;
        orm::delete(sessions::table.filter(sessions::expires.le(now))).execute(&mut *self.lock())?;
        Ok(())
    }

    /// The notes of `owner`, oldest first.
    pub fn notes(&self, owner: i64) -> Result<Vec<Note>, Failure> {
        let mine = notes::table.filter(notes::owner_id.eq(owner)).order(notes::id.asc()).load(&mut *self.lock())?;
        Ok(mine.into_iter().map(Note::from).collect())
    }

    /// Note `id`, if `owner` has it.
    pub fn note(&self, owner: i64, id: i64) -> Result<Option<Note>, Failure> {
        let note = notes::table.find(id).filter(notes::owner_id.eq(owner)).first(&mut *self.lock())?;
        Ok(note.map(Note::from))
    }

    /// Adds a note for `owner`. `None` when `owner` has `max_notes` already.
    pub fn add_note(&self, owner: i64, body: &str) -> Result<Option<Note>, Failure> {
        orm::transaction(&mut *self.lock(), |db| {
            if notes::table.filter(notes::owner_id.eq(owner)).count(db)? >= self.max_notes as u64 {
                return Ok(None);
            }
            let last = notes::table.order(notes::id.desc()).first(db)?;
            let note = StoredNote { id: id_after(last.map(|note| note.id))?, owner_id: owner, body: body.to_string() };
            orm::insert_into(notes::table).values(&note).execute(db)?;
            Ok(Some(Note::from(note)))
        })
        .map_err(Failure::from)
    }

    /// Changes the text of note `id` of `owner`. False when `owner` has no such note.
    pub fn edit_note(&self, owner: i64, id: i64, body: &str) -> Result<bool, Failure> {
        let note = notes::table.find(id).filter(notes::owner_id.eq(owner));
        Ok(orm::update(note).set(notes::body.eq(body)).execute(&mut *self.lock())? > 0)
    }

    /// Deletes note `id` of `owner`. False when `owner` has no such note.
    pub fn delete_note(&self, owner: i64, id: i64) -> Result<bool, Failure> {
        let note = notes::table.find(id).filter(notes::owner_id.eq(owner));
        Ok(orm::delete(note).execute(&mut *self.lock())? > 0)
    }
}

/// One more than `last`, the largest id so far, or 1 for an empty table.
fn id_after(last: Option<i64>) -> Result<i64, orm::Error> {
    last.unwrap_or(0).checked_add(1).ok_or_else(|| orm::Error::Database("there is no id left".into()))
}
