//! The tests of the `migrate` module: the list checks and the hash on their
//! own, then the whole flow over loopback sockets against a scripted fake
//! server, which also plays the servers that misbehave.

// stack/controls.py's run() collects failure lines only for test paths that
// end in `tests::name` (the regex in run()). Every test of this file lives in
// the nested `mod tests` below so that a failing one is reported there; the
// first test inside it checks that arrangement.

#[cfg(test)]
mod tests {
    use crate::migrate::{migrate, Migration, LOCK_KEY, sql_hash};
    use crate::{Config, Connection, Error, Options};
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::thread::JoinHandle;
    use std::time::Duration;

    // ---- message framing, as in the crate's tests ----

    fn frame(ty: u8, body: &[u8]) -> Vec<u8> {
        let mut out = vec![ty];
        out.extend_from_slice(&((body.len() + 4) as i32).to_be_bytes());
        out.extend_from_slice(body);
        out
    }

    fn cstr(text: &str) -> Vec<u8> {
        let mut v = text.as_bytes().to_vec();
        v.push(0);
        v
    }

    fn row_description(columns: &[(&str, u32)]) -> Vec<u8> {
        let mut body = (columns.len() as i16).to_be_bytes().to_vec();
        for (name, oid) in columns {
            body.extend(cstr(name));
            body.extend_from_slice(&0i32.to_be_bytes());
            body.extend_from_slice(&0i16.to_be_bytes());
            body.extend_from_slice(&oid.to_be_bytes());
            body.extend_from_slice(&4i16.to_be_bytes());
            body.extend_from_slice(&(-1i32).to_be_bytes());
            body.extend_from_slice(&0i16.to_be_bytes());
        }
        frame(b'T', &body)
    }

    fn data_row(values: &[Option<&[u8]>]) -> Vec<u8> {
        let mut body = (values.len() as i16).to_be_bytes().to_vec();
        for v in values {
            match v {
                None => body.extend_from_slice(&(-1i32).to_be_bytes()),
                Some(b) => {
                    body.extend_from_slice(&(b.len() as i32).to_be_bytes());
                    body.extend_from_slice(b);
                }
            }
        }
        frame(b'D', &body)
    }

    fn ready(status: u8) -> Vec<u8> {
        frame(b'Z', &[status])
    }

    fn err_frame(code: &str, message: &str) -> Vec<u8> {
        let mut body = Vec::new();
        for (code, value) in [(b'S', "ERROR"), (b'V', "ERROR"), (b'C', code), (b'M', message)] {
            body.push(code);
            body.extend(cstr(value));
        }
        body.push(0);
        frame(b'E', &body)
    }

    fn auth(code: i32, extra: &[u8]) -> Vec<u8> {
        let mut body = code.to_be_bytes().to_vec();
        body.extend_from_slice(extra);
        frame(b'R', &body)
    }

    // ---- the fake server ----

    /// The server side of one connection, run by a script on its own thread.
    struct Peer {
        stream: TcpStream,
    }

    impl Peer {
        fn read_exact(&mut self, n: usize) -> Vec<u8> {
            let mut buf = vec![0; n];
            self.stream.read_exact(&mut buf).expect("the client sent less than the script expects");
            buf
        }

        /// The start-up message: its body after the length.
        fn startup(&mut self) -> Vec<u8> {
            let len = self.read_exact(4);
            let len = i32::from_be_bytes([len[0], len[1], len[2], len[3]]) as usize;
            self.read_exact(len - 4)
        }

        fn msg(&mut self) -> (u8, Vec<u8>) {
            let head = self.read_exact(5);
            let len = i32::from_be_bytes([head[1], head[2], head[3], head[4]]) as usize;
            (head[0], self.read_exact(len - 4))
        }

        fn send(&mut self, bytes: &[u8]) {
            self.stream.write_all(bytes).unwrap();
        }

        /// Signs in without a password: `AuthenticationOk` at once.
        fn trust_login(&mut self) -> Vec<u8> {
            let start = self.startup();
            self.send(&auth(0, &[]));
            let mut status = cstr("server_version");
            status.extend(cstr("17.2"));
            self.send(&frame(b'S', &status));
            let mut key = 99i32.to_be_bytes().to_vec();
            key.extend_from_slice(&[5, 6, 7, 8]);
            self.send(&frame(b'K', &key));
            self.send(&ready(b'I'));
            start
        }

        /// Reads one `Parse Bind Describe Execute Sync` and gives the SQL and the values.
        fn query(&mut self) -> (String, Vec<Option<Vec<u8>>>) {
            let frames: Vec<(u8, Vec<u8>)> = (0..5).map(|_| self.msg()).collect();
            let types: Vec<u8> = frames.iter().map(|f| f.0).collect();
            assert_eq!(types, b"PBDES", "the order of the client's messages");
            let parse = &frames[0].1;
            let sql_end = parse[1..].iter().position(|&b| b == 0).unwrap() + 1;
            let sql = String::from_utf8(parse[1..sql_end].to_vec()).unwrap();
            let bind = &frames[1].1;
            let mut at = 2; // two empty names
            at += 2; // no format codes
            let n = i16::from_be_bytes([bind[at], bind[at + 1]]) as usize;
            at += 2;
            let mut values = Vec::new();
            for _ in 0..n {
                let len = i32::from_be_bytes([bind[at], bind[at + 1], bind[at + 2], bind[at + 3]]);
                at += 4;
                if len < 0 {
                    values.push(None);
                } else {
                    values.push(Some(bind[at..at + len as usize].to_vec()));
                    at += len as usize;
                }
            }
            (sql, values)
        }

        /// The answer, from `ParseComplete` to `CommandComplete` and `ReadyForQuery`.
        fn answer(&mut self, columns: &[(&str, u32)], rows: &[Vec<Option<&[u8]>>], tag: &str, status: u8) {
            let mut out = frame(b'1', &[]);
            out.extend(frame(b'2', &[]));
            out.extend(if columns.is_empty() { frame(b'n', &[]) } else { row_description(columns) });
            for r in rows {
                out.extend(data_row(r));
            }
            out.extend(frame(b'C', &cstr(tag)));
            out.extend(ready(status));
            self.send(&out);
        }

        /// A statement that fails: `ParseComplete`, the error, `ReadyForQuery` with `status`.
        fn fail(&mut self, code: &str, message: &str, status: u8) {
            let mut out = frame(b'1', &[]);
            out.extend(err_frame(code, message));
            out.extend(ready(status));
            self.send(&out);
        }
    }

    struct Fake {
        port: u16,
        thread: JoinHandle<()>,
    }

    impl Fake {
        fn start(script: impl FnOnce(&mut Peer) + Send + 'static) -> Fake {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            let thread = std::thread::spawn(move || {
                let (stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
                script(&mut Peer { stream });
            });
            Fake { port, thread }
        }

        fn config(&self) -> Config {
            Config::new("127.0.0.1", self.port, "alice").password("pencil").database("shop")
        }

        /// Waits for the script, so that its assertions count.
        fn finish(self) {
            self.thread.join().expect("the script of the fake server failed");
        }
    }

    fn fixed_nonce(buf: &mut [u8]) -> std::io::Result<()> {
        buf.fill(7);
        Ok(())
    }

    fn options() -> Options {
        Options { nonce: fixed_nonce, connect_timeout: Duration::from_secs(5), timeout: Duration::from_secs(5), ..Options::default() }
    }

    fn connect(fake: &Fake) -> Connection {
        Connection::connect(&fake.config(), &options()).unwrap()
    }

    // controls.py reads the failure lines of this file

    #[test]
    fn the_tests_of_this_file_are_named_under_tests_so_controls_py_reads_them() {
        // A test of this file is named `<module path>::<test name>`, so this
        // module's path must end in `migrate_tests::tests`: if the tests ever
        // move out of the nested `mod tests`, this test fails.
        assert!(module_path!().ends_with("migrate_tests::tests"), "{}", module_path!());
    }

    // ---- the hash ----

    #[test]
    fn sql_hash_is_the_hex_of_sha256() {
        // SHA-256 of "abc", FIPS 180-4 example.
        assert_eq!(sql_hash("abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(sql_hash(""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }

    // ---- the list itself, before any I/O ----

    #[test]
    fn refuses_duplicate_versions_before_sending_anything() {
        let migrations = [
            Migration { version: 1, name: "a", sql: "SELECT 1" },
            Migration { version: 1, name: "b", sql: "SELECT 2" },
        ];
        let fake = Fake::start(move |p| {
            p.trust_login();
            assert_eq!(p.msg().0, b'X', "nothing but Terminate after the refusal");
        });
        let mut conn = connect(&fake);
        let result = migrate(&mut conn, &migrations);
        assert!(matches!(result, Err(Error::BadRequest(_))));
        drop(conn);
        fake.finish();
    }

    #[test]
    fn refuses_out_of_order_versions_before_sending_anything() {
        let migrations = [
            Migration { version: 2, name: "a", sql: "SELECT 1" },
            Migration { version: 1, name: "b", sql: "SELECT 2" },
        ];
        let fake = Fake::start(move |p| {
            p.trust_login();
            assert_eq!(p.msg().0, b'X');
        });
        let mut conn = connect(&fake);
        let result = migrate(&mut conn, &migrations);
        assert!(matches!(result, Err(Error::BadRequest(_))));
        drop(conn);
        fake.finish();
    }

    #[test]
    fn refuses_an_empty_name_or_sql_before_sending_anything() {
        for migrations in [
            [Migration { version: 1, name: "", sql: "SELECT 1" }],
            [Migration { version: 1, name: "a", sql: "" }],
        ] {
            let fake = Fake::start(move |p| {
                p.trust_login();
                assert_eq!(p.msg().0, b'X');
            });
            let mut conn = connect(&fake);
            let result = migrate(&mut conn, &migrations);
            assert!(matches!(result, Err(Error::BadRequest(_))));
            drop(conn);
            fake.finish();
        }
    }

    #[test]
    fn refuses_to_run_inside_a_transaction() {
        let migrations = [Migration { version: 1, name: "a", sql: "SELECT 1" }];
        let fake = Fake::start(move |p| {
            p.trust_login();
            assert_eq!(p.query().0, "BEGIN");
            p.answer(&[], &[], "BEGIN", b'T');
            assert_eq!(p.msg().0, b'X', "no migration query inside a transaction");
        });
        let mut conn = connect(&fake);
        conn.execute("BEGIN", &[]).unwrap();
        let result = migrate(&mut conn, &migrations);
        assert!(matches!(result, Err(Error::BadRequest(_))));
        drop(conn);
        fake.finish();
    }

    // ---- the whole flow against the fake server ----

    #[test]
    fn applies_missing_migrations_in_order() {
        let sql1 = "CREATE TABLE users (id BIGINT PRIMARY KEY, name TEXT)";
        let sql2 = "CREATE INDEX users_name ON users (name)";
        let migrations = [
            Migration { version: 1, name: "create_users", sql: sql1 },
            Migration { version: 2, name: "index_users_name", sql: sql2 },
        ];
        let fake = Fake::start(move |p| {
            p.trust_login();
            // The advisory lock.
            let (sql, values) = p.query();
            assert_eq!(sql, "SELECT pg_advisory_lock($1)");
            assert_eq!(values, vec![Some(LOCK_KEY.to_string().into_bytes())]);
            p.answer(&[("pg_advisory_lock", 25)], &[vec![Some(&b""[..])]], "SELECT 1", b'I');
            // The bookkeeping table.
            let (sql, values) = p.query();
            assert!(sql.starts_with("CREATE TABLE IF NOT EXISTS schema_migrations"), "{sql}");
            assert!(values.is_empty());
            p.answer(&[], &[], "CREATE TABLE", b'I');
            // What is already applied: nothing.
            let (sql, values) = p.query();
            assert_eq!(sql, "SELECT version, name, sql_sha256 FROM schema_migrations ORDER BY version");
            assert!(values.is_empty());
            p.answer(&[("version", 20), ("name", 25), ("sql_sha256", 25)], &[], "SELECT 0", b'I');
            // Migration 1, each statement in one transaction with its record.
            assert_eq!(p.query().0, "BEGIN");
            p.answer(&[], &[], "BEGIN", b'T');
            let (sql, values) = p.query();
            assert_eq!(sql, sql1);
            assert!(values.is_empty());
            p.answer(&[], &[], "CREATE TABLE", b'T');
            let (sql, values) = p.query();
            assert_eq!(sql, "INSERT INTO schema_migrations (version, name, sql_sha256) VALUES ($1, $2, $3)");
            assert_eq!(values, vec![
                Some(b"1".to_vec()),
                Some(b"create_users".to_vec()),
                Some(sql_hash(sql1).into_bytes()),
            ]);
            p.answer(&[], &[], "INSERT 0 1", b'T');
            assert_eq!(p.query().0, "COMMIT");
            p.answer(&[], &[], "COMMIT", b'I');
            // Migration 2.
            assert_eq!(p.query().0, "BEGIN");
            p.answer(&[], &[], "BEGIN", b'T');
            let (sql, values) = p.query();
            assert_eq!(sql, sql2);
            assert!(values.is_empty());
            p.answer(&[], &[], "CREATE INDEX", b'T');
            let (sql, values) = p.query();
            assert_eq!(sql, "INSERT INTO schema_migrations (version, name, sql_sha256) VALUES ($1, $2, $3)");
            assert_eq!(values, vec![
                Some(b"2".to_vec()),
                Some(b"index_users_name".to_vec()),
                Some(sql_hash(sql2).into_bytes()),
            ]);
            p.answer(&[], &[], "INSERT 0 1", b'T');
            assert_eq!(p.query().0, "COMMIT");
            p.answer(&[], &[], "COMMIT", b'I');
            // The advisory lock is released.
            let (sql, values) = p.query();
            assert_eq!(sql, "SELECT pg_advisory_unlock($1)");
            assert_eq!(values, vec![Some(LOCK_KEY.to_string().into_bytes())]);
            p.answer(&[("pg_advisory_unlock", 25)], &[vec![Some(&b"t"[..])]], "SELECT 1", b'I');
            assert_eq!(p.msg().0, b'X');
        });
        let mut conn = connect(&fake);
        let applied = migrate(&mut conn, &migrations).unwrap();
        assert_eq!(applied, vec![1, 2]);
        drop(conn);
        fake.finish();
    }

    #[test]
    fn skips_migrations_already_applied() {
        let sql1 = "CREATE TABLE users (id BIGINT PRIMARY KEY)";
        let sql2 = "CREATE TABLE posts (id BIGINT PRIMARY KEY)";
        let migrations = [
            Migration { version: 1, name: "create_users", sql: sql1 },
            Migration { version: 2, name: "create_posts", sql: sql2 },
        ];
        let fake = Fake::start(move |p| {
            p.trust_login();
            let (sql, values) = p.query();
            assert_eq!(sql, "SELECT pg_advisory_lock($1)");
            assert_eq!(values, vec![Some(LOCK_KEY.to_string().into_bytes())]);
            p.answer(&[("pg_advisory_lock", 25)], &[vec![Some(&b""[..])]], "SELECT 1", b'I');
            let (sql, _) = p.query();
            assert!(sql.starts_with("CREATE TABLE IF NOT EXISTS schema_migrations"));
            p.answer(&[], &[], "CREATE TABLE", b'I');
            // Both are already applied: nothing to run.
            let (sql, _) = p.query();
            assert_eq!(sql, "SELECT version, name, sql_sha256 FROM schema_migrations ORDER BY version");
            p.answer(
                &[("version", 20), ("name", 25), ("sql_sha256", 25)],
                &[
                    vec![Some(&b"1"[..]), Some(&b"create_users"[..]), Some(sql_hash(sql1).as_bytes())],
                    vec![Some(&b"2"[..]), Some(&b"create_posts"[..]), Some(sql_hash(sql2).as_bytes())],
                ],
                "SELECT 2",
                b'I',
            );
            // Nothing to apply: straight to the unlock.
            let (sql, values) = p.query();
            assert_eq!(sql, "SELECT pg_advisory_unlock($1)");
            assert_eq!(values, vec![Some(LOCK_KEY.to_string().into_bytes())]);
            p.answer(&[("pg_advisory_unlock", 25)], &[vec![Some(&b"t"[..])]], "SELECT 1", b'I');
            assert_eq!(p.msg().0, b'X');
        });
        let mut conn = connect(&fake);
        let applied = migrate(&mut conn, &migrations).unwrap();
        assert!(applied.is_empty(), "nothing was applied: {applied:?}");
        drop(conn);
        fake.finish();
    }

    #[test]
    fn applies_only_the_missing_ones() {
        let sql1 = "CREATE TABLE users (id BIGINT PRIMARY KEY)";
        let sql2 = "CREATE TABLE posts (id BIGINT PRIMARY KEY)";
        let migrations = [
            Migration { version: 1, name: "create_users", sql: sql1 },
            Migration { version: 2, name: "create_posts", sql: sql2 },
        ];
        let fake = Fake::start(move |p| {
            p.trust_login();
            let (sql, _) = p.query();
            assert_eq!(sql, "SELECT pg_advisory_lock($1)");
            p.answer(&[("pg_advisory_lock", 25)], &[vec![Some(&b""[..])]], "SELECT 1", b'I');
            let (sql, _) = p.query();
            assert!(sql.starts_with("CREATE TABLE IF NOT EXISTS schema_migrations"));
            p.answer(&[], &[], "CREATE TABLE", b'I');
            let (sql, _) = p.query();
            assert_eq!(sql, "SELECT version, name, sql_sha256 FROM schema_migrations ORDER BY version");
            // Only version 1 is applied.
            p.answer(
                &[("version", 20), ("name", 25), ("sql_sha256", 25)],
                &[vec![Some(&b"1"[..]), Some(&b"create_users"[..]), Some(sql_hash(sql1).as_bytes())]],
                "SELECT 1",
                b'I',
            );
            // Only migration 2 runs.
            assert_eq!(p.query().0, "BEGIN");
            p.answer(&[], &[], "BEGIN", b'T');
            let (sql, values) = p.query();
            assert_eq!(sql, sql2);
            assert!(values.is_empty());
            p.answer(&[], &[], "CREATE TABLE", b'T');
            let (sql, values) = p.query();
            assert_eq!(sql, "INSERT INTO schema_migrations (version, name, sql_sha256) VALUES ($1, $2, $3)");
            assert_eq!(values, vec![
                Some(b"2".to_vec()),
                Some(b"create_posts".to_vec()),
                Some(sql_hash(sql2).into_bytes()),
            ]);
            p.answer(&[], &[], "INSERT 0 1", b'T');
            assert_eq!(p.query().0, "COMMIT");
            p.answer(&[], &[], "COMMIT", b'I');
            let (sql, _) = p.query();
            assert_eq!(sql, "SELECT pg_advisory_unlock($1)");
            p.answer(&[("pg_advisory_unlock", 25)], &[vec![Some(&b"t"[..])]], "SELECT 1", b'I');
            assert_eq!(p.msg().0, b'X');
        });
        let mut conn = connect(&fake);
        let applied = migrate(&mut conn, &migrations).unwrap();
        assert_eq!(applied, vec![2]);
        drop(conn);
        fake.finish();
    }

    #[test]
    fn refuses_when_an_applied_migrations_sql_changed() {
        let sql1 = "CREATE TABLE users (id BIGINT PRIMARY KEY)";
        let changed = "CREATE TABLE users (id BIGINT PRIMARY KEY, name TEXT)";
        let migrations = [Migration { version: 1, name: "create_users", sql: sql1 }];
        let fake = Fake::start(move |p| {
            p.trust_login();
            let (sql, _) = p.query();
            assert_eq!(sql, "SELECT pg_advisory_lock($1)");
            p.answer(&[("pg_advisory_lock", 25)], &[vec![Some(&b""[..])]], "SELECT 1", b'I');
            let (sql, _) = p.query();
            assert!(sql.starts_with("CREATE TABLE IF NOT EXISTS schema_migrations"));
            p.answer(&[], &[], "CREATE TABLE", b'I');
            let (sql, _) = p.query();
            assert_eq!(sql, "SELECT version, name, sql_sha256 FROM schema_migrations ORDER BY version");
            // The stored hash is of the changed text, not the list's text.
            p.answer(
                &[("version", 20), ("name", 25), ("sql_sha256", 25)],
                &[vec![Some(&b"1"[..]), Some(&b"create_users"[..]), Some(sql_hash(changed).as_bytes())]],
                "SELECT 1",
                b'I',
            );
            // The lock is still released, then Terminate.
            let (sql, _) = p.query();
            assert_eq!(sql, "SELECT pg_advisory_unlock($1)");
            p.answer(&[("pg_advisory_unlock", 25)], &[vec![Some(&b"t"[..])]], "SELECT 1", b'I');
            assert_eq!(p.msg().0, b'X');
        });
        let mut conn = connect(&fake);
        let result = migrate(&mut conn, &migrations);
        assert!(matches!(result, Err(Error::BadRequest(_))), "{result:?}");
        drop(conn);
        fake.finish();
    }

    #[test]
    fn refuses_when_the_database_has_a_version_the_list_lacks() {
        let migrations = [Migration { version: 1, name: "a", sql: "SELECT 1" }];
        let fake = Fake::start(move |p| {
            p.trust_login();
            let (sql, _) = p.query();
            assert_eq!(sql, "SELECT pg_advisory_lock($1)");
            p.answer(&[("pg_advisory_lock", 25)], &[vec![Some(&b""[..])]], "SELECT 1", b'I');
            let (sql, _) = p.query();
            assert!(sql.starts_with("CREATE TABLE IF NOT EXISTS schema_migrations"));
            p.answer(&[], &[], "CREATE TABLE", b'I');
            let (sql, _) = p.query();
            assert_eq!(sql, "SELECT version, name, sql_sha256 FROM schema_migrations ORDER BY version");
            // Version 2 is in the database but not in the list.
            p.answer(
                &[("version", 20), ("name", 25), ("sql_sha256", 25)],
                &[vec![Some(&b"2"[..]), Some(&b"unknown"[..]), Some(sql_hash("SELECT 2").as_bytes())]],
                "SELECT 1",
                b'I',
            );
            let (sql, _) = p.query();
            assert_eq!(sql, "SELECT pg_advisory_unlock($1)");
            p.answer(&[("pg_advisory_unlock", 25)], &[vec![Some(&b"t"[..])]], "SELECT 1", b'I');
            assert_eq!(p.msg().0, b'X');
        });
        let mut conn = connect(&fake);
        let result = migrate(&mut conn, &migrations);
        assert!(matches!(result, Err(Error::BadRequest(_))), "{result:?}");
        drop(conn);
        fake.finish();
    }

    #[test]
    fn refuses_a_version_older_than_one_already_applied() {
        let migrations = [
            Migration { version: 1, name: "a", sql: "SELECT 1" },
            Migration { version: 2, name: "b", sql: "SELECT 2" },
        ];
        let fake = Fake::start(move |p| {
            p.trust_login();
            let (sql, _) = p.query();
            assert_eq!(sql, "SELECT pg_advisory_lock($1)");
            p.answer(&[("pg_advisory_lock", 25)], &[vec![Some(&b""[..])]], "SELECT 1", b'I');
            let (sql, _) = p.query();
            assert!(sql.starts_with("CREATE TABLE IF NOT EXISTS schema_migrations"));
            p.answer(&[], &[], "CREATE TABLE", b'I');
            let (sql, _) = p.query();
            assert_eq!(sql, "SELECT version, name, sql_sha256 FROM schema_migrations ORDER BY version");
            // Version 2 is applied and version 1 is not: nothing runs.
            p.answer(
                &[("version", 20), ("name", 25), ("sql_sha256", 25)],
                &[vec![Some(&b"2"[..]), Some(&b"b"[..]), Some(sql_hash("SELECT 2").as_bytes())]],
                "SELECT 1",
                b'I',
            );
            let (sql, _) = p.query();
            assert_eq!(sql, "SELECT pg_advisory_unlock($1)");
            p.answer(&[("pg_advisory_unlock", 25)], &[vec![Some(&b"t"[..])]], "SELECT 1", b'I');
            assert_eq!(p.msg().0, b'X');
        });
        let mut conn = connect(&fake);
        let result = migrate(&mut conn, &migrations);
        assert!(matches!(result, Err(Error::BadRequest(_))), "{result:?}");
        drop(conn);
        fake.finish();
    }

    #[test]
    fn releases_the_lock_when_a_migration_fails() {
        let sql1 = "CREATE TABLE users (id BIGINT PRIMARY KEY)";
        let migrations = [Migration { version: 1, name: "create_users", sql: sql1 }];
        let fake = Fake::start(move |p| {
            p.trust_login();
            let (sql, _) = p.query();
            assert_eq!(sql, "SELECT pg_advisory_lock($1)");
            p.answer(&[("pg_advisory_lock", 25)], &[vec![Some(&b""[..])]], "SELECT 1", b'I');
            let (sql, _) = p.query();
            assert!(sql.starts_with("CREATE TABLE IF NOT EXISTS schema_migrations"));
            p.answer(&[], &[], "CREATE TABLE", b'I');
            let (sql, _) = p.query();
            assert_eq!(sql, "SELECT version, name, sql_sha256 FROM schema_migrations ORDER BY version");
            p.answer(&[("version", 20), ("name", 25), ("sql_sha256", 25)], &[], "SELECT 0", b'I');
            // The migration fails: the transaction rolls back, the lock is released.
            assert_eq!(p.query().0, "BEGIN");
            p.answer(&[], &[], "BEGIN", b'T');
            let (sql, _) = p.query();
            assert_eq!(sql, sql1);
            p.fail("42P01", "relation already exists", b'E');
            assert_eq!(p.query().0, "ROLLBACK");
            p.answer(&[], &[], "ROLLBACK", b'I');
            let (sql, _) = p.query();
            assert_eq!(sql, "SELECT pg_advisory_unlock($1)");
            p.answer(&[("pg_advisory_unlock", 25)], &[vec![Some(&b"t"[..])]], "SELECT 1", b'I');
            assert_eq!(p.msg().0, b'X');
        });
        let mut conn = connect(&fake);
        let result = migrate(&mut conn, &migrations);
        assert!(matches!(result, Err(Error::Server(_))), "{result:?}");
        drop(conn);
        fake.finish();
    }

    #[test]
    fn an_empty_list_creates_the_table_and_applies_nothing() {
        let fake = Fake::start(move |p| {
            p.trust_login();
            let (sql, _) = p.query();
            assert_eq!(sql, "SELECT pg_advisory_lock($1)");
            p.answer(&[("pg_advisory_lock", 25)], &[vec![Some(&b""[..])]], "SELECT 1", b'I');
            let (sql, _) = p.query();
            assert!(sql.starts_with("CREATE TABLE IF NOT EXISTS schema_migrations"));
            p.answer(&[], &[], "CREATE TABLE", b'I');
            let (sql, _) = p.query();
            assert_eq!(sql, "SELECT version, name, sql_sha256 FROM schema_migrations ORDER BY version");
            p.answer(&[("version", 20), ("name", 25), ("sql_sha256", 25)], &[], "SELECT 0", b'I');
            let (sql, _) = p.query();
            assert_eq!(sql, "SELECT pg_advisory_unlock($1)");
            p.answer(&[("pg_advisory_unlock", 25)], &[vec![Some(&b"t"[..])]], "SELECT 1", b'I');
            assert_eq!(p.msg().0, b'X');
        });
        let mut conn = connect(&fake);
        let applied = migrate(&mut conn, &[]).unwrap();
        assert!(applied.is_empty());
        drop(conn);
        fake.finish();
    }
}

#[test]
fn the_hash_does_not_depend_on_the_line_ends() {
    assert_eq!(crate::migrate::sql_hash("a\r\nb\r\n"), crate::migrate::sql_hash("a\nb\n"));
    assert_ne!(crate::migrate::sql_hash("a\rb"), crate::migrate::sql_hash("a\nb"));
}
