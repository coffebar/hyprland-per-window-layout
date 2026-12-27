//! Route Hyprland socket events before layout lookup. A layer may remain
//! visible without keyboard focus. Its watcher owns the focus signal,
//! while ordinary window events keep the return target up to date.

use serde_json::Value;

/// Session-local routing state. Layouts remain in the handler's table.
#[derive(Default)]
pub struct Focus {
    /// Namespace currently holding the keyboard, or None for regular routing.
    focused: Option<String>,
    /// Last regular address without 0x. Empty means no known return target.
    window: String,
    /// Regular class (possibly followed by a title) for default layout lookup.
    class: String,
}

impl Focus {
    /// Cache the initial activewindow JSON snapshot without activating a
    /// window or applying default_layouts. Ignore missing or invalid addresses.
    pub fn seed(&mut self, snapshot: &Value) {
        // hex borrows the candidate address. Each digit must be hexadecimal.
        // raw is Hyprland's prefixed JSON string. address is the hex part
        // used in subsequent activewindowv2 events. Reject malformed snapshots.
        if let Some(address) = snapshot["address"]
            .as_str()
            .and_then(|raw| raw.strip_prefix("0x"))
            .filter(|hex| !hex.is_empty() && hex.bytes().all(|digit| digit.is_ascii_hexdigit()))
        {
            self.window = address.to_owned();
            self.class = snapshot["class"].as_str().unwrap_or_default().to_owned();
        }
    }

    /// Route socket name/data synchronously. emit consumes class before
    /// address so a new owner's defaults cannot use the previous class.
    pub fn forward(&mut self, name: &str, data: &str, mut emit: impl FnMut(&str, &str)) {
        match name {
            "custom" | "closelayer" => {
                // A non-hex key separates each named layout from real addresses.
                // context is the exact watcher name, also used as the layer namespace.
                if name == "custom" {
                    if let Some(context) = data.strip_prefix("hpwl:focus:") {
                        if !context.is_empty() && self.focused.as_deref() != Some(context) {
                            self.focused = Some(context.to_owned());
                            emit("activewindow", context);
                            emit("activewindowv2", &format!("hpwl:{context}"));
                        }
                        return;
                    }
                }
                // Only the current owner can release focus. A late blur from
                // another layer cannot undo a newer focus. Keep its layout.
                let released = if name == "closelayer" {
                    Some(data)
                } else {
                    data.strip_prefix("hpwl:blur:")
                };
                if self.focused.is_some() && released == self.focused.as_deref() {
                    self.focused = None;
                    emit("activewindow", &self.class);
                    emit("activewindowv2", &self.window);
                }
            }
            "activewindow" | "activewindowv2" => {
                // Layer entry can transiently report no window. Only a close
                // invalidates the saved target while the layer has focus.
                if self.focused.is_some() && (data.is_empty() || data == ",") {
                    return;
                }
                if name == "activewindow" {
                    self.class = data.to_owned();
                } else {
                    self.window = data.to_owned();
                }
                if self.focused.is_none() {
                    emit(name, data);
                }
            }
            "closewindow" => {
                if self.window == data {
                    self.window.clear();
                    self.class.clear();
                }
                emit(name, data);
            }
            _ => emit(name, data),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Drive the adapter without a compositor. Collect only address changes
    /// so duplicate events and transient returns are visible in the trace.
    #[test]
    fn restore_latest_window_once() {
        // adapter represents one connection, output records emitted keys in order.
        let mut adapter = Focus::default();
        let mut output = Vec::new();
        // n/d are socket event and payload. kind/key are the routed pair.
        let mut feed = |n: &str, d: &str| {
            adapter.forward(n, d, |kind, key| {
                if kind == "activewindowv2" {
                    output.push(key.to_owned());
                }
            });
        };
        feed("activewindowv2", "aaa");
        feed("openlayer", "one");
        feed("custom", "hpwl:focus:");
        feed("custom", "hpwl:focus:one");
        feed("custom", "hpwl:focus:one");
        feed("activewindowv2", "bbb");
        feed("activewindowv2", "");
        feed("custom", "hpwl:blur:one");
        feed("custom", "hpwl:blur:one");
        feed("activewindowv2", "ccc");
        feed("closelayer", "one");
        assert_eq!(output, ["aaa", "hpwl:one", "bbb", "ccc"]);
    }

    /// Invalid seed data must not create a synthetic return address.
    #[test]
    fn missing_window_at_startup() {
        // snapshot covers no window and a malformed prefixed address.
        for snapshot in [
            serde_json::json!({}),
            serde_json::json!({"address":"0xwrong"}),
        ] {
            // adapter belongs to a fresh daemon in each case.
            let mut adapter = Focus::default();
            adapter.seed(&snapshot);
            assert!(adapter.window.is_empty());
        }
    }

    /// A seed has no event sink. Its class/address first appear on return.
    #[test]
    fn seed_is_only_a_return_target() {
        // adapter starts mid-session. trace collects routed name/payload pairs.
        let mut adapter = Focus::default();
        adapter.seed(&serde_json::json!({"address":"0xaaa","class":"firefox"}));
        adapter.forward("custom", "hpwl:focus:one", |_, _| {});
        let mut trace = Vec::new();
        // n and d capture the restored class and address in handler order.
        adapter.forward("custom", "hpwl:blur:one", |n, d| {
            trace.push(format!("{n}:{d}"));
        });
        assert_eq!(trace, ["activewindow:firefox", "activewindowv2:aaa"]);
    }
}
