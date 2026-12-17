//! The system notification for an approval queued while Quarry has no focus. A click brings Quarry to the front on
//! the approval dialog, and its one button denies. Allow is never offered there: only the dialog shows the code and
//! keeps Allow asleep for a second.

use super::*;
use notify_rust::{Notification, NotificationResponse};

/// Sent from a notification's waiting thread to `logic()`.
pub(crate) enum Note {
    Open,
    Deny(u64),
}

/// Title and body. Never the code or the agent's reason: notifications show on the lock screen and stay in its history.
fn text(client: &str, tool: &str, conn: &str, ns: &str) -> (String, String) {
    let client = if client.is_empty() { "An agent" } else { client };
    let conn = if conn.is_empty() { "a connection" } else { conn };
    let place = if ns.is_empty() { conn.to_string() } else { format!("{conn}, {ns}") };
    (format!("{client} wants to {}", approval::verb(tool)), format!("On {}. Open Quarry to review it.", markup_safe(&place)))
}

/// XDG servers may render body markup, and the namespace comes from the agent: it must not add a link or an image.
fn markup_safe(s: &str) -> String {
    if cfg!(all(unix, not(target_os = "macos"))) { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;") } else { s.to_string() }
}

impl App {
    /// Bounces and notifies for approvals queued while Quarry had no focus.
    pub(in crate::app) fn attention_frame(&mut self, ctx: &egui::Context) {
        // Critical: Informational bounces the macOS dock only once, easy to miss. Both stop once Quarry is focused.
        let asks = std::mem::take(&mut self.attention);
        if !asks.is_empty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(egui::UserAttentionType::Critical));
            self.bouncing = true;
        }
        for id in asks {
            self.notify_ask(ctx, id);
        }
        self.take_notes(ctx);
        // Focus ends the request by itself, but a Deny from the notification or an expiry leaves it bouncing.
        if self.bouncing && self.core.agents.asks.is_empty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(egui::UserAttentionType::Reset));
            self.bouncing = false;
        }
    }

    /// Posts the notification for approval `id`. Its thread waits for a click, which may come after the ask is gone.
    fn notify_ask(&self, ctx: &egui::Context, id: u64) {
        if cfg!(test) {
            return;
        }
        let Some(ask) = self.core.agents.asks.iter().find(|a| a.id == id) else { return };
        let conn = self.core.conn_name(ask.conn);
        let (title, body) = text(&ask.client, &ask.tool, &conn, &ask.ns);
        let (tx, ctx) = (self.notes.0.clone(), ctx.clone());
        let _ = std::thread::Builder::new().name("approval-note".into()).spawn(move || {
            // Without it the first notification looks up a bundle through AppleScript. Fails harmlessly outside Quarry.app.
            #[cfg(target_os = "macos")]
            let _ = notify_rust::set_application("dev.quarry.app");
            let mut n = Notification::new();
            n.summary(&title).body(&body).action("deny", "Deny");
            // XDG servers report a click on the body only when the notification lists a "default" action.
            #[cfg(all(unix, not(target_os = "macos")))]
            n.action("default", "Open Quarry");
            // notify-rust waits for one response, and a Short toast moving to Action Center is one; a Reminder stays.
            #[cfg(windows)]
            n.urgency(notify_rust::Urgency::Critical);
            let Ok(handle) = n.show() else { return };
            let _ = handle.wait_for_response(|r: &NotificationResponse| {
                let note = match r {
                    NotificationResponse::Default => Note::Open,
                    NotificationResponse::Action(a) if a == "deny" => Note::Deny(id),
                    _ => return,
                };
                if tx.send(note).is_ok() {
                    ctx.request_repaint();
                }
            });
        });
    }

    /// Acts on notification clicks. A Deny for an ask already answered or expired does nothing.
    fn take_notes(&mut self, ctx: &egui::Context) {
        while let Ok(note) = self.notes.1.try_recv() {
            match note {
                Note::Open => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                Note::Deny(id) => self.exec(Action::Agents(AgentsA::Answer { id, answer: Answer::Deny })),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::text;

    #[test]
    fn the_notification_names_the_agent_and_place_but_never_the_code() {
        assert_eq!(text("claude-code", "run_shell", "shop-prod", "app.orders"), ("claude-code wants to run a shell script".into(), "On shop-prod, app.orders. Open Quarry to review it.".into()));
        assert_eq!(text("", "find", "local", ""), ("An agent wants to read data".into(), "On local. Open Quarry to review it.".into()));
    }
}
