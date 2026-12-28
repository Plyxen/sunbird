use plugin_harness::{
   Api,
   App,
   Change,
   Channel,
   Event,
   Method,
   Server,
   scenario,
};
use serde_json::json;

fn read(channel: Channel) -> Api {
   Api::Other {
      method: Method::Get,
      path:   format!("/channels/{}", channel.id()),
   }
}

fn named(server: Server, channel: Channel, name: &str) -> serde_json::Value {
   json!({
      "id": channel.id().to_string(),
      "guild_id": server.id().to_string(),
      "type": 0,
      "name": name,
   })
}

/// A server with one of its channels hidden.
fn hidden(app: &App) -> (Server, Channel) {
   let server = app.server();
   let channel = server.channel();
   app.reply_with(read(channel), 200, &named(server, channel, "general"));
   app.channel_actions()[0].press(channel);
   assert_eq!(fed(app), [told("CHANNEL_DELETE", "general")]);
   (server, channel)
}

fn told(event: &str, name: &str) -> (String, String) {
   (event.to_owned(), name.to_owned())
}

/// The events the plugin fed Discord, with their channels' names.
fn fed(app: &App) -> Vec<(String, String)> {
   app.fed()
      .into_iter()
      .map(|(event, channel)| (event, channel["name"].as_str().unwrap().to_owned()))
      .collect()
}

scenario!(hides_a_channel_until_it_is_picked, |app| {
   let (server, channel) = hidden(app);
   assert_eq!(app.toasts(), [
      "Hid #general. Right-click the server to show it again"
   ]);
   let show = &app.server_actions()[0];
   assert!(show.shown_on(server));
   assert!(!show.shown_on(app.server()));

   app.reply_with(read(channel), 200, &named(server, channel, "news"));
   app.pick(0);
   show.press(server);
   assert_eq!(fed(app), [told("CHANNEL_UPDATE", "news")]);
   assert!(!show.shown_on(server));
});

scenario!(shows_every_hidden_channel_at_once, |app| {
   let (server, _) = hidden(app);
   let other = server.channel();
   app.reply_with(read(other), 200, &named(server, other, "art"));
   app.channel_actions()[0].press(other);
   drop(fed(app));

   app.pick(2);
   app.server_actions()[0].press(server);
   assert_eq!(fed(app), [
      told("CHANNEL_UPDATE", "art"),
      told("CHANNEL_UPDATE", "general"),
   ]);
});

scenario!(hides_again_whenever_discord_lists_the_channels, |app| {
   hidden(app);

   app.turn(false);
   assert_eq!(fed(app), [told("CHANNEL_UPDATE", "general")]);
   app.turn(true);
   assert_eq!(fed(app), [told("CHANNEL_DELETE", "general")]);
   app.change(Change::SignedIn);
   assert_eq!(fed(app), [told("CHANNEL_DELETE", "general")]);
});

scenario!(keeps_an_update_for_when_the_channel_is_shown, |app| {
   let (server, channel) = hidden(app);
   let update = |channel| named(server, channel, "news").to_string();

   assert!(!app.takes(Event::ChannelUpdate, &update(channel)));
   assert!(app.takes(Event::ChannelUpdate, &update(server.channel())));
   app.turn(false);
   assert_eq!(fed(app), [told("CHANNEL_UPDATE", "news")]);
});

scenario!(leaves_out_a_channel_that_is_gone, |app| {
   let (server, channel) = hidden(app);

   app.reply(read(channel), 404);
   app.pick(0);
   app.server_actions()[0].press(server);
   assert!(fed(app).is_empty());
   assert_eq!(
      app.toasts()[1],
      "#general was deleted, or you can't see it any more"
   );
   assert!(!app.server_actions()[0].shown_on(server));
});

scenario!(hides_no_category, |app| {
   let server = app.server();
   let category = server.channel();
   let mut answer = named(server, category, "Text Channels");
   answer["type"] = json!(4);
   app.reply_with(read(category), 200, &answer);
   app.channel_actions()[0].press(category);

   assert!(fed(app).is_empty());
   assert_eq!(app.toasts(), [
      "Only a server's channels can be hidden, not categories, threads or DMs"
   ]);
});
