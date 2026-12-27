//! Every tag the language knows, and the icon table.
use crate::icons::ICONS;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Plain, Css, Html, Icon, Btn, Spacer, Avatar, Avatars, Img, Input, Select, Area, Check, Radio, Switch, Progress, Slider, Rating, Items, Crumbs, Table, Modal, Status, Chart, Code }
#[derive(Clone, Copy)]
pub struct Tag { pub kind: Kind, pub html: &'static str, pub class: &'static str, pub mods: &'static [&'static str], flags: u16 }
pub const KNOWN: u16 = 1; pub const TEXTY: u16 = 2; pub const FLEXED: u16 = 4; pub const SPLIT: u16 = 8; pub const VOID: u16 = 16; pub const BANNED: u16 = 32; pub const SVG: u16 = 64; pub const MONO: u16 = 128;
impl Tag { pub fn is(&self, f: u16) -> bool { self.flags & f != 0 } }

const COLORS: &[&str] = &["pri", "ok", "warn", "err", "info"];
pub fn lookup(t: &str) -> Tag {
    use Kind::*;
    let (kind, html, class, mods): (Kind, &str, &str, &[&str]) = match t {
        "row" => (Plain, "div", "row", &[]), "split" => (Plain, "div", "row split", &[]), "col" => (Plain, "div", "col", &[]), "grid" => (Plain, "div", "grid", &[]), "box" => (Plain, "div", "", &[]), "spacer" => (Spacer, "div", "spacer", &[]), "vr" => (Plain, "div", "vr", &[]), "card" => (Plain, "div", "card", &[]),
        "btn" => (Btn, "button", "btn", &["sec", "ghost", "soft", "sm", "lg", "pri", "ok", "warn", "err", "info"]), "badge" => (Plain, "span", "badge", &["sec", "pri", "ok", "warn", "err", "info"]), "dot" => (Plain, "span", "dot", COLORS), "alert" => (Plain, "div", "alert", COLORS),
        "i" => (Icon, "svg", "i", &[]), "av" => (Avatar, "span", "av", &[]), "avs" => (Avatars, "div", "avs", &[]), "img" => (Img, "div", "img", &[]), "ph" => (Plain, "div", "ph", &[]),
        "input" => (Input, "div", "input", &["sm", "lg", "err"]), "select" => (Select, "div", "input", &["sm", "lg", "err"]), "area" => (Area, "div", "input area", &["err"]),
        "check" => (Check, "label", "check", COLORS), "radio" => (Radio, "label", "radio", COLORS), "switch" => (Switch, "label", "switch", COLORS), "progress" => (Progress, "div", "progress", COLORS), "slider" => (Slider, "div", "slider", COLORS), "rating" => (Rating, "span", "rating", &[]),
        "tabs" => (Items, "div", "tabs", &[]), "seg" => (Items, "div", "seg", &[]), "menu" => (Items, "div", "menu", &[]), "crumbs" => (Crumbs, "div", "crumbs", &[]), "tabbar" | "bar" => (Items, "div", "tabbar", &[]), "table" => (Table, "div", "tw", &[]), "modal" => (Modal, "div", "modal", &[]), "status" => (Status, "div", "status", &[]),
        "chart" => (Chart, "div", "chart", &["line", "area", "bar", "donut", "spark"]), "css" => (Css, "", "", &[]), "html" => (Html, "", "", &[]), "code" | "pre" => (Code, "", "", &[]), _ => (Plain, "", "", &[]),
    };
    let own = !html.is_empty() || matches!(kind, Css | Html);
    let mut f = 0;
    if own || matches!(t, "div" | "span" | "p" | "b" | "strong" | "em" | "u" | "s" | "small" | "sub" | "sup" | "mark" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "a" | "ul" | "ol" | "li" | "hr" | "br" | "nav" | "header" | "footer" | "main" | "aside" | "section" | "article" | "form" | "figure" | "figcaption" | "label" | "button" | "video" | "audio" | "source" | "blockquote" | "q" | "cite" | "time" | "code" | "pre" | "kbd" | "details" | "summary" | "svg" | "dl" | "dt" | "dd" | "iframe" | "script" | "style" | "object" | "embed" | "link" | "meta" | "base" | "thead" | "tbody" | "tr" | "td" | "th" | "fieldset" | "legend" | "canvas" | "abbr" | "del" | "ins") { f |= KNOWN; }
    if matches!(t, "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "p" | "b" | "a" | "span" | "small" | "btn" | "badge" | "li" | "code" | "strong" | "em" | "label") { f |= TEXTY; }
    if matches!(t, "row" | "split" | "col" | "grid" | "nav" | "header" | "footer" | "main" | "aside" | "section" | "form" | "card" | "btn" | "badge" | "menu" | "tabs" | "seg" | "crumbs" | "tabbar" | "bar" | "alert" | "av" | "ph" | "field" | "input" | "modal" | "check" | "radio" | "switch" | "status" | "donut") { f |= FLEXED; }
    if matches!(t, "row" | "split" | "col" | "grid" | "nav" | "header" | "footer") { f |= SPLIT; }
    if matches!(t, "br" | "hr" | "source") { f |= VOID; }
    if matches!(t, "code" | "pre" | "kbd") { f |= MONO; }
    if matches!(t, "iframe" | "script" | "style" | "object" | "embed" | "link" | "meta" | "base") { f |= BANNED; }
    if matches!(t, "g" | "path" | "rect" | "circle" | "ellipse" | "line" | "polyline" | "polygon" | "text" | "tspan" | "defs" | "linearGradient" | "radialGradient" | "stop" | "clipPath" | "mask" | "pattern" | "title" | "filter" | "feGaussianBlur" | "feOffset" | "feBlend" | "feColorMatrix" | "feDropShadow") { f |= SVG; }
    Tag { kind, html, class, mods, flags: f }
}

fn find(n: &str) -> Option<&'static str> { ICONS.binary_search_by(|x| x.0.cmp(n)).ok().map(|i| ICONS[i].1) }
/// SVG body of a Lucide icon, by its name or a common other name.
pub fn icon(n: &str) -> Option<&'static str> {
    if n.is_empty() { return None; }
    find(n).or_else(|| find(match n {
        "home" => "house", "edit" => "pencil", "filter" => "funnel", "help" | "help-circle" => "circle-question-mark", "close" => "x", "more" | "more-horizontal" => "ellipsis", "cart" => "shopping-cart", "dashboard" => "layout-dashboard", "chat" => "message-circle", "warning" | "alert-triangle" => "triangle-alert",
        "delete" | "trash" => "trash-2", "back" => "arrow-left", "next" => "arrow-right", "down" => "chevron-down", "up" => "chevron-up", "location" | "pin" => "map-pin", "money" => "banknote", "notification" => "bell", "team" => "users", "photo" => "image", "email" => "mail", "time" => "clock", "refresh" => "refresh-cw", "logout" => "log-out", "login" => "log-in",
        "add" => "plus", "success" | "check-circle" => "circle-check", "error" | "x-circle" => "circle-x", "more-vertical" => "ellipsis-vertical", "bar-chart" => "chart-column", "line-chart" => "chart-line", "pie-chart" => "chart-pie", "alert-circle" => "circle-alert", "sort" => "arrow-up-down", "sliders" => "sliders-horizontal", "unlock" => "lock-open",
        "apps" => "layout-grid", "card" => "credit-card", "attach" => "paperclip", "volume" => "volume-2", "battery" => "battery-full", _ => return None,
    }))
}
