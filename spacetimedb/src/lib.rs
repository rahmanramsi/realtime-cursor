use spacetimedb::{Identity, ReducerContext, Table, Timestamp};

#[spacetimedb::table(name = player_name, public)]
pub struct PlayerName {
    #[primary_key]
    #[auto_inc]
    id: u64,
    player: Identity,
    name: String,
    updated_at: Timestamp,
}

#[spacetimedb::table(name = chat_message, public)]
pub struct ChatMessage {
    #[primary_key]
    #[auto_inc]
    id: u64,
    sender: Identity,
    sender_name: String,
    body: String,
    sent_at: Timestamp,
}

#[spacetimedb::reducer(init)]
pub fn init(_ctx: &ReducerContext) {}

#[spacetimedb::reducer]
pub fn set_name(ctx: &ReducerContext, name: String) {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        panic!("name cannot be empty");
    }

    let next_name = trimmed.to_owned();

    ctx.db.player_name().insert(PlayerName {
        id: 0,
        player: ctx.sender,
        name: next_name.clone(),
        updated_at: ctx.timestamp,
    });

    let existing_messages: Vec<ChatMessage> = ctx
        .db
        .chat_message()
        .iter()
        .filter(|message| message.sender == ctx.sender)
        .collect();

    for mut message in existing_messages {
        message.sender_name = next_name.clone();
        ctx.db.chat_message().id().update(message);
    }
}

#[spacetimedb::reducer]
pub fn send_message(ctx: &ReducerContext, body: String) {
    let trimmed = body.trim();
    if trimmed.is_empty() {
        panic!("message cannot be empty");
    }

    let sender_name = ctx
        .db
        .player_name()
        .iter()
        .filter(|row| row.player == ctx.sender)
        .max_by_key(|row| row.id)
        .map(|row| row.name)
        .unwrap_or_else(|| "anonymous".to_owned());

    ctx.db.chat_message().insert(ChatMessage {
        id: 0,
        sender: ctx.sender,
        sender_name,
        body: trimmed.to_owned(),
        sent_at: ctx.timestamp,
    });
}
