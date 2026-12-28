//! Hides channels by telling this client alone that they were deleted, and
//! shows them by telling it they were updated, since it marks a created one as
//! new. Discord's servers hear of neither.

use std::cell::RefCell;

use exports::sunbird::plugin::rewrite_handler::Verdict;
use sunbird::plugin::{
   discord,
   gateway::{
      Filter,
      Payload,
      Subscription,
      subscribe,
   },
   json::Value,
   log::{
      Level,
      write,
   },
   rewrite::{
      enqueue,
      intercept,
   },
   storage,
   types::Icon,
   ui::{
      Action,
      Choice,
      MenuAction,
      MenuSide,
      MenuTarget,
      add_menu_action,
      choose,
      toast,
   },
};
use sunbird_sdk::{
   Event,
   MenuRow,
};

const HIDDEN_KEY: &str = "hidden";
const CATEGORY: u64 = 4;

#[derive(Clone, Copy, PartialEq, Eq, sunbird_sdk::Tag)]
enum Hook {
   Hide,
   Show,
   Listed,
   Changed,
}

/// What the plugin registered. Dropping it takes the hooks and rows down.
struct Held {
   _hooks: Vec<Subscription>,
   _rows:  Vec<Action>,
}

/// A hidden channel.
#[derive(Clone)]
struct Channel {
   id:     u64,
   server: u64,
   label:  String,
   /// As Discord last described it, which is what puts it back.
   json:   String,
}

impl Channel {
   /// `None` for what a server's channel list has no row of its own for (a DM
   /// or thread), and for a category, whose channels would stay.
   fn read(channel: &Value) -> Option<Self> {
      let kind = channel.get("type")?.unsigned()?;
      if matches!(kind, CATEGORY | 10..=12) {
         return None;
      }
      let name = channel.get("name")?.text()?;
      Some(Self {
         id:     channel.get("id")?.unsigned()?,
         server: channel.get("guild_id")?.unsigned()?,
         label:  match kind {
            2 | 13 => name,
            _ => format!("#{name}"),
         },
         json:   channel.to_text(),
      })
   }
}

thread_local! {
   static HIDDEN: RefCell<Vec<Channel>> = const { RefCell::new(Vec::new()) };
   static HELD: RefCell<Option<Held>> = const { RefCell::new(None) };
}

fn save(hidden: &[Channel]) {
   let channels = hidden
      .iter()
      .map(|channel| channel.json.as_str())
      .collect::<Vec<_>>()
      .join(",");
   if let Err(err) = storage::set(HIDDEN_KEY, &format!("[{channels}]")) {
      write(
         Level::Warn,
         &format!("hide-channels: saving: {}", err.name()),
      );
   }
}

/// Feeds this client `event` for `channel`.
fn tell(event: Event, channel: &Channel) {
   if let Err(err) = enqueue(event.name(), &channel.json) {
      write(
         Level::Warn,
         &format!("hide-channels: {}: {}", event.name(), err.name()),
      );
   }
}

fn hide_all() {
   HIDDEN.with_borrow(|hidden| {
      for channel in hidden {
         tell(Event::ChannelDelete, channel);
      }
   });
}

/// Discord's answer for channel `id`, `None` when none came.
async fn fetch(id: u64) -> Option<discord::Response> {
   discord::get(format!("/channels/{id}"))
      .await
      .map_err(|err| {
         write(
            Level::Warn,
            &format!("hide-channels: reading a channel: {}", err.name()),
         );
      })
      .ok()
}

async fn hide(id: u64) {
   let answer = fetch(id).await.filter(|answer| answer.status == 200);
   let Some(json) = answer.and_then(|answer| Value::parse(&answer.body)) else {
      toast("Couldn't hide that channel. Try again in a moment");
      return;
   };
   let Some(channel) = Channel::read(&json) else {
      toast("Only a server's channels can be hidden, not categories, threads or DMs");
      return;
   };
   tell(Event::ChannelDelete, &channel);
   toast(&format!(
      "Hid {}. Right-click the server to show it again",
      channel.label
   ));
   HIDDEN.with_borrow_mut(|hidden| {
      hidden.retain(|known| known.id != id);
      hidden.push(channel);
      save(hidden);
   });
}

async fn show(mut channel: Channel) {
   let gone = match fetch(channel.id).await {
      Some(answer) if answer.status == 200 => {
         // What was posted meanwhile makes it unread again.
         if let Some(now) = Value::parse(&answer.body).as_ref().and_then(Channel::read) {
            channel = now;
         }
         false
      },
      Some(answer) => matches!(answer.status, 403 | 404),
      None => false,
   };
   HIDDEN.with_borrow_mut(|hidden| {
      hidden.retain(|known| known.id != channel.id);
      save(hidden);
   });
   if gone {
      toast(&format!(
         "{} was deleted, or you can't see it any more",
         channel.label
      ));
   } else {
      tell(Event::ChannelUpdate, &channel);
   }
}

/// Lets the user pick which of `server`'s hidden channels to show.
async fn list(server: u64) {
   let mut channels = HIDDEN.with_borrow(Vec::clone);
   channels.retain(|channel| channel.server == server);
   channels.sort_by(|a, b| a.label.cmp(&b.label));
   let mut rows = channels
      .iter()
      .map(|channel| choice(&channel.label, None))
      .collect::<Vec<_>>();
   if channels.len() > 1 {
      rows.push(choice("Show All", None));
   }
   let Some(picked) = choose(Some("Show a Hidden Channel".to_owned()), None, rows).await else {
      return;
   };
   let picked = picked as usize;
   if picked < channels.len() {
      show(channels.swap_remove(picked)).await;
      return;
   }
   for channel in channels {
      show(channel).await;
   }
}

fn choice(label: &str, icon: Option<Icon>) -> Choice {
   Choice {
      label: label.to_owned(),
      icon,
      danger: false,
   }
}

fn row(tag: Hook, target: MenuTarget, label: &str, conditional: bool) -> Result<Action, String> {
   let row = add_menu_action(tag.into(), target, &MenuAction {
      row: choice(label, Some(Icon::Mana("EyeSlash".to_owned()))),
      priority: 0,
      conditional,
      children: Vec::new(),
   })?;
   // In a menu without Mute it stays at the end.
   let _ = row.place(MenuSide::After, MenuRow::Mute.name());
   Ok(row)
}

struct HideChannels;

#[sunbird_sdk::plugin(
   tags: Hook,
   grants: [rewrite, discord_read],
   description: "Hides channels you pick from a server's channel list, on this device only",
   version: "0.1.0",
   author: "Plyxen",
   platform: "desktop",
)]
impl Plugin for HideChannels {
   async fn init() -> Result<(), String> {
      let all = Filter {
         channel: None,
         guild:   None,
         author:  None,
      };
      // Discord lists every channel again when it connects and when a server
      // comes back.
      let hooks = vec![
         subscribe(Hook::Listed.into(), Event::Ready.name(), all)?,
         subscribe(Hook::Listed.into(), Event::GuildCreate.name(), all)?,
         intercept(Hook::Changed.into(), Event::ChannelUpdate.name(), all)?,
      ];
      let rows = vec![
         row(Hook::Hide, MenuTarget::Channel, "Hide Channel", false)?,
         row(Hook::Show, MenuTarget::Guild, "Hidden Channels", true)?,
      ];
      HELD.set(Some(Held {
         _hooks: hooks,
         _rows:  rows,
      }));
      if let Some(saved) = storage::get(HIDDEN_KEY).as_deref().and_then(Value::parse) {
         HIDDEN.set(saved.items().iter().filter_map(Channel::read).collect());
      }
      hide_all();
      Ok(())
   }

   async fn stopping() {
      HIDDEN.with_borrow(|hidden| {
         for channel in hidden {
            tell(Event::ChannelUpdate, channel);
         }
      });
   }

   async fn gateway_event(_tag: Hook, _payload: &Payload) {
      hide_all();
   }

   /// An update to a hidden channel would bring it back, so it only changes
   /// the copy kept.
   fn rewrite(_tag: Hook, payload: &Payload) -> Verdict {
      let Some(now) = Channel::read(&payload.json()) else {
         return Verdict::Keep;
      };
      HIDDEN.with_borrow_mut(|hidden| {
         let Some(known) = hidden.iter_mut().find(|known| known.id == now.id) else {
            return Verdict::Keep;
         };
         *known = now;
         save(hidden);
         Verdict::Drop
      })
   }

   fn menu_action_visible(_tag: Hook, _target: MenuTarget, id: u64) -> bool {
      HIDDEN.with_borrow(|hidden| hidden.iter().any(|channel| channel.server == id))
   }

   async fn menu_action(tag: Hook, _child: Option<u32>, _target: MenuTarget, id: u64) {
      match tag {
         Hook::Hide => hide(id).await,
         _ => list(id).await,
      }
   }
}
