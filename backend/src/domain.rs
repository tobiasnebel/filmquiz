use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const POINTS: [i64; 6] = [100, 200, 300, 400, 500, 600];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quiz {
    pub title: String,
    pub categories: Vec<Category>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Category {
    pub title: String,
    pub questions: Vec<Question>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Question {
    pub question: String,
    pub answer: String,
    #[serde(default)]
    pub link: Option<String>,
    #[serde(default)]
    pub hint_link: Option<String>,
}

pub fn parse_quiz(source: &str) -> Result<Quiz, String> {
    let quiz: Quiz = serde_json::from_str(source).map_err(|_| "invalid_quiz")?;
    if quiz.title.trim().is_empty() || !(1..=6).contains(&quiz.categories.len()) {
        return Err("invalid_quiz".into());
    }
    let levels = quiz.categories[0].questions.len();
    if !(1..=6).contains(&levels) {
        return Err("invalid_quiz".into());
    }
    for category in &quiz.categories {
        if category.title.trim().is_empty() || category.questions.len() != levels {
            return Err("invalid_quiz".into());
        }
        for question in &category.questions {
            if question.question.trim().is_empty() || question.answer.trim().is_empty() {
                return Err("invalid_quiz".into());
            }
            for link in [&question.link, &question.hint_link].into_iter().flatten() {
                if !link.is_empty()
                    && !(link.starts_with("https://") || link.starts_with("http://"))
                {
                    return Err("invalid_quiz".into());
                }
            }
        }
    }
    Ok(quiz)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TeamInput {
    pub name: String,
    pub color: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Team {
    pub id: Uuid,
    pub token: Uuid,
    pub name: String,
    pub color: String,
    pub score: i64,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Cell {
    pub category: usize,
    pub level: usize,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Closed,
    Open,
    Buzzed,
    Judged,
    Revealed,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Correct,
    Unanswered,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Game {
    pub id: Uuid,
    pub quiz: Quiz,
    pub teams: Vec<Team>,
    pub done: Vec<Vec<bool>>,
    // Old saved games only have `done`; absent results remain neutral.
    #[serde(default)]
    pub outcomes: Vec<Vec<Option<Outcome>>>,
    pub active: Option<Cell>,
    pub round_id: Uuid,
    pub phase: Phase,
    pub winner: Option<Uuid>,
    pub finished: bool,
    pub revision: u64,
}
#[derive(Clone, Debug, Deserialize)]
pub struct Action {
    pub action: String,
    pub round_id: Uuid,
    pub cell: Option<Cell>,
    #[serde(default)]
    pub team_id: Option<Uuid>,
}

impl Game {
    pub fn new(quiz: Quiz, teams: Vec<TeamInput>) -> Result<Self, String> {
        if !(1..=5).contains(&teams.len()) {
            return Err("invalid_teams".into());
        }
        let done = quiz
            .categories
            .iter()
            .map(|category| vec![false; category.questions.len()])
            .collect();
        let outcomes = quiz
            .categories
            .iter()
            .map(|category| vec![None; category.questions.len()])
            .collect();
        Ok(Self {
            id: Uuid::new_v4(),
            quiz,
            done,
            outcomes,
            teams: teams
                .into_iter()
                .map(|t| Team {
                    id: Uuid::new_v4(),
                    token: Uuid::new_v4(),
                    name: t.name,
                    color: t.color,
                    score: 0,
                })
                .collect(),
            active: None,
            round_id: Uuid::new_v4(),
            phase: Phase::Closed,
            winner: None,
            finished: false,
            revision: 0,
        })
    }

    pub fn buzz(&mut self, team_id: Uuid) -> bool {
        if self.phase != Phase::Open
            || self.active.is_none()
            || !self.teams.iter().any(|t| t.id == team_id)
        {
            return false;
        }
        self.winner = Some(team_id);
        self.phase = Phase::Buzzed;
        self.revision += 1;
        true
    }

    pub fn apply(&mut self, action: &Action) -> Result<(), String> {
        if action.round_id != self.round_id || self.finished {
            return Err("stale_round".into());
        }
        match action.action.as_str() {
            "select_team" => {
                let team_id = action.team_id.ok_or("team_missing")?;
                if !self.teams.iter().any(|team| team.id == team_id) {
                    return Err("team_missing".into());
                }
                // Uses the same first-claim rule as a phone buzzer. The game
                // row is locked by the API, so concurrent selections cannot
                // overwrite an already accepted team.
                if !self.buzz(team_id) {
                    return Err("buzzer_closed".into());
                }
                return Ok(());
            }
            "open" => {
                if self.active.is_some() {
                    return Err("question_open".into());
                }
                let cell = action.cell.ok_or("invalid_cell")?;
                if self.done.get(cell.category).and_then(|r| r.get(cell.level)) != Some(&false) {
                    return Err("invalid_cell".into());
                }
                self.active = Some(cell);
                self.new_round();
            }
            "rebuzz" => {
                if self.active.is_none() || self.phase == Phase::Revealed {
                    return Err("no_question".into());
                }
                self.new_round();
            }
            "correct" | "wrong" => {
                if self.phase != Phase::Buzzed {
                    return Err("no_buzzer".into());
                }
                let cell = self.active.ok_or("no_question")?;
                let winner = self.winner.ok_or("no_buzzer")?;
                let team = self
                    .teams
                    .iter_mut()
                    .find(|t| t.id == winner)
                    .ok_or("team_missing")?;
                team.score += if action.action == "correct" {
                    POINTS[cell.level]
                } else {
                    -POINTS[cell.level]
                };
                if action.action == "correct" {
                    self.done[cell.category][cell.level] = true;
                    self.record_outcome(cell, Outcome::Correct);
                    self.phase = Phase::Revealed;
                } else {
                    self.phase = Phase::Judged;
                }
            }
            "discard" => {
                let cell = self.active.ok_or("no_question")?;
                if self.phase == Phase::Revealed {
                    return Err("already_done".into());
                }
                self.done[cell.category][cell.level] = true;
                self.record_outcome(cell, Outcome::Unanswered);
                self.phase = Phase::Revealed;
            }
            "close" => {
                if self.active.is_none() || self.phase == Phase::Revealed {
                    return Err("no_question".into());
                }
                self.active = None;
                self.phase = Phase::Closed;
                self.winner = None;
                self.round_id = Uuid::new_v4();
            }
            "next" => {
                if self.phase != Phase::Revealed {
                    return Err("no_answer".into());
                }
                self.active = None;
                self.phase = Phase::Closed;
                self.winner = None;
                self.round_id = Uuid::new_v4();
                self.finished = self.done.iter().flatten().all(|v| *v);
            }
            _ => return Err("invalid_action".into()),
        }
        self.revision += 1;
        Ok(())
    }

    fn new_round(&mut self) {
        self.round_id = Uuid::new_v4();
        self.phase = Phase::Open;
        self.winner = None;
    }

    fn record_outcome(&mut self, cell: Cell, outcome: Outcome) {
        self.outcomes.resize_with(self.done.len(), Vec::new);
        for (row, done) in self.outcomes.iter_mut().zip(&self.done) {
            row.resize(done.len(), None);
        }
        self.outcomes[cell.category][cell.level] = Some(outcome);
    }

    pub fn view(&self) -> Self {
        let mut view = self.clone();
        for (c, category) in view.quiz.categories.iter_mut().enumerate() {
            for (l, question) in category.questions.iter_mut().enumerate() {
                if self.phase != Phase::Revealed
                    || self.active
                        != Some(Cell {
                            category: c,
                            level: l,
                        })
                {
                    question.answer.clear();
                    question.link = None;
                }
            }
        }
        view
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Game {
        Game::new(
            Quiz {
                title: "Quiz".into(),
                categories: vec![Category {
                    title: "Film".into(),
                    questions: (0..4)
                        .map(|_| Question {
                            question: "Frage".into(),
                            answer: "Antwort".into(),
                            link: Some("https://example.com".into()),
                            hint_link: Some("https://example.com/hint".into()),
                        })
                        .collect(),
                }],
            },
            vec![TeamInput {
                name: "Team".into(),
                color: "#ffaa00".into(),
            }],
        )
        .unwrap()
    }
    fn action(g: &mut Game, name: &str) {
        g.apply(&Action {
            action: name.into(),
            round_id: g.round_id,
            team_id: None,
            cell: Some(Cell {
                category: 0,
                level: 0,
            }),
        })
        .unwrap();
    }
    #[test]
    fn optional_hints_are_validated_and_visible_before_the_answer() {
        let mut quiz = serde_json::to_value(fixture().quiz).unwrap();
        for value in [
            serde_json::Value::Null,
            serde_json::json!(""),
            serde_json::json!("https://example.com/hint"),
            serde_json::json!("http://example.com/hint"),
        ] {
            quiz["categories"][0]["questions"][0]["hint_link"] = value;
            assert!(parse_quiz(&quiz.to_string()).is_ok());
        }
        for value in [
            serde_json::json!("javascript:alert(1)"),
            serde_json::json!("/relative"),
            serde_json::json!(["https://example.com"]),
        ] {
            quiz["categories"][0]["questions"][0]["hint_link"] = value;
            assert!(parse_quiz(&quiz.to_string()).is_err());
        }
        quiz["categories"][0]["questions"][0]
            .as_object_mut()
            .unwrap()
            .remove("hint_link");
        assert!(parse_quiz(&quiz.to_string()).is_ok());
        let mut game = fixture();
        action(&mut game, "open");
        let view = game.view();
        let question = &view.quiz.categories[0].questions[0];
        assert_eq!(
            question.hint_link.as_deref(),
            Some("https://example.com/hint")
        );
        assert!(question.answer.is_empty());
        assert!(question.link.is_none());
    }
    #[test]
    fn first_buzz_wins_wrong_can_repeat_and_deductions_survive_discard() {
        let mut g = fixture();
        let id = g.teams[0].id;
        assert!(!g.buzz(id));
        action(&mut g, "open");
        assert!(g.buzz(id));
        assert!(!g.buzz(id));
        action(&mut g, "wrong");
        assert_eq!(g.teams[0].score, -100);
        assert!(!g.done[0][0]);
        assert!(!g.buzz(id));
        action(&mut g, "rebuzz");
        assert!(g.buzz(id));
        action(&mut g, "wrong");
        action(&mut g, "discard");
        assert_eq!(g.teams[0].score, -200);
        assert!(g.done[0][0]);
    }
    #[test]
    fn moderator_selection_obeys_rounds_first_claim_and_normal_scoring() {
        let mut game = Game::new(
            fixture().quiz,
            vec![
                TeamInput {
                    name: "Team A".into(),
                    color: "#ffaa00".into(),
                },
                TeamInput {
                    name: "Team B".into(),
                    color: "#00aaff".into(),
                },
            ],
        )
        .unwrap();
        let first = game.teams[0].id;
        let second = game.teams[1].id;
        let select = |round_id, team_id| Action {
            action: "select_team".into(),
            round_id,
            cell: None,
            team_id: Some(team_id),
        };
        assert_eq!(
            game.apply(&select(game.round_id, first)),
            Err("buzzer_closed".into())
        );
        action(&mut game, "open");
        let original_round = game.round_id;
        assert_eq!(
            game.apply(&select(original_round, Uuid::new_v4())),
            Err("team_missing".into())
        );
        game.apply(&select(original_round, second)).unwrap();
        assert_eq!(game.phase, Phase::Buzzed);
        assert_eq!(game.winner, Some(second));
        assert!(game.teams.iter().all(|team| team.score == 0));
        assert!(!game.buzz(first));
        assert_eq!(
            game.apply(&select(original_round, first)),
            Err("buzzer_closed".into())
        );
        action(&mut game, "wrong");
        assert_eq!(game.teams[1].score, -100);
        assert_eq!(
            game.apply(&select(original_round, first)),
            Err("buzzer_closed".into())
        );
        action(&mut game, "rebuzz");
        assert_eq!(
            game.apply(&select(original_round, first)),
            Err("stale_round".into())
        );
        assert!(game.buzz(second));
        assert_eq!(
            game.apply(&select(game.round_id, first)),
            Err("buzzer_closed".into())
        );
        action(&mut game, "rebuzz");
        game.apply(&select(game.round_id, first)).unwrap();
        action(&mut game, "correct");
        assert_eq!(game.teams[0].score, 100);
        assert_eq!(game.teams[1].score, -100);
    }
    #[test]
    fn answers_stay_hidden_until_finalized_and_close_keeps_tile() {
        let mut g = fixture();
        action(&mut g, "open");
        assert!(g.view().quiz.categories[0].questions[0].answer.is_empty());
        let stale = g.round_id;
        action(&mut g, "close");
        assert!(!g.done[0][0]);
        assert!(
            g.apply(&Action {
                action: "discard".into(),
                round_id: stale,
                team_id: None,
                cell: None
            })
            .is_err()
        );
        action(&mut g, "open");
        action(&mut g, "discard");
        assert_eq!(g.view().quiz.categories[0].questions[0].answer, "Antwort");
        action(&mut g, "next");
        assert!(g.view().quiz.categories[0].questions[0].answer.is_empty());
    }
    #[test]
    fn validation_accepts_one_to_six_uniform_complete_levels() {
        let g = fixture();
        assert!(parse_quiz(&serde_json::to_string(&g.quiz).unwrap()).is_ok());
        let mut q = g.quiz;
        let question = q.categories[0].questions[0].clone();
        for levels in 1..=6 {
            q.categories[0].questions = vec![question.clone(); levels];
            assert!(parse_quiz(&serde_json::to_string(&q).unwrap()).is_ok());
        }
        q.categories.push(q.categories[0].clone());
        q.categories[0].questions.pop();
        assert!(parse_quiz(&serde_json::to_string(&q).unwrap()).is_err());
        q.categories.pop();
        q.categories[0].questions = vec![question; 7];
        assert!(parse_quiz(&serde_json::to_string(&q).unwrap()).is_err());
    }

    #[test]
    fn legacy_state_keeps_scores_and_neutral_outcomes() {
        let mut old = fixture();
        old.done[0][0] = true;
        old.teams[0].score = -200;
        let mut value = serde_json::to_value(old).unwrap();
        value.as_object_mut().unwrap().remove("outcomes");
        let mut game: Game = serde_json::from_value(value).unwrap();
        assert!(game.outcomes.is_empty());
        game.apply(&Action {
            action: "open".into(),
            round_id: game.round_id,
            team_id: None,
            cell: Some(Cell {
                category: 0,
                level: 1,
            }),
        })
        .unwrap();
        action(&mut game, "discard");
        assert_eq!(game.outcomes[0][0], None);
        assert_eq!(game.outcomes[0][1], Some(Outcome::Unanswered));
        assert_eq!(game.teams[0].score, -200);
    }

    #[test]
    fn sixth_level_scores_six_hundred_points() {
        let mut quiz = fixture().quiz;
        let question = quiz.categories[0].questions[0].clone();
        quiz.categories[0].questions.resize(6, question);
        let mut game = Game::new(
            quiz,
            vec![TeamInput {
                name: "Team".into(),
                color: "#ffaa00".into(),
            }],
        )
        .unwrap();
        game.apply(&Action {
            action: "open".into(),
            round_id: game.round_id,
            team_id: None,
            cell: Some(Cell {
                category: 0,
                level: 5,
            }),
        })
        .unwrap();
        assert!(game.buzz(game.teams[0].id));
        action(&mut game, "correct");
        assert_eq!(game.teams[0].score, 600);
        assert_eq!(game.outcomes[0][5], Some(Outcome::Correct));
    }
}
