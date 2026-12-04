
// ===========================================================================
// The `page` effect (spec section 21.5): the web page of a browser host.
// Embedded when a program uses it. In WebAssembly every call is one `get`
// from the host with the key "page/" and a JSON array of the operation and
// its arguments (runtime/wasm.rs, browser/tessera.js); a list of elements
// comes back as their ids separated by NUL. Anywhere else there is no page,
// and every call is runtime error R022.
// ===========================================================================

fn t_page_call(op: &str, args: &[&str], loc: &str) -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = loc;
        let mut key = String::from("page/[");
        t_page_json(&mut key, op);
        for a in args {
            key.push(',');
            t_page_json(&mut key, a);
        }
        key.push(']');
        return crate::wasm_get(&key).map(|v| String::from_utf8_lossy(&v).into_owned());
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = args;
        t_fail("R022", format!("`{}` needs a web page: run the program in a browser with browser/tessera.js", op), loc)
    }
}
#[cfg(target_arch = "wasm32")]
fn t_page_json(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 32 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}
fn t_page_element(id: i64) -> Rc<T_PageElement> { Rc::new(T_PageElement { f_id: id }) }
fn t_page_elements(found: Option<String>) -> Rc<Vec<Rc<T_PageElement>>> {
    let text = found.unwrap_or_default();
    Rc::new(text.split('\0').filter(|part| !part.is_empty()).filter_map(|part| part.parse::<i64>().ok()).map(t_page_element).collect())
}
fn t_page_id(e: &Rc<T_PageElement>) -> String { e.f_id.to_string() }
fn t_page_select(selector: Rc<String>, loc: &str) -> Rc<Vec<Rc<T_PageElement>>> {
    t_page_elements(t_page_call("page_select", &[&selector], loc))
}
fn t_element_select(e: Rc<T_PageElement>, selector: Rc<String>, loc: &str) -> Rc<Vec<Rc<T_PageElement>>> {
    t_page_elements(t_page_call("element_select", &[&t_page_id(&e), &selector], loc))
}
fn t_element_text(e: Rc<T_PageElement>, loc: &str) -> Rc<String> {
    Rc::new(t_page_call("element_text", &[&t_page_id(&e)], loc).unwrap_or_default())
}
fn t_set_element_text(e: Rc<T_PageElement>, text: Rc<String>, loc: &str) {
    let _ = t_page_call("set_element_text", &[&t_page_id(&e), &text], loc);
}
fn t_element_attribute(e: Rc<T_PageElement>, name: Rc<String>, loc: &str) -> Option<Rc<String>> {
    t_page_call("element_attribute", &[&t_page_id(&e), &name], loc).map(Rc::new)
}
// What a program may not put into a page (spec section 21.5): an element or an attribute that
// runs code or loads another document. The same rules are in stage1/interp.tes (so that an
// interpreted program gets the error with its own location) and in browser/tessera.js (the host
// refuses what gets past both).
fn t_page_name(text: &str, extra: &str) -> bool {
    let mut chars = text.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || (c == '_' && extra.contains('_')) => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || extra.contains(c))
}
fn t_page_tag_problem(tag: &str) -> Option<String> {
    if !t_page_name(tag, "-") {
        return Some(format!("`{}` is not a tag name", tag));
    }
    let lower = tag.to_ascii_lowercase();
    if ["script", "style", "link", "meta", "base", "iframe", "frame", "frameset", "object", "embed", "applet", "portal", "fencedframe"].contains(&lower.as_str()) {
        return Some(format!("a `{}` element runs code or loads another document, so a program cannot create one", lower));
    }
    None
}
// The scheme of an address the way a browser reads it: leading spaces and control characters do
// not count and tabs and line ends are skipped. "" for a relative address.
fn t_page_scheme(value: &str) -> String {
    let mut scheme = String::new();
    for c in value.trim_start_matches(|c: char| (c as u32) <= 32).chars() {
        match c {
            '\t' | '\n' | '\r' => {}
            ':' => return scheme.to_ascii_lowercase(),
            c if c.is_ascii_alphanumeric() || c == '+' || c == '-' || c == '.' => scheme.push(c),
            _ => return String::new(),
        }
    }
    String::new()
}
fn t_page_attribute_problem(name: &str, value: &str) -> Option<String> {
    if !t_page_name(name, "_-.:") {
        return Some(format!("`{}` is not an attribute name", name));
    }
    let lower = name.to_ascii_lowercase();
    if lower.starts_with("on") {
        return Some(format!("`{}` is an event handler attribute, which runs its value as script; register a handler with `on_event`", name));
    }
    if lower == "style" {
        return Some("the `style` attribute holds any number of properties; set one property with `set_element_style`".to_string());
    }
    if lower == "srcdoc" {
        return Some("`srcdoc` holds a whole document, scripts included".to_string());
    }
    if ["href", "xlink:href", "src", "action", "formaction", "data", "poster", "background", "cite"].contains(&lower.as_str()) {
        let scheme = t_page_scheme(value);
        if !["", "http", "https", "mailto", "tel"].contains(&scheme.as_str()) {
            return Some(format!("`{}` cannot be given a `{}:` address; only `http:`, `https:`, `mailto:`, `tel:` and relative addresses", name, scheme));
        }
    }
    None
}
fn t_set_element_attribute(e: Rc<T_PageElement>, name: Rc<String>, value: Rc<String>, loc: &str) {
    if let Some(problem) = t_page_attribute_problem(&name, &value) {
        t_fail("R025", format!("set_element_attribute: {}", problem), loc)
    }
    let _ = t_page_call("set_element_attribute", &[&t_page_id(&e), &name, &value], loc);
}
fn t_remove_element_attribute(e: Rc<T_PageElement>, name: Rc<String>, loc: &str) {
    let _ = t_page_call("remove_element_attribute", &[&t_page_id(&e), &name], loc);
}
fn t_element_has_class(e: Rc<T_PageElement>, name: Rc<String>, loc: &str) -> bool {
    t_page_call("element_has_class", &[&t_page_id(&e), &name], loc).as_deref() == Some("true")
}
fn t_add_element_class(e: Rc<T_PageElement>, name: Rc<String>, loc: &str) {
    let _ = t_page_call("add_element_class", &[&t_page_id(&e), &name], loc);
}
fn t_remove_element_class(e: Rc<T_PageElement>, name: Rc<String>, loc: &str) {
    let _ = t_page_call("remove_element_class", &[&t_page_id(&e), &name], loc);
}
fn t_set_element_style(e: Rc<T_PageElement>, property: Rc<String>, value: Rc<String>, loc: &str) {
    let _ = t_page_call("set_element_style", &[&t_page_id(&e), &property, &value], loc);
}
fn t_create_element(tag: Rc<String>, loc: &str) -> Rc<T_PageElement> {
    if let Some(problem) = t_page_tag_problem(&tag) {
        t_fail("R025", format!("create_element: {}", problem), loc)
    }
    t_page_element(t_page_call("create_element", &[&tag], loc).and_then(|id| id.parse::<i64>().ok()).unwrap_or(0))
}
fn t_append_element(parent: Rc<T_PageElement>, child: Rc<T_PageElement>, loc: &str) {
    let _ = t_page_call("append_element", &[&t_page_id(&parent), &t_page_id(&child)], loc);
}
fn t_insert_element_before(parent: Rc<T_PageElement>, child: Rc<T_PageElement>, before: Rc<T_PageElement>, loc: &str) {
    let _ = t_page_call("insert_element_before", &[&t_page_id(&parent), &t_page_id(&child), &t_page_id(&before)], loc);
}
// A compiled program has no names for its function values, which the host needs to call a handler
// back; handlers work in interpreted programs (`tessera.js` `run`), see spec section 21.5. The
// interpreter is itself a program that calls these two: it registers a handler by giving `kind` as
// `<kind> <function>`, or `timer <ms> <function>`, which goes to the host as the operation
// `on_event`. A host that is not interpreting a program answers nothing, and that is R022 too.
fn t_on_event(e: Rc<T_PageElement>, kind: Rc<String>, handler: fn(Rc<T_PageEvent>), loc: &str) {
    let _ = handler;
    #[cfg(target_arch = "wasm32")]
    if kind.contains(' ') {
        let mut args: Vec<&str> = Vec::new();
        let id = t_page_id(&e);
        args.push(&id);
        args.extend(kind.split(' '));
        if t_page_call("on_event", &args, loc).is_some() {
            return;
        }
    }
    let _ = (e, kind);
    t_fail("R022", "`on_event` needs the interpreter: run the program with browser/tessera.js".to_string(), loc)
}
fn t_on_timer(e: Rc<T_PageElement>, ms: i64, handler: fn(Rc<T_PageEvent>), loc: &str) {
    let _ = (e, ms, handler);
    t_fail("R022", "`on_timer` needs the interpreter: run the program with browser/tessera.js".to_string(), loc)
}
fn t_prevent_default(loc: &str) {
    let _ = t_page_call("prevent_default", &[], loc);
}
fn t_page_confirm(message: Rc<String>, loc: &str) -> bool {
    t_page_call("page_confirm", &[&message], loc).as_deref() == Some("true")
}
fn t_copy_to_clipboard(text: Rc<String>, loc: &str) {
    let _ = t_page_call("copy_to_clipboard", &[&text], loc);
}
fn t_media_matches(query: Rc<String>, loc: &str) -> bool {
    t_page_call("media_matches", &[&query], loc).as_deref() == Some("true")
}
fn t_stored_text(key: Rc<String>, loc: &str) -> Option<Rc<String>> {
    t_page_call("stored_text", &[&key], loc).map(Rc::new)
}
fn t_store_text(key: Rc<String>, value: Rc<String>, loc: &str) {
    let _ = t_page_call("store_text", &[&key, &value], loc);
}
