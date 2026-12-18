use argon2::{Argon2, PasswordHasher, password_hash::SaltString};
use filmquiz::{
    api::AppState,
    domain::{Game, Quiz, TeamInput},
    entities::{game, moderator_link, user},
    migrations::Migrator,
    routes,
};
use rand_core::OsRng;
use reqwest::Client;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectOptions, ConnectionTrait, Database, EntityTrait,
    QueryFilter, Set,
};
use sea_orm_migration::MigratorTrait;
use serde_json::{Value, json};
use uuid::Uuid;

async fn payload(response: reqwest::Response) -> Value {
    let status = response.status();
    let text = response.text().await.unwrap();
    assert!(status.is_success(), "{status}: {text}");
    serde_json::from_str(&text).unwrap()
}

#[tokio::test]
async fn upgrading_existing_games_preserves_state_and_adds_moderator_link() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        return;
    };
    let root = Database::connect(&url).await.unwrap();
    let schema = format!("test_{}", Uuid::new_v4().simple());
    root.execute_unprepared(&format!("CREATE SCHEMA {schema}"))
        .await
        .unwrap();
    let mut options = ConnectOptions::new(url);
    options.set_schema_search_path(&schema).sqlx_logging(false);
    let db = Database::connect(options).await.unwrap();
    Migrator::up(&db, Some(1)).await.unwrap();
    let owner = Uuid::new_v4();
    user::ActiveModel {
        id: Set(owner),
        username: Set("legacy".into()),
        password_hash: Set("unused".into()),
    }
    .insert(&db)
    .await
    .unwrap();
    let quiz: Quiz = serde_json::from_str(include_str!("../examples/demo.json")).unwrap();
    let mut legacy = Game::new(
        quiz,
        vec![TeamInput {
            name: "Legacy Team".into(),
            color: "#ffaa00".into(),
        }],
    )
    .unwrap();
    legacy.done[0][0] = true;
    legacy.teams[0].score = -300;
    let mut state = serde_json::to_value(&legacy).unwrap();
    state.as_object_mut().unwrap().remove("outcomes");
    game::ActiveModel {
        id: Set(legacy.id),
        user_id: Set(owner),
        state: Set(state.clone()),
    }
    .insert(&db)
    .await
    .unwrap();
    Migrator::up(&db, None).await.unwrap();
    let saved = game::Entity::find_by_id(legacy.id)
        .one(&db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(saved.state, state, "migration must not rewrite a live game");
    let link = moderator_link::Entity::find()
        .filter(moderator_link::Column::GameId.eq(legacy.id))
        .one(&db)
        .await
        .unwrap()
        .unwrap();
    assert_ne!(link.token, legacy.teams[0].token);
    let restored: Game = serde_json::from_value(saved.state).unwrap();
    assert!(restored.done[0][0]);
    assert!(restored.outcomes.is_empty());
    assert_eq!(restored.teams[0].score, -300);
    Migrator::up(&db, None).await.unwrap();
    assert_eq!(
        moderator_link::Entity::find_by_id(link.token)
            .one(&db)
            .await
            .unwrap()
            .unwrap()
            .game_id,
        legacy.id
    );
    db.close().await.unwrap();
    root.execute_unprepared(&format!("DROP SCHEMA {schema} CASCADE"))
        .await
        .unwrap();
}
async fn action(client: &Client, base: &str, game: &Value, name: &str, level: usize) -> Value {
    payload(client.post(format!("{base}/api/games/{}/actions", game["id"].as_str().unwrap()))
        .json(&json!({"action":name,"round_id":game["round_id"],"cell":{"category":0,"level":level}}))
        .send().await.unwrap()).await
}

#[tokio::test]
async fn persistent_multiplayer_flow_with_concurrent_buzzers() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("TEST_DATABASE_URL not set; PostgreSQL integration test skipped");
        return;
    };
    let root = Database::connect(&url).await.unwrap();
    let schema = format!("test_{}", Uuid::new_v4().simple());
    root.execute_unprepared(&format!("CREATE SCHEMA {schema}"))
        .await
        .unwrap();
    let mut options = ConnectOptions::new(url);
    options.set_schema_search_path(&schema).sqlx_logging(false);
    let db = Database::connect(options).await.unwrap();
    Migrator::up(&db, None).await.unwrap();
    Migrator::up(&db, None).await.unwrap();
    assert_eq!(
        Migrator::get_applied_migrations(&db).await.unwrap().len(),
        3
    );
    for name in ["alice", "bob"] {
        let hash = Argon2::default()
            .hash_password(b"integration-password", &SaltString::generate(&mut OsRng))
            .unwrap()
            .to_string();
        user::ActiveModel {
            id: Set(Uuid::new_v4()),
            username: Set(name.into()),
            password_hash: Set(hash),
        }
        .insert(&db)
        .await
        .unwrap();
    }
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let app = routes::router(
        AppState {
            db: db.clone(),
            secure_cookie: false,
        },
        "../frontend/dist",
    );
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let alice = Client::builder().cookie_store(true).build().unwrap();
    let bob = Client::builder().cookie_store(true).build().unwrap();
    let public = Client::new();
    assert_eq!(
        public
            .get(format!("{base}/api/games/history"))
            .send()
            .await
            .unwrap()
            .status(),
        401
    );
    assert_eq!(
        public
            .get(format!("{base}/api/templates"))
            .send()
            .await
            .unwrap()
            .status(),
        401
    );
    for (client, name) in [(&alice, "alice"), (&bob, "bob")] {
        payload(
            client
                .post(format!("{base}/api/login"))
                .json(&json!({"username": name,"password":"integration-password"}))
                .send()
                .await
                .unwrap(),
        )
        .await;
    }
    let invalid = payload(
        alice
            .post(format!("{base}/api/templates"))
            .json(&json!({"source":"{broken"}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(invalid["valid"], false);
    let team_input = json!([{"name":"Same","color":"#ff9900"},{"name":"Same","color":"#ff9900"}]);
    assert_eq!(
        alice
            .post(format!("{base}/api/games"))
            .json(&json!({"template_id":invalid["id"],"teams":team_input}))
            .send()
            .await
            .unwrap()
            .status(),
        400
    );
    let mut quiz: Value = serde_json::from_str(include_str!("../examples/demo.json")).unwrap();
    quiz["categories"].as_array_mut().unwrap().truncate(1);
    quiz["categories"][0]["questions"][0]["hint_link"] = json!("https://example.com/hint");
    let template = payload(
        alice
            .post(format!("{base}/api/templates"))
            .json(&json!({"source":quiz.to_string()}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    let mut g = payload(
        alice
            .post(format!("{base}/api/games"))
            .json(&json!({"template_id":template["id"],"teams":team_input}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(g["quiz"]["categories"][0]["questions"][0]["answer"], "");
    assert_eq!(
        g["quiz"]["categories"][0]["questions"][0]["hint_link"],
        "https://example.com/hint"
    );
    assert_eq!(
        payload(
            alice
                .get(format!("{base}/api/games/history"))
                .send()
                .await
                .unwrap()
        )
        .await,
        json!([])
    );
    assert_eq!(
        alice
            .post(format!("{base}/api/games"))
            .json(&json!({"template_id":template["id"],"teams":team_input}))
            .send()
            .await
            .unwrap()
            .status(),
        409
    );
    let parallel = payload(
        bob.post(format!("{base}/api/games"))
            .json(&json!({"template_id":template["id"],"teams":team_input}))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_ne!(g["id"], parallel["id"]);
    assert_eq!(
        bob.get(format!(
            "{base}/api/games/{}/buzzer-state",
            g["id"].as_str().unwrap()
        ))
        .send()
        .await
        .unwrap()
        .status(),
        404
    );
    assert_eq!(
        alice
            .delete(format!(
                "{base}/api/templates/{}",
                template["id"].as_str().unwrap()
            ))
            .send()
            .await
            .unwrap()
            .status(),
        204
    );
    let token0 = g["teams"][0]["token"].as_str().unwrap().to_string();
    let token1 = g["teams"][1]["token"].as_str().unwrap().to_string();
    assert_eq!(
        payload(
            public
                .get(format!("{base}/api/buzzer/{token0}"))
                .send()
                .await
                .unwrap()
        )
        .await["name"],
        "Same"
    );
    let moderator_route = format!(
        "{base}/api/games/{}/moderator-link",
        g["id"].as_str().unwrap()
    );
    assert_eq!(
        public.get(&moderator_route).send().await.unwrap().status(),
        401
    );
    assert_eq!(
        bob.get(&moderator_route).send().await.unwrap().status(),
        404
    );
    let moderator_token = payload(alice.get(&moderator_route).send().await.unwrap()).await["token"]
        .as_str()
        .unwrap()
        .to_string();
    let moderator_url = format!("{base}/api/moderator/{moderator_token}");
    assert_eq!(
        payload(public.get(&moderator_url).send().await.unwrap()).await["title"],
        quiz["title"]
    );
    let sheet = payload(
        public
            .get(format!("{moderator_url}/answers"))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(sheet["categories"][0]["questions"][0]["answer"], "Titanic");
    assert_eq!(sheet["categories"][0]["questions"][3]["points"], 400);
    assert_eq!(
        public
            .get(format!("{base}/api/moderator/{token0}"))
            .send()
            .await
            .unwrap()
            .status(),
        404
    );
    let preview_url = format!("{base}/api/games/{}/answers/0/0", g["id"].as_str().unwrap());
    assert_eq!(alice.get(&preview_url).send().await.unwrap().status(), 409);
    assert_eq!(public.get(&preview_url).send().await.unwrap().status(), 401);
    assert_eq!(bob.get(&preview_url).send().await.unwrap().status(), 404);
    let buzz0 = format!("{base}/api/buzzer/{token0}");
    let buzz1 = format!("{base}/api/buzzer/{token1}");
    assert_eq!(
        payload(public.post(&buzz0).send().await.unwrap()).await["accepted"],
        false
    );
    g = action(&alice, &base, &g, "open", 0).await;
    let (a, b) = tokio::join!(public.post(&buzz0).send(), public.post(&buzz1).send());
    let a = payload(a.unwrap()).await;
    let b = payload(b.unwrap()).await;
    assert_ne!(
        a["accepted"], b["accepted"],
        "exactly one concurrent buzzer must win"
    );
    let state_url = format!(
        "{base}/api/games/{}/buzzer-state",
        g["id"].as_str().unwrap()
    );
    let first = payload(alice.get(&state_url).send().await.unwrap()).await;
    assert_eq!(
        first,
        payload(alice.get(&state_url).send().await.unwrap()).await,
        "GET must not consume winner"
    );
    let winner_token = if a["accepted"] == true {
        &buzz0
    } else {
        &buzz1
    };
    g = payload(
        alice
            .get(format!("{base}/api/games/active"))
            .send()
            .await
            .unwrap(),
    )
    .await;
    let old_round = g["round_id"].clone();
    g = action(&alice, &base, &g, "wrong", 0).await;
    assert_eq!(g["phase"], "judged");
    assert_eq!(g["done"][0][0], false);
    let resumed = payload(
        alice
            .get(format!("{base}/api/games/active"))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(resumed, g, "reload must preserve the judged state");
    g = action(&alice, &base, &g, "rebuzz", 0).await;
    assert_eq!(g["phase"], "open");
    assert_eq!(
        payload(public.post(winner_token).send().await.unwrap()).await["accepted"],
        true
    );
    g = payload(
        alice
            .get(format!("{base}/api/games/active"))
            .send()
            .await
            .unwrap(),
    )
    .await;
    g = action(&alice, &base, &g, "wrong", 0).await;
    assert_eq!(
        g["teams"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["score"].as_i64().unwrap())
            .sum::<i64>(),
        -200
    );
    assert_eq!(
        alice
            .post(format!(
                "{base}/api/games/{}/actions",
                g["id"].as_str().unwrap()
            ))
            .json(&json!({"action":"discard","round_id":old_round}))
            .send()
            .await
            .unwrap()
            .status(),
        409
    );
    g = action(&alice, &base, &g, "discard", 0).await;
    assert_eq!(g["outcomes"][0][0], "unanswered");
    assert_eq!(
        payload(alice.get(&preview_url).send().await.unwrap()).await["answer"],
        "Titanic"
    );
    assert_eq!(
        payload(
            alice
                .get(format!("{base}/api/games/active"))
                .send()
                .await
                .unwrap()
        )
        .await,
        g,
        "answer preview must not modify state"
    );
    assert_eq!(
        g["quiz"]["categories"][0]["questions"][0]["answer"],
        "Titanic"
    );
    assert!(g["quiz"]["categories"][0]["questions"][0]["link"].is_string());
    g = action(&alice, &base, &g, "next", 0).await;
    g = action(&alice, &base, &g, "open", 1).await;
    g = action(&alice, &base, &g, "close", 1).await;
    assert_eq!(g["done"][0][1], false);
    for level in 1..4 {
        g = action(&alice, &base, &g, "open", level).await;
        if level == 1 {
            assert_eq!(
                payload(public.post(&buzz0).send().await.unwrap()).await["accepted"],
                true
            );
            g = payload(
                alice
                    .get(format!("{base}/api/games/active"))
                    .send()
                    .await
                    .unwrap(),
            )
            .await;
            let score_before = g["teams"][0]["score"].as_i64().unwrap();
            g = action(&alice, &base, &g, "correct", level).await;
            assert_eq!(g["outcomes"][0][level], "correct");
            assert_eq!(g["teams"][0]["score"].as_i64().unwrap(), score_before + 200);
        } else {
            g = action(&alice, &base, &g, "discard", level).await;
        }
        g = action(&alice, &base, &g, "next", level).await;
    }
    assert_eq!(g["finished"], true);
    let history = payload(
        alice
            .get(format!("{base}/api/games/history"))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(history.as_array().unwrap().len(), 1);
    assert_eq!(history[0]["id"], g["id"]);
    assert_eq!(
        history[0]["quiz_title"], quiz["title"],
        "history survives deletion of the template"
    );
    assert!(
        chrono::DateTime::parse_from_rfc3339(history[0]["finished_at"].as_str().unwrap()).is_ok()
    );
    let expected_teams: Vec<Value> = g["teams"]
        .as_array()
        .unwrap()
        .iter()
        .map(|team| json!({"name":team["name"],"score":team["score"]}))
        .collect();
    assert_eq!(history[0]["teams"], json!(expected_teams));
    assert!(history[0]["teams"][0].get("token").is_none());
    assert_eq!(
        payload(
            bob.get(format!(
                "{base}/api/games/history?user_id={}",
                history[0]["id"].as_str().unwrap()
            ))
            .send()
            .await
            .unwrap()
        )
        .await,
        json!([])
    );
    assert_eq!(
        alice
            .post(format!(
                "{base}/api/games/{}/actions",
                g["id"].as_str().unwrap()
            ))
            .json(&json!({"action":"next","round_id":g["round_id"]}))
            .send()
            .await
            .unwrap()
            .status(),
        404
    );
    assert_eq!(
        payload(
            alice
                .get(format!("{base}/api/games/history"))
                .send()
                .await
                .unwrap()
        )
        .await,
        history,
        "retry does not duplicate the archived result"
    );
    assert_eq!(
        payload(
            alice
                .get(format!("{base}/api/games/active"))
                .send()
                .await
                .unwrap()
        )
        .await,
        Value::Null
    );
    assert_eq!(public.get(&buzz0).send().await.unwrap().status(), 404);
    assert_eq!(
        public.get(&moderator_url).send().await.unwrap().status(),
        404
    );
    assert_eq!(
        public
            .get(format!("{moderator_url}/answers"))
            .send()
            .await
            .unwrap()
            .status(),
        404
    );
    let bob_token = payload(
        bob.get(format!(
            "{base}/api/games/{}/moderator-link",
            parallel["id"].as_str().unwrap()
        ))
        .send()
        .await
        .unwrap(),
    )
    .await["token"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        bob.delete(format!(
            "{base}/api/games/{}",
            parallel["id"].as_str().unwrap()
        ))
        .send()
        .await
        .unwrap()
        .status(),
        204
    );
    assert_eq!(
        public
            .get(format!(
                "{base}/api/buzzer/{}",
                parallel["teams"][0]["token"].as_str().unwrap()
            ))
            .send()
            .await
            .unwrap()
            .status(),
        404
    );
    assert_eq!(
        public
            .get(format!("{base}/api/moderator/{bob_token}/answers"))
            .send()
            .await
            .unwrap()
            .status(),
        404
    );
    assert_eq!(
        payload(
            bob.get(format!("{base}/api/games/history"))
                .send()
                .await
                .unwrap()
        )
        .await,
        json!([]),
        "aborting does not archive a result"
    );
    assert_eq!(
        payload(
            alice
                .get(format!("{base}/api/games/history"))
                .send()
                .await
                .unwrap()
        )
        .await,
        history,
        "another account cannot change the archived result"
    );
    alice
        .post(format!("{base}/api/logout"))
        .send()
        .await
        .unwrap();
    assert_eq!(
        alice
            .get(format!("{base}/api/me"))
            .send()
            .await
            .unwrap()
            .status(),
        401
    );
    server.abort();
    db.close().await.unwrap();
    root.execute_unprepared(&format!("DROP SCHEMA {schema} CASCADE"))
        .await
        .unwrap();
}
