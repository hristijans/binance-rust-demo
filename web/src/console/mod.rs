mod binance_stream;
mod inspire;
mod transactions_watch;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
}
