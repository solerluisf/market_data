use crate::domain::FeedHealth;

pub trait IHealthReporter: Send + Sync {
    fn update(&self, health: FeedHealth);
    fn get_all(&self) -> Vec<FeedHealth>;
}
