use anyhow::{Result, anyhow, bail, ensure};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};

pub fn setup(db: &rusqlite::Connection) -> anyhow::Result<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS room_rooms(id INTEGER PRIMARY KEY AUTOINCREMENT,teacher TEXT NOT NULL,learner TEXT NOT NULL,lesson TEXT NOT NULL,title TEXT NOT NULL,created_at TEXT NOT NULL,CHECK(teacher<>learner));
        CREATE TABLE IF NOT EXISTS room_attempts(id INTEGER PRIMARY KEY AUTOINCREMENT,room_id INTEGER NOT NULL REFERENCES room_rooms(id),number INTEGER NOT NULL CHECK(number>0),text TEXT NOT NULL,created_at TEXT NOT NULL,UNIQUE(room_id,number));
        CREATE TABLE IF NOT EXISTS room_reviews(id INTEGER PRIMARY KEY AUTOINCREMENT,room_id INTEGER NOT NULL,attempt_number INTEGER NOT NULL CHECK(attempt_number>0),text TEXT NOT NULL,accepted INTEGER NOT NULL CHECK(accepted IN (0,1)),created_at TEXT NOT NULL,UNIQUE(room_id,attempt_number),FOREIGN KEY(room_id,attempt_number) REFERENCES room_attempts(room_id,number));
        CREATE TRIGGER IF NOT EXISTS room_attempts_no_update BEFORE UPDATE ON room_attempts BEGIN SELECT RAISE(ABORT,'immutable'); END;
        CREATE TRIGGER IF NOT EXISTS room_attempts_no_delete BEFORE DELETE ON room_attempts BEGIN SELECT RAISE(ABORT,'immutable'); END;
        CREATE TRIGGER IF NOT EXISTS room_reviews_no_update BEFORE UPDATE ON room_reviews BEGIN SELECT RAISE(ABORT,'immutable'); END;
        CREATE TRIGGER IF NOT EXISTS room_reviews_no_delete BEFORE DELETE ON room_reviews BEGIN SELECT RAISE(ABORT,'immutable'); END;"
    )?;
    Ok(())
}

fn role(db: &Connection, name: &str) -> Result<i64> {
    db.query_row(
        "SELECT teacher FROM accounts WHERE name=?1",
        params![name],
        |r| r.get(0),
    )
    .optional()?
    .ok_or_else(|| anyhow!("unknown account: {name}"))
}
fn room(db: &Connection, id: i64) -> Result<(String, String)> {
    db.query_row(
        "SELECT teacher,learner FROM room_rooms WHERE id=?1",
        params![id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .optional()?
    .ok_or_else(|| anyhow!("unknown room"))
}
fn text<'a>(v: &'a Value, k: &str) -> Result<&'a str> {
    v.get(k)
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("invalid field: {k}"))
}
fn integer(v: &Value, k: &str) -> Result<i64> {
    v.get(k)
        .and_then(Value::as_i64)
        .ok_or_else(|| anyhow!("invalid field: {k}"))
}

pub fn run(
    db: &rusqlite::Connection,
    actor: &str,
    op: &str,
    input: &serde_json::Value,
) -> anyhow::Result<serde_json::Value> {
    match op {
        "assign" => assign(db, actor, input),
        "submit" => submit(db, actor, input),
        "review" => review(db, actor, input),
        "rooms" => rooms(db, actor),
        _ => bail!("unknown op: {op}"),
    }
}

fn assign(db: &Connection, actor: &str, input: &Value) -> Result<Value> {
    ensure!(role(db, actor)? == 1, "only teachers can assign");
    let learner = text(input, "learner")?;
    ensure!(learner != actor, "teacher cannot assign self");
    ensure!(
        role(db, learner)? == 0,
        "learner must be a non-teacher account"
    );
    let lesson = text(input, "lesson")?;
    let title = text(input, "title")?;
    ensure!(!title.trim().is_empty() && title.len() <= 4000);
    db.execute("INSERT INTO room_rooms(teacher,learner,lesson,title,created_at) VALUES(?1,?2,?3,?4,strftime('%Y-%m-%dT%H:%M:%fZ','now'))",params![actor,learner,lesson,title])?;
    Ok(json!({"id":db.last_insert_rowid()}))
}

fn submit(db: &Connection, actor: &str, input: &Value) -> Result<Value> {
    ensure!(role(db, actor)? == 0, "only learners can submit");
    let id = integer(input, "id")?;
    let number = integer(input, "number")?;
    let body = text(input, "text")?;
    ensure!(!body.trim().is_empty() && body.len() <= 80000);
    ensure!(id > 0 && number > 0, "id and number must be positive");
    let (_, learner) = room(db, id)?;
    ensure!(actor == learner, "only the assigned learner can submit");
    let max: i64 = db.query_row(
        "SELECT COALESCE(MAX(number),0) FROM room_attempts WHERE room_id=?1",
        params![id],
        |r| r.get(0),
    )?;
    ensure!(number == max + 1, "stale or out-of-order attempt");
    if max > 0 {
        let prior: Option<i64> = db
            .query_row(
                "SELECT accepted FROM room_reviews WHERE room_id=?1 AND attempt_number=?2",
                params![id, max],
                |r| r.get(0),
            )
            .optional()?;
        match prior {
            Some(0) => {}
            Some(_) => bail!("room is already accepted"),
            None => bail!("previous attempt is awaiting review"),
        }
    }
    db.execute("INSERT INTO room_attempts(room_id,number,text,created_at) VALUES(?1,?2,?3,strftime('%Y-%m-%dT%H:%M:%fZ','now'))",params![id,number,body])?;
    Ok(json!({"id":id,"number":number}))
}

fn review(db: &Connection, actor: &str, input: &Value) -> Result<Value> {
    ensure!(role(db, actor)? == 1, "only teachers can review");
    let id = integer(input, "id")?;
    let number = integer(input, "number")?;
    let feedback = text(input, "text")?;
    ensure!(!feedback.trim().is_empty() && feedback.len() <= 80000);
    let accepted = input
        .get("accepted")
        .and_then(Value::as_bool)
        .ok_or_else(|| anyhow!("invalid field: accepted"))?;
    ensure!(id > 0 && number > 0, "id and number must be positive");
    let (teacher, _) = room(db, id)?;
    ensure!(actor == teacher, "only the room teacher can review");
    let max: i64 = db.query_row(
        "SELECT COALESCE(MAX(number),0) FROM room_attempts WHERE room_id=?1",
        params![id],
        |r| r.get(0),
    )?;
    ensure!(number == max, "stale or missing attempt");
    let done: i64 = db.query_row(
        "SELECT COUNT(*) FROM room_reviews WHERE room_id=?1 AND attempt_number=?2",
        params![id, number],
        |r| r.get(0),
    )?;
    ensure!(done == 0, "attempt already reviewed");
    db.execute("INSERT INTO room_reviews(room_id,attempt_number,text,accepted,created_at) VALUES(?1,?2,?3,?4,strftime('%Y-%m-%dT%H:%M:%fZ','now'))",params![id,number,feedback,accepted as i64])?;
    Ok(json!({"id":id,"number":number,"accepted":accepted}))
}

fn rooms(db: &Connection, actor: &str) -> Result<Value> {
    role(db, actor)?;
    let mut st=db.prepare("SELECT id,teacher,learner,lesson,title FROM room_rooms WHERE teacher=?1 OR learner=?1 ORDER BY id")?;
    let mut rows = st.query(params![actor])?;
    let mut out = Vec::new();
    while let Some(row) = rows.next()? {
        let id: i64 = row.get(0)?;
        let teacher: String = row.get(1)?;
        let learner: String = row.get(2)?;
        let lesson: String = row.get(3)?;
        let title: String = row.get(4)?;
        let mut ast=db.prepare("SELECT a.number,a.text,r.text,r.accepted FROM room_attempts a LEFT JOIN room_reviews r ON r.room_id=a.room_id AND r.attempt_number=a.number WHERE a.room_id=?1 ORDER BY a.number")?;
        let mut ars = ast.query(params![id])?;
        let mut attempts = Vec::new();
        while let Some(a) = ars.next()? {
            let acc: Option<i64> = a.get(3)?;
            attempts.push(json!({"number":a.get::<_,i64>(0)?,"text":a.get::<_,String>(1)?,"feedback":a.get::<_,Option<String>>(2)?,"accepted":acc.map(|v|v!=0)}));
        }
        out.push(json!({"id":id,"teacher":teacher,"learner":learner,"lesson":lesson,"title":title,"attempts":attempts}));
    }
    Ok(Value::Array(out))
}

pub fn approved(
    db: &rusqlite::Connection,
    teacher: &str,
    id: i64,
) -> anyhow::Result<(String, String, String)> {
    ensure!(role(db, teacher)? == 1, "only teachers can use approval");
    let row=db.query_row(
        "SELECT m.learner,m.lesson,v.id FROM room_rooms m JOIN room_reviews v ON v.room_id=m.id WHERE m.id=?1 AND m.teacher=?2 AND v.accepted=1 ORDER BY v.id DESC LIMIT 1",
        params![id,teacher],
        |r| Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,i64>(2)?)),
    ).optional()?;
    let (learner, lesson, review_id) =
        row.ok_or_else(|| anyhow!("room is not approved by this teacher"))?;
    Ok((learner, lesson, format!("room_review_{review_id}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    fn mem() -> Connection {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE accounts(name TEXT PRIMARY KEY,teacher INTEGER);INSERT INTO accounts VALUES('teach',1),('teach2',1),('learn',0),('other',0),('out',0);").unwrap();
        setup(&db).unwrap();
        db
    }
    fn begin(db: &Connection) {
        db.execute_batch("BEGIN IMMEDIATE").unwrap()
    }

    #[test]
    fn workflow_revises_in_order_and_approves() {
        let db = mem();
        begin(&db);
        let id = run(
            &db,
            "teach",
            "assign",
            &json!({"learner":"learn","lesson":"sqlite","title":"Joins"}),
        )
        .unwrap()["id"]
            .as_i64()
            .unwrap();
        run(
            &db,
            "learn",
            "submit",
            &json!({"id":id,"number":1,"text":"first"}),
        )
        .unwrap();
        assert!(
            run(
                &db,
                "learn",
                "submit",
                &json!({"id":id,"number":2,"text":"early"})
            )
            .is_err()
        );
        run(
            &db,
            "teach",
            "review",
            &json!({"id":id,"number":1,"text":"revise","accepted":false}),
        )
        .unwrap();
        assert!(
            run(
                &db,
                "teach",
                "review",
                &json!({"id":id,"number":1,"text":"again","accepted":false})
            )
            .is_err()
        );
        assert!(
            run(
                &db,
                "learn",
                "submit",
                &json!({"id":id,"number":1,"text":"stale"})
            )
            .is_err()
        );
        run(
            &db,
            "learn",
            "submit",
            &json!({"id":id,"number":2,"text":"second"}),
        )
        .unwrap();
        run(
            &db,
            "teach",
            "review",
            &json!({"id":id,"number":2,"text":"good","accepted":true}),
        )
        .unwrap();
        assert!(
            run(
                &db,
                "learn",
                "submit",
                &json!({"id":id,"number":3,"text":"late"})
            )
            .is_err()
        );
        let rooms = run(&db, "learn", "rooms", &json!({})).unwrap();
        let attempts = rooms[0]["attempts"].as_array().unwrap();
        assert_eq!(attempts.len(), 2);
        assert_eq!(attempts[0]["text"].as_str(), Some("first"));
        assert_eq!(attempts[1]["text"].as_str(), Some("second"));
        assert_eq!(attempts[0]["feedback"].as_str(), Some("revise"));
        assert_eq!(attempts[0]["accepted"].as_bool(), Some(false));
        assert_eq!(attempts[1]["accepted"].as_bool(), Some(true));
        let (learner, lesson, reference) = approved(&db, "teach", id).unwrap();
        assert_eq!((learner.as_str(), lesson.as_str()), ("learn", "sqlite"));
        assert!(reference.starts_with("room_review_"));
        db.execute_batch("COMMIT").unwrap();
    }

    #[test]
    fn role_boundaries_and_retrieval() {
        let db = mem();
        begin(&db);
        assert!(
            run(
                &db,
                "learn",
                "assign",
                &json!({"learner":"other","lesson":"x","title":"x"})
            )
            .is_err()
        );
        assert!(
            run(
                &db,
                "teach",
                "assign",
                &json!({"learner":"teach","lesson":"x","title":"x"})
            )
            .is_err()
        );
        assert!(
            run(
                &db,
                "teach",
                "assign",
                &json!({"learner":"teach2","lesson":"x","title":"x"})
            )
            .is_err()
        );
        let id = run(
            &db,
            "teach",
            "assign",
            &json!({"learner":"learn","lesson":"x","title":"x"}),
        )
        .unwrap()["id"]
            .as_i64()
            .unwrap();
        assert!(
            run(
                &db,
                "teach",
                "submit",
                &json!({"id":id,"number":1,"text":"x"})
            )
            .is_err()
        );
        assert!(
            run(
                &db,
                "out",
                "submit",
                &json!({"id":id,"number":1,"text":"x"})
            )
            .is_err()
        );
        run(
            &db,
            "learn",
            "submit",
            &json!({"id":id,"number":1,"text":"x"}),
        )
        .unwrap();
        assert!(
            run(
                &db,
                "learn",
                "review",
                &json!({"id":id,"number":1,"text":"x","accepted":false})
            )
            .is_err()
        );
        assert!(
            run(
                &db,
                "out",
                "review",
                &json!({"id":id,"number":1,"text":"x","accepted":false})
            )
            .is_err()
        );
        assert_eq!(
            run(&db, "teach", "rooms", &json!({}))
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            run(&db, "out", "rooms", &json!({}))
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            0
        );
        assert!(run(&db, "missing", "rooms", &json!({})).is_err());
        assert!(approved(&db, "learn", id).is_err());
        assert!(approved(&db, "teach", id).is_err());
        db.execute_batch("COMMIT").unwrap();
    }
}
