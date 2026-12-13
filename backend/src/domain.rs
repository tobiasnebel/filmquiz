use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const POINTS: [i64; 4] = [100, 200, 300, 400];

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
}

pub fn parse_quiz(source: &str) -> Result<Quiz, String> {
    let quiz: Quiz = serde_json::from_str(source).map_err(|_| "invalid_quiz")?;
    if quiz.title.trim().is_empty() || !(1..=5).contains(&quiz.categories.len()) {
        return Err("invalid_quiz".into());
    }
    for category in &quiz.categories {
        if category.title.trim().is_empty() || category.questions.len() != 4 {
            return Err("invalid_quiz".into());
        }
        for question in &category.questions {
            if question.question.trim().is_empty() || question.answer.trim().is_empty() {
                return Err("invalid_quiz".into());
            }
            if let Some(link) = &question.link {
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
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Game {
    pub id: Uuid,
    pub quiz: Quiz,
    pub teams: Vec<Team>,
    pub done: Vec<Vec<bool>>,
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
}

impl Game {
    pub fn new(quiz: Quiz, teams: Vec<TeamInput>) -> Result<Self, String> {
        if !(1..=5).contains(&teams.len()) {
            return Err("invalid_teams".into());
        }
        let done = vec![vec![false; 4]; quiz.categories.len()];
        Ok(Self {
            id: Uuid::new_v4(),
            quiz,
            done,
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
            cell: Some(Cell {
                category: 0,
                level: 0,
            }),
        })
        .unwrap();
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
    fn validation_requires_four_complete_questions() {
        let g = fixture();
        assert!(parse_quiz(&serde_json::to_string(&g.quiz).unwrap()).is_ok());
        let mut q = g.quiz;
        q.categories[0].questions.pop();
        assert!(parse_quiz(&serde_json::to_string(&q).unwrap()).is_err());
    }
}
