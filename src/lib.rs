//! Arrange the Parameters tabs: choose which parts of each tab's label show, in what order, and whether the tabs follow their titles.
//! Each tab's content stays its contributor's. Tenko draws every tab, keeps the active receiver and the open tab, and runs every shortcut. Switching the layout never opens, closes or reloads a tab.
use serde_json::{json, Value};
use tenko_layout_sdk::bindings;

// The tab shortcuts for each layout, in order. Tenko labels each one and runs it locally.
fn tools(layout: &str) -> &'static [&'static str] {
    match layout {
        "ends" => &["first", "last"],
        "all" => &["first", "previous", "next", "last"],
        _ => &["previous", "next"],
    }
}

// The receiver's tabs. Tenko fills every tab from its contributor and keeps the active receiver.
struct View {
    // The parts of each tab's label, in order: "icon" and "title", each at most once. Each needs a
    // caption (up to 36 characters, starting with a letter or digit) that names the part; the tab strip
    // has no header row, so Tenko does not show it. Leave both out to keep Tenko's label.
    // A tab without an icon always shows its title, and pointing at a tab always shows its title.
    label: &'static [(&'static str, &'static str)],
    // true keeps the tabs in title order, and each new tab takes its place by title.
    // false keeps the order they arrive in. A tab you move stays where you put it until the layout changes.
    by_title: bool,
}

// Tenko's own tabs: the icon, then the title, in the order they arrive.
const STEP: View = View {
    label: &[("icon", "Icon"), ("title", "Title")],
    by_title: false,
};

// Tabs in title order, so First and Last reach the first and last titles.
const ENDS: View = View {
    label: &[("icon", "Icon"), ("title", "Title")],
    by_title: true,
};

// Compact tabs that show only their icons, in the order they arrive.
const ALL: View = View {
    label: &[("icon", "Icon")],
    by_title: false,
};

fn view(layout: &str) -> &'static View {
    match layout {
        "ends" => &ENDS,
        "all" => &ALL,
        _ => &STEP,
    }
}

// The shortcut row above the tabs, as Tenko's original layout writes it.
// Tenko binds each action to the matching local command with its own label and icon.
fn toolbar(settings: &Value) -> Vec<Value> {
    let mut nodes = vec![json!({"id":"tools","kind":"row","parent":null,"props":{"wrap":true}})];
    for &id in tools(settings["layout"].as_str().unwrap_or_default()) {
        nodes.push(json!({"id":id, "kind":"button", "parent":"tools", "props":{"action":id, "label":id, "size":"compact"}}));
    }
    nodes
}

// True when a name appears twice.
fn repeated(names: &[&str]) -> bool {
    names.iter().enumerate().any(|(at, name)| names[..at].contains(name))
}

// Declare the tabs after the shortcuts: the label parts, then the ordering and the tab row.
// No tab, title, content or count is sent.
fn declare(nodes: &mut Vec<Value>, view: &View) -> Result<(), String> {
    // A misspelt or repeated part fails the render, so the tabs never change without notice.
    let parts: Vec<&str> = view.label.iter().map(|part| part.0).collect();
    if parts.iter().any(|part| !["icon", "title"].contains(part)) || repeated(&parts) {
        return Err("Unknown or repeated tab label part".into());
    }
    nodes.push(json!({"id":"view", "kind":"column", "parent":null, "props":{}}));
    nodes.push(json!({"id":"columns", "kind":"row", "parent":"view", "props":{}}));
    for &(part, caption) in view.label {
        nodes.push(json!({"id":format!("columns.{part}"), "kind":"text", "parent":"columns", "props":{"text":caption}}));
    }
    nodes.push(json!({"id":"tabs", "kind":"column", "parent":"view", "props":{}}));
    if view.by_title {
        nodes.push(json!({"id":"tabs.by-title", "kind":"row", "parent":"tabs", "props":{}}));
    }
    // The tab row stays the last child. Opening and closing tabs are Tenko's, so it holds no slots.
    nodes.push(json!({"id":"tabs.row", "kind":"row", "parent":"tabs", "props":{}}));
    Ok(())
}

struct Panel;

impl bindings::exports::nucleus::public_widget::widget::Guest for Panel {
    fn init(version: String) -> Result<(), String> {
        if version == "1.0.0" { Ok(()) } else { Err("Unsupported widget interface".into()) }
    }

    fn render(_id: String, props: String) -> Result<String, String> {
        let input: Value = serde_json::from_str(&props).map_err(|_| "Invalid settings")?;
        // Older desktops get the original buttons.
        if input["panelToolbarVersion"].as_u64() != Some(1) {
            return tenko_layout_sdk::render(&props, tools);
        }
        let settings = &input["settings"];
        let mut nodes = toolbar(settings);
        if input["panelViewVersion"].as_u64().is_some_and(|version| version >= 1) {
            declare(&mut nodes, view(settings["layout"].as_str().unwrap_or_default()))?;
        }
        Ok(json!({"version":4, "nodes":nodes}).to_string())
    }

    fn on_event(_id: String, _event: String) -> Result<Option<String>, String> { Ok(None) }
}

bindings::export!(Panel with_types_in bindings);
