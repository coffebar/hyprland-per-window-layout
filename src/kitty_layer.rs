//! Adapt focus events from kitty's optional quick-access watcher.
//! A visible layer can yield the keyboard without being unmapped.
//! The non-hexadecimal synthetic key belongs only to the layout table.
//! All quick-access instances share that key for the daemon lifetime.

const KITTY: &str = "kitty-quick-access";
const SYNTHETIC: &str = "hpwl-kitty-quick-access";
const FOCUS_IN: &str = "hpwl-kitty-focus-in";
const FOCUS_OUT: &str = "hpwl-kitty-focus-out";

#[derive(Default)]
pub struct KittyLayer {
    focused: bool,
    window: String,
    class: String,
}

impl KittyLayer {
    /// Forward socket events in arrival order to the existing handler.
    /// While kitty owns the keyboard, remember the underlying window
    /// without activating it. A close releases focus even after a crash.
    /// Ignore duplicate notifications and empty addresses on layer entry.
    pub fn forward(&mut self, name: &str, data: &str, mut emit: impl FnMut(&str, &str)) {
        match (name, data) {
            ("openlayer", KITTY) => {}
            ("custom", FOCUS_IN) => {
                if !self.focused {
                    self.focused = true;
                    emit("activewindow", KITTY);
                    emit("activewindowv2", SYNTHETIC);
                }
            }
            ("custom", FOCUS_OUT) | ("closelayer", KITTY) => {
                if self.focused {
                    self.focused = false;
                    emit("activewindow", &self.class);
                    emit("activewindowv2", &self.window);
                }
            }
            ("activewindow", _) => {
                if !data.is_empty() && !data.starts_with(',') {
                    self.class = data.to_owned();
                    if !self.focused {
                        emit(name, data);
                    }
                }
            }
            ("activewindowv2", _) => {
                if !data.is_empty() {
                    self.window = data.to_owned();
                    if !self.focused {
                        emit(name, data);
                    }
                }
            }
            ("closewindow", _) => {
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

    #[test]
    fn separate_layouts_while_kitty_stays_visible() {
        use std::collections::HashMap;
        let mut adapter = KittyLayer::default();
        let mut memory: HashMap<String, String> = HashMap::new();
        let mut current = String::new();
        let mut layout = String::from("US");
        let mut feed = |name: &str, data: &str| {
            adapter.forward(name, data, |n, d| match n {
                "activewindowv2" if !d.is_empty() => {
                    current = d.to_owned();
                    layout = memory
                        .entry(current.clone())
                        .or_insert_with(|| "US".to_owned())
                        .clone();
                }
                "activelayout" => {
                    layout = d.to_owned();
                    memory.insert(current.clone(), layout.clone());
                }
                _ => (),
            });
            layout.clone()
        };
        assert_eq!(feed("activewindowv2", "aaa"), "US");
        assert_eq!(feed("activelayout", "RU"), "RU");
        assert_eq!(feed("openlayer", KITTY), "RU");
        assert_eq!(feed("custom", FOCUS_IN), "US");
        assert_eq!(feed("activelayout", "RU"), "RU");
        assert_eq!(feed("activewindowv2", "bbb"), "RU");
        assert_eq!(feed("custom", FOCUS_OUT), "US");
        assert_eq!(feed("custom", FOCUS_IN), "RU");
        assert_eq!(feed("activelayout", "US"), "US");
        assert_eq!(feed("custom", FOCUS_OUT), "US");
        assert_eq!(feed("activewindowv2", "aaa"), "RU");
        assert_eq!(feed("custom", FOCUS_IN), "US");
        assert_eq!(feed("closelayer", KITTY), "RU");
    }

    #[test]
    fn orders_duplicates_and_unrelated_layers() {
        let mut adapter = KittyLayer::default();
        let mut output = Vec::new();
        let mut feed = |n: &str, d: &str| {
            adapter.forward(n, d, |n, d| {
                if n == "activewindowv2" {
                    output.push(d.to_owned());
                }
            });
        };
        feed("activewindowv2", "aaa");
        feed("openlayer", KITTY);
        feed("custom", FOCUS_IN);
        feed("custom", FOCUS_IN);
        feed("openlayer", "noctalia-bar-default");
        feed("activewindowv2", "bbb");
        feed("custom", FOCUS_OUT);
        feed("custom", FOCUS_OUT);
        feed("custom", FOCUS_IN);
        feed("custom", FOCUS_OUT);
        feed("activewindowv2", "ccc");
        feed("closelayer", KITTY);
        assert_eq!(
            output,
            vec!["aaa", SYNTHETIC, "bbb", SYNTHETIC, "bbb", "ccc"]
        );
    }
}
