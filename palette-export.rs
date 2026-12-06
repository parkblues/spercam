// palette-export.rs
// Prints the SPERCAM appearance tokens as CSS blocks.
// Standalone: index.html does not load this file.

struct Theme {
    bg: &'static str,
    card: &'static str,
    label: &'static str,
    label_2: &'static str,
    label_3: &'static str,
    fill: &'static str,
    fill_strong: &'static str,
    sep: &'static str,
    accent_fill: &'static str,
    accent_fill_active: &'static str,
    accent_text: &'static str,
    accent_tint: &'static str,
    red_text: &'static str,
    menu_bg: &'static str,
    menu_shadow: &'static str,
    dot_live: &'static str,
    dot_loading: &'static str,
    dot_error: &'static str,
}

impl Theme {
    fn tokens(&self) -> [(&'static str, &'static str); 18] {
        [
            ("bg", self.bg),
            ("card", self.card),
            ("label", self.label),
            ("label-2", self.label_2),
            ("label-3", self.label_3),
            ("fill", self.fill),
            ("fill-strong", self.fill_strong),
            ("sep", self.sep),
            ("accent-fill", self.accent_fill),
            ("accent-fill-active", self.accent_fill_active),
            ("accent-text", self.accent_text),
            ("accent-tint", self.accent_tint),
            ("red-text", self.red_text),
            ("menu-bg", self.menu_bg),
            ("menu-shadow", self.menu_shadow),
            ("dot-live", self.dot_live),
            ("dot-loading", self.dot_loading),
            ("dot-error", self.dot_error),
        ]
    }
}

const LIGHT: Theme = Theme {
    bg: "#f2f2f7",
    card: "#ffffff",
    label: "#1c1c1e",
    label_2: "#636366",
    label_3: "#8e8e93",
    fill: "rgba(120, 120, 128, 0.12)",
    fill_strong: "rgba(120, 120, 128, 0.2)",
    sep: "rgba(60, 60, 67, 0.18)",
    accent_fill: "#0071e3",
    accent_fill_active: "#0062c4",
    accent_text: "#0066cc",
    accent_tint: "rgba(0, 113, 227, 0.12)",
    red_text: "#d70015",
    menu_bg: "#ffffff",
    menu_shadow: "0 10px 36px rgba(0, 0, 0, 0.2), 0 0 0 1px rgba(0, 0, 0, 0.06)",
    dot_live: "#34c759",
    dot_loading: "#ff9f0a",
    dot_error: "#ff3b30",
};

const DARK: Theme = Theme {
    bg: "#000000",
    card: "#1c1c1e",
    label: "#ffffff",
    label_2: "#9d9da3",
    label_3: "rgba(235, 235, 245, 0.3)",
    fill: "rgba(120, 120, 128, 0.24)",
    fill_strong: "rgba(120, 120, 128, 0.36)",
    sep: "rgba(84, 84, 88, 0.65)",
    accent_fill: "#0071e3",
    accent_fill_active: "#0062c4",
    accent_text: "#4aa3ff",
    accent_tint: "rgba(10, 132, 255, 0.2)",
    red_text: "#ff6961",
    menu_bg: "#2c2c2e",
    menu_shadow: "0 10px 36px rgba(0, 0, 0, 0.6), 0 0 0 1px rgba(255, 255, 255, 0.08)",
    dot_live: "#34c759",
    dot_loading: "#ff9f0a",
    dot_error: "#ff3b30",
};

fn emit_block(theme: &Theme, indent: &str) {
    println!("{}:root {{", indent);
    for (name, value) in theme.tokens() {
        println!("{}    --{}: {};", indent, name, value);
    }
    println!("{}}}", indent);
}

fn main() {
    emit_block(&LIGHT, "");
    println!();
    println!("@media (prefers-color-scheme: dark) {{");
    emit_block(&DARK, "    ");
    println!("}}");
}
