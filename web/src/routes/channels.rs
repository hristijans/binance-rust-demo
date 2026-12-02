use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::models::User;

pub fn routes(channel: &mut Channels) {
    channel.private("users.{id}", user_notifications);
}

/// Everyone gets a private channel for their own notifications: alerts and transaction updates.
async fn user_notifications(Params(id): Params<i64>, user: Authenticated<User>) -> bool {
    user.id == id
}
